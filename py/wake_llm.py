"""Track C wake phase: a hash-pinned local coder model proposes transforms.

One invocation is one generation:
  1. need-based GPU preflight, then start llama-server on the pinned GGUF;
  2. prompt with (a) the typed input schema, (b) sampled panel collisions from
     Design-Train, (c) the candidate grammar, (d) earlier candidates and what
     happened to them;
  3. write every raw line the model produced to raw.jsonl, untouched;
  4. stop the server and check that its GPU memory is released;
  5. hand raw.jsonl to `autosense-run import-llm`, which freezes what parses
     and logs what does not.

The model sees Design-Train material only: the collision packets and the word
fields both come from role-checked commands run as the proposer.
"""
import argparse
import hashlib
import json
import os
import random
import subprocess
import sys
import time
import urllib.request

sys.path.insert(0, os.path.dirname(__file__))
from common import sha256_file

GRAMMAR = """A candidate is one JSON object on one line:
{"levels": M, "expr": EXPR}
M is an integer from 2 to 12; the transform's output is EXPR reduced modulo M.
EXPR is one of:
{"op":"table","col":C}            C in 0..7, the table column rounded to an integer
{"op":"graph","col":C}            C in 0..3, a graph count
{"op":"word_lut","field":F}       an integer looked up from which word of word-field F the text contains;
                                  the lookup table is fitted for you, but ONLY if the word_lut is directly
                                  added to or subtracted from a numeric EXPR
{"op":"add","a":EXPR,"b":EXPR}    also "sub", "mul", "abs_diff", "xor"
{"op":"mod","of":EXPR,"m":K}      K from 2 to 12
A transform sees one record's table, graph and text. It cannot see the label, the record id, or other records."""

SYSTEM = "You design small deterministic feature transforms. You answer only with JSON lines, no prose, no code fences."


def chat(port, messages, seed, temperature, max_tokens=1400):
    body = json.dumps({"messages": messages, "temperature": temperature, "seed": seed, "max_tokens": max_tokens}).encode()
    req = urllib.request.Request(f"http://127.0.0.1:{port}/v1/chat/completions", data=body, headers={"Content-Type": "application/json"})
    with urllib.request.urlopen(req, timeout=600) as r:
        return json.load(r)["choices"][0]["message"]["content"]


def gpu_used_by(pid):
    out = subprocess.run(["nvidia-smi", "--query-compute-apps=pid,used_memory", "--format=csv,noheader,nounits"], capture_output=True, text=True).stdout
    return sum(int(l.split(",")[1]) for l in out.splitlines() if l.strip() and int(l.split(",")[0]) == pid)


def spec_name(v):
    """The candidate name inside a proposal's source, wherever the encoding puts it."""
    if isinstance(v, dict):
        if isinstance(v.get("name"), str):
            return v["name"]
        for x in v.values():
            n = spec_name(x)
            if n:
                return n
    return None


