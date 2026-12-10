"""Arm 1: the standalone local model, prompted directly. No panel, no gate.

Few-shot examples are Design-Train records with their labels (read as the
proposer). For every query record the model reasons briefly and answers
`label: N confidence: P`, or `label: unknown`. Output is one JSON line per
query: id, label (or null), confidence, and the raw answer.

Scoring is not done here; the sealed executor scores every arm the same way.
"""
import argparse
import concurrent.futures
import json
import os
import random
import re
import subprocess
import sys
import time
import urllib.request

sys.path.insert(0, os.path.dirname(__file__))
from common import sha256_file, split_ids

SYSTEM = ("You classify records. Each record has a table of 8 numbers, a graph of 4 counts and a text. "
          "The label is an integer 0..5. Think step by step in at most three short sentences, then finish with exactly one line: "
          "'label: N confidence: P' where P is your probability (0..1) that N is right, or 'label: unknown' if you cannot tell.")


def show(r):
    return json.dumps({"table": [round(v, 2) for v in r["table"]], "graph": r["graph"], "text": r["text"]})


def chat(port, messages, seed):
    body = json.dumps({"messages": messages, "temperature": 0.2, "seed": seed, "max_tokens": 160}).encode()
    req = urllib.request.Request(f"http://127.0.0.1:{port}/v1/chat/completions", data=body, headers={"Content-Type": "application/json"})
    with urllib.request.urlopen(req, timeout=600) as r:
        return json.load(r)["choices"][0]["message"]["content"]


def parse(text):
    m = re.findall(r"label:\s*(unknown|[0-5])(?:\s*confidence:\s*([01](?:\.\d+)?))?", text.lower())
    if not m or m[-1][0] == "unknown":
        return None, None
    return int(m[-1][0]), float(m[-1][1]) if m[-1][1] else None


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--store", required=True)
    ap.add_argument("--data", required=True)
    ap.add_argument("--dataset", required=True)
    ap.add_argument("--queries", required=True, help="JSON lines of shadows to classify")
    ap.add_argument("--out", required=True)
    ap.add_argument("--model", required=True)
    ap.add_argument("--model-sha256", required=True)
    ap.add_argument("--server", required=True)
    ap.add_argument("--shots-per-class", type=int, default=2)
    ap.add_argument("--seed", type=int, default=20261210)
    ap.add_argument("--port", type=int, default=9978)
    ap.add_argument("--parallel", type=int, default=8)
    ap.add_argument("--limit", type=int, default=0)
    ap.add_argument("--bin-dir", default="target/release")
    args = ap.parse_args()
    actual = sha256_file(args.model)
    if actual != args.model_sha256:
        print(json.dumps({"code": "ERR_SEAL_MISMATCH", "message": "model file does not match its pin"}), file=sys.stderr)
        raise SystemExit(2)
    train_ids = set(split_ids(args.store, args.dataset, "proposer", "design-train", args.bin_dir))
    shadows = {}
    for line in open(os.path.join(args.data, "shadows.jsonl")):
        r = json.loads(line)
        if r["id"] in train_ids:
            shadows[r["id"]] = r
    by_label = {}
    for line in open(os.path.join(args.data, "anchors.jsonl")):
        a = json.loads(line)
        if a["id"] in train_ids:
            by_label.setdefault(a["y"], []).append(a["id"])
    rng = random.Random(args.seed)
    shots = [(shadows[i], y) for y in sorted(by_label) for i in rng.sample(sorted(by_label[y]), args.shots_per_class)]
    rng.shuffle(shots)
    examples = "\n".join(f"record: {show(r)}\nlabel: {y}" for r, y in shots)
    queries = [json.loads(l) for l in open(args.queries)]
    if args.limit:
        queries = queries[:args.limit]

    subprocess.run([f"{args.bin_dir}/autosense", "gpu-preflight", "--need-mib", "7500"], check=True, stdout=subprocess.DEVNULL)
    log = open(args.out + ".server.log", "w")
    server = subprocess.Popen([args.server, "-m", args.model, "--port", str(args.port), "--host", "127.0.0.1", "-ngl", "99",
                               "-c", str(3072 * args.parallel), "-np", str(args.parallel), "--seed", str(args.seed)], stdout=log, stderr=subprocess.STDOUT)
    try:
        for _ in range(300):
            try:
                if json.load(urllib.request.urlopen(f"http://127.0.0.1:{args.port}/health", timeout=2)).get("status") == "ok":
                    break
            except Exception:
                time.sleep(1)
        else:
            raise SystemExit("llama-server did not become healthy")

        def one(k):
            q = queries[k]
            text = chat(args.port, [{"role": "system", "content": SYSTEM},
                                    {"role": "user", "content": f"Labelled examples:\n{examples}\n\nClassify this record.\nrecord: {show(q)}"}], args.seed + k)
            label, conf = parse(text)
            return {"id": q["id"], "label": label, "confidence": conf, "raw": text}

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


if __name__ == "__main__":
    main()
