"""Arm 1 on the code cohort: the standalone local model, prompted directly
with the patch. Few-shot examples are Design-Train patches with labels.
Reads the query ids from --queries and joins the patch from the cohort."""
import argparse
import concurrent.futures
import hashlib
import json
import os
import random
import re
import subprocess
import sys
import time
import urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "py"))
sys.path.insert(0, HERE)
from common import sha256_file, split_ids
from wake_code import diff


def chat(port, messages, seed):
    body = json.dumps({"messages": messages, "temperature": 0.2, "seed": seed, "max_tokens": 160}).encode()
    req = urllib.request.Request(f"http://127.0.0.1:{port}/v1/chat/completions", data=body, headers={"Content-Type": "application/json"})
    with urllib.request.urlopen(req, timeout=900) as r:
        return json.load(r)["choices"][0]["message"]["content"]


def api_chat(url, model, effort, messages):
    """One call to an OpenAI-compatible API (DeepSeek). The key is read from DEEPSEEK_API_KEY and never written."""
    body = json.dumps({"model": model, "messages": messages, "reasoning_effort": effort, "max_tokens": 32000}).encode()
    req = urllib.request.Request(url.rstrip("/") + "/chat/completions", data=body,
                                 headers={"Content-Type": "application/json", "Authorization": "Bearer " + os.environ["DEEPSEEK_API_KEY"]})
    with urllib.request.urlopen(req, timeout=1800) as r:
        v = json.load(r)
    return v["choices"][0]["message"]["content"], v.get("usage", {})


def main():
    ap = argparse.ArgumentParser()
    for a in ("--store", "--data", "--dataset", "--queries", "--out"):
        ap.add_argument(a, required=True)
    for a in ("--model", "--model-sha256", "--server"):
        ap.add_argument(a)
    ap.add_argument("--api", help="an OpenAI-compatible base URL (DeepSeek); the key comes from DEEPSEEK_API_KEY")
    ap.add_argument("--api-model")
    ap.add_argument("--effort", default="high")
    ap.add_argument("--limit-queries", type=int, default=0)
    ap.add_argument("--allowance", type=float, default=0.0)
    ap.add_argument("--floor", type=float, default=1e9)
    ap.add_argument("--seed", type=int, default=20261210)
    ap.add_argument("--port", type=int, default=9978)
    ap.add_argument("--parallel", type=int, default=6)
    ap.add_argument("--limit", type=int, default=0)
    ap.add_argument("--bin-dir", default="target/release")
    args = ap.parse_args()
    actual = args.api_model if args.api else sha256_file(args.model)
    if not args.api and actual != args.model_sha256:
        raise SystemExit("model file does not match its pin")
    if args.api and not os.environ.get("DEEPSEEK_API_KEY"):
        raise SystemExit("set DEEPSEEK_API_KEY in the environment")
    manifest = json.load(open(os.path.join(args.data, "manifest.json")))
    k = len(manifest["classes"])
    atoms = {a["id"]: a for a in map(json.loads, open(os.path.join(args.data, "code_atoms.jsonl")))}
    train = set(split_ids(args.store, args.dataset, "proposer", "design-train", args.bin_dir))
    by = {}
    for line in open(os.path.join(args.data, "anchors.jsonl")):
        a = json.loads(line)
        if a["id"] in train:
            by.setdefault(a["y"], []).append(a["id"])
    rng = random.Random(args.seed)
    shots = [(atoms[rng.choice(sorted(by[y]))], y) for y in sorted(by)]
    rng.shuffle(shots)
    classes = "\n".join(f"  {i}: {c}" for i, c in enumerate(manifest["classes"]))
    system = ("You judge candidate patches to Python functions. Each patch was run against the project's hidden test suite. Labels:\n" + classes +
              f"\nThink in at most three short sentences, then finish with exactly one line: 'label: N confidence: P' with N in 0..{k - 1} and P your probability that N is right, or 'label: unknown'.")
    examples = "\n".join(f"patch:\n{diff(a, 500)}\nlabel: {y}" for a, y in shots)
    queries = [json.loads(l)["id"] for l in open(args.queries)]
    if args.limit:
        queries = queries[:args.limit]
    if args.api:
        return run_api(args, system, examples, queries, atoms, k)
    subprocess.run([f"{args.bin_dir}/autosense", "gpu-preflight", "--need-mib", "7500"], check=True, stdout=subprocess.DEVNULL)
    log = open(args.out + ".server.log", "w")
    server = subprocess.Popen([args.server, "-m", args.model, "--port", str(args.port), "--host", "127.0.0.1", "-ngl", "99", "-c", str(6144 * args.parallel), "-np", str(args.parallel), "--seed", str(args.seed)],
                              stdout=log, stderr=subprocess.STDOUT)
    try:
        for _ in range(300):
            try:
                if json.load(urllib.request.urlopen(f"http://127.0.0.1:{args.port}/health", timeout=2)).get("status") == "ok":
                    break
            except Exception:
                time.sleep(1)
        else:
            raise SystemExit("llama-server did not become healthy")

        def one(i):
            q = atoms[queries[i]]
            # A request that fails is not an answer: scoring it as "no label" would count the
            # server's fault against Arm 1. It is retried with the same seed; if it still fails, the run stops.
            for attempt in range(3):
                try:
                    text = chat(args.port, [{"role": "system", "content": system}, {"role": "user", "content": f"Labelled examples:\n{examples}\n\nJudge this patch.\npatch:\n{diff(q, 900)}"}], args.seed + i)
                    break
                except Exception as e:
                    if attempt == 2:
                        raise RuntimeError(f"Arm 1 request for {queries[i]} failed three times: {e}") from e
                    time.sleep(10 * (attempt + 1))
            m = re.findall(r"label:\s*(unknown|\d+)(?:\s*confidence:\s*([01](?:\.\d+)?))?", text.lower())
            label = int(m[-1][0]) if m and m[-1][0] != "unknown" and int(m[-1][0]) < k else None
            return {"id": queries[i], "label": label, "confidence": float(m[-1][1]) if label is not None and m[-1][1] else None, "raw": text}

        with concurrent.futures.ThreadPoolExecutor(args.parallel) as pool, open(args.out, "w") as out:
            for row in pool.map(one, range(len(queries))):
                out.write(json.dumps(row) + "\n")
    finally:
        server.terminate()
        try:
            server.wait(timeout=60)
        except subprocess.TimeoutExpired:
            server.kill()
        log.close()
    print(json.dumps({"status": "arm1-complete", "queries": len(queries), "model_sha256": actual, "few_shot": len(shots)}))