def build_prompt(inputs, collisions, groups, prior, n):
    lines = ["Each record has three parts.",
             "table: 8 numbers, each an integer 0..5 plus small noise.",
             "graph: 4 integer counts, each 0..5.",
             "text: a short sentence. Word fields (exactly one word of each field appears in every text):"]
    for k, f in enumerate(inputs["word_fields"]):
        lines.append(f"  field {k}: {', '.join(f)}")
    lines += ["", "Records come in groups (a group is one hidden object seen several times). Every record of a group has the",
              "same label, 0..5. The current sensors read nothing about the label or about which group a record is from:",
              "no single table column, graph count or word says anything on its own.",
              "", "Pairs of records the current sensors cannot tell apart although their labels differ:"]
    for c in collisions:
        lines.append(json.dumps({"label": c["y_a"], **c["shadows_a"]}))
        lines.append(json.dumps({"label": c["y_b"], **c["shadows_b"]}))
    lines += ["", "Whole groups (table rounded). Inside a group some parts change from record to record, yet something computed",
              "from two parts together stays the same:"]
    for g in groups:
        lines.append(f"group with label {g['label']}:")
        lines += ["  " + json.dumps(r) for r in g["records"]]
    lines += ["", GRAMMAR, ""]
    if prior:
        lines.append("Earlier candidates and what the measurement said (do not repeat them; build on what worked):")
        lines += [f"  {p['status']}: {p['show']}" for p in prior]
        lines.append("")
    lines += [f"Propose {n} NEW candidates that combine parts of a record so that the result is the same for every record of",
              "a group, or predicts the label. Think about sums and differences of two parts reduced modulo a small number.",
              f"Output exactly {n} lines, one JSON candidate per line, nothing else."]
    return "\n".join(lines)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--store", required=True)
    ap.add_argument("--data", required=True)
    ap.add_argument("--dataset", required=True)
    ap.add_argument("--model", required=True)
    ap.add_argument("--model-sha256", required=True, help="the pin; the run refuses if the file does not match")
    ap.add_argument("--server", required=True, help="path to llama-server")
    ap.add_argument("--collisions", required=True)
    ap.add_argument("--prior", nargs="*", default=[], help="sleep reports of earlier generations")
    ap.add_argument("--prior-proposals", nargs="*", default=[], help="proposal directories of earlier generations, to print their expressions")
    ap.add_argument("--generation", type=int, required=True)
    ap.add_argument("--budget", type=int, default=32)
    ap.add_argument("--out", required=True)
    ap.add_argument("--seed", type=int, default=20261210)
    ap.add_argument("--temperature", type=float, default=0.4)
    ap.add_argument("--port", type=int, default=9977)
    ap.add_argument("--need-mib", type=int, default=7000)
    ap.add_argument("--bin-dir", default="target/release")
    args = ap.parse_args()

    actual = sha256_file(args.model)
    if actual != args.model_sha256:
        print(json.dumps({"code": "ERR_SEAL_MISMATCH", "message": f"model file hashes to {actual}, not the pinned {args.model_sha256}"}), file=sys.stderr)
        raise SystemExit(2)
    common = ["--store", args.store, "--data", args.data, "--dataset", args.dataset]
    inputs = json.loads(subprocess.check_output([f"{args.bin_dir}/autosense-run", "describe-inputs", *common]))
    packets = json.load(open(args.collisions))["collisions"]
    rng = random.Random(args.seed + args.generation)
    prior, seen = [], set()
    shows = {}
    for d in args.prior_proposals:
        for f in sorted(os.listdir(d)):
            if f.endswith(".json"):
                p = json.load(open(os.path.join(d, f)))
                name = spec_name(p.get("source"))
                if name and "show" in p:
                    shows[name] = p["show"]
    for path in args.prior:
        rep = json.load(open(path))
        for f in rep.get("_shows", []):
            shows[f["name"]] = f["show"]
        for r in rep.get("certification", []):
            prior.append({"status": r["verdict"] + (" on " + "; ".join(a.split(" ")[0] for a in r["admitted_on"]) if r["admitted_on"] else ""), "name": r["name"]})
            seen.add(r["name"])
        for r in rep.get("design_screen", []):
            if r["name"] not in seen:
                prior.append({"status": r["status"], "name": r["name"]})
    prior = [{"status": p["status"], "show": shows.get(p["name"], p["name"])} for p in prior]

    os.makedirs(args.out, exist_ok=True)
    subprocess.run([f"{args.bin_dir}/autosense", "gpu-preflight", "--need-mib", str(args.need_mib)], check=True, stdout=subprocess.DEVNULL)
    log = open(os.path.join(args.out, "llama-server.log"), "w")
    server = subprocess.Popen([args.server, "-m", args.model, "--port", str(args.port), "--host", "127.0.0.1", "-ngl", "99", "-c", "8192", "--seed", str(args.seed)],
                              stdout=log, stderr=subprocess.STDOUT)
    raw_path = os.path.join(args.out, "raw.jsonl")
    prompts, loaded_mib = [], 0
    try:
        for _ in range(300):
            try:
                if json.load(urllib.request.urlopen(f"http://127.0.0.1:{args.port}/health", timeout=2)).get("status") == "ok":
                    break
            except Exception:
                time.sleep(1)
        else:
            raise SystemExit("llama-server did not become healthy")
        loaded_mib = gpu_used_by(server.pid)
        per_call = 8
        with open(raw_path, "w") as raw:
            for call in range(args.budget // per_call):
                prompt = build_prompt(inputs, rng.sample(packets, 3), rng.sample(inputs["group_samples"], 3), prior[-40:], per_call)
                prompts.append(prompt)
                text = chat(args.port, [{"role": "system", "content": SYSTEM}, {"role": "user", "content": prompt}],
                            seed=args.seed + 100 * args.generation + call, temperature=args.temperature)
                for line in text.splitlines():
                    line = line.strip().strip("`")
                    if line and line != "json":
                        raw.write(line + "\n")
    finally:
        server.terminate()
        try:
            server.wait(timeout=60)
        except subprocess.TimeoutExpired:
            server.kill()
            server.wait()
        log.close()
    # Hard unload: the proposer must hold no GPU memory when the sleep phase starts.
    time.sleep(2)
    still = gpu_used_by(server.pid)
    if still:
        print(json.dumps({"code": "ERR_GPU_NOT_EXCLUSIVE", "message": f"proposer pid {server.pid} still holds {still} MiB"}), file=sys.stderr)
        raise SystemExit(2)
    prompt_sha = hashlib.sha256("\n\x1e\n".join(prompts).encode()).hexdigest()
    with open(os.path.join(args.out, "prompts.txt"), "w") as f:
        f.write("\n\n=====\n\n".join(prompts))
    imported = json.loads(subprocess.check_output([f"{args.bin_dir}/autosense-run", "import-llm", *common, "--raw", raw_path, "--out", os.path.join(args.out, "proposals"),
                                                   "--generation", str(args.generation), "--model-sha256", actual, "--prompt-sha256", prompt_sha]))
    print(json.dumps({"status": "wake-complete", "generation": args.generation, "model_sha256": actual, "prompt_sha256": prompt_sha,
                      "proposer_gpu_mib_while_loaded": loaded_mib, "proposer_gpu_mib_after_unload": still,
                      "raw_lines": sum(1 for _ in open(raw_path)), "accepted": len(imported["accepted"]), "rejected": len(imported["rejected"]),
                      "duplicates": imported["duplicates"], "accepted_shows": [a["show"] for a in imported["accepted"]]}))


if __name__ == "__main__":
    main()