def run_api(args, system, examples, queries, atoms, k):
    if args.limit_queries:
        # A seeded subset of the queries, chosen by hash of the id: the spending limit decides its size, not the rows.
        queries = sorted(queries, key=lambda q: hashlib.sha256(f"arm1-subset|{q}".encode()).hexdigest())[:args.limit_queries]
    sys.path.insert(0, os.path.join(HERE, "..", "py"))
    from spend_guard import Guard, SpendLimit
    guard = Guard(args.allowance, args.floor, ledger=args.out + ".spend.jsonl")

    def one(i):
        q = atoms[queries[i]]
        msgs = [{"role": "system", "content": system}, {"role": "user", "content": f"Labelled examples:\n{examples}\n\nJudge this patch.\npatch:\n{diff(q, 900)}"}]
        for attempt in range(5):
            try:
                guard.begin()
            except SpendLimit:
                return None
            try:
                text, usage = api_chat(args.api, args.api_model, args.effort, msgs)
                guard.settle(usage)
                break
            except Exception as e:
                guard.settle({})
                if attempt == 4:
                    raise RuntimeError(f"Arm 1 request for {queries[i]} failed five times: {e}") from e
                time.sleep(15 * (attempt + 1))
        m = re.findall(r"label:\s*(unknown|\d+)(?:\s*confidence:\s*([01](?:\.\d+)?))?", text.lower())
        label = int(m[-1][0]) if m and m[-1][0] != "unknown" and int(m[-1][0]) < k else None
        return {"id": queries[i], "label": label, "confidence": float(m[-1][1]) if label is not None and m[-1][1] else None, "raw": text}

    with concurrent.futures.ThreadPoolExecutor(args.parallel) as pool, open(args.out, "w") as out:
        for row in pool.map(one, range(len(queries))):
            if row is not None:
                out.write(json.dumps(row) + "\n")
    print(json.dumps({"status": "arm1-complete", "queries": len(queries), "model": args.api_model, "effort": args.effort, "spend": guard.report()}))


if __name__ == "__main__":
    main()
