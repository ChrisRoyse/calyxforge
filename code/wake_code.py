"""Track C on the code cohort: the hash-pinned local model writes feature
functions; each is run in the sandbox over every atom, twice, and frozen as
an instrument only if it runs clean, is deterministic and is not constant.

The model sees Design-Train only: a few patches with their labels, the class
names, and what the measurement said about earlier candidates.
One invocation is one generation. The proposer is unloaded before it exits.
"""
import argparse
import difflib
import hashlib
import json
import os
import random
import re
import subprocess
import sys
import tempfile
import time
import urllib.request

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "py"))
from common import PROBE_ROWS, digest, sha256_file, split_ids, write_reading

SYSTEM = "You write small, pure Python functions. You answer only with code, no prose and no code fences."
TASK = """A record is a candidate patch to one Python function: `pre` is the function's source before the patch, `post` after it. The patch is a single small edit.
Each patch was run against the project's hidden test suite. Its label says what happened:
{classes}
Write {n} DIFFERENT feature functions that help tell these outcomes apart from the two source strings alone. Think about what the edit does to behaviour:
which values can change, whether an exception of some type becomes likely, whether the result still has the same type, whether a loop can stop ending,
whether the edited line is even reached. You may use the standard library (ast, difflib, re, tokenize, math). No files, no network, no randomness, no clock.

Format, exactly, for each function:
### FEATURE
def feature(pre: str, post: str) -> list:
    ...
    return [a, b, ...]   # 1 to 6 floats, the same count for every record
"""


def chat(port, messages, seed, temperature=0.5, max_tokens=2200):
    body = json.dumps({"messages": messages, "temperature": temperature, "seed": seed, "max_tokens": max_tokens}).encode()
    req = urllib.request.Request(f"http://127.0.0.1:{port}/v1/chat/completions", data=body, headers={"Content-Type": "application/json"})
    with urllib.request.urlopen(req, timeout=900) as r:
        return json.load(r)["choices"][0]["message"]["content"]


def gpu_used_by(pid):
    out = subprocess.run(["nvidia-smi", "--query-compute-apps=pid,used_memory", "--format=csv,noheader,nounits"], capture_output=True, text=True).stdout
    return sum(int(l.split(",")[1]) for l in out.splitlines() if l.strip() and int(l.split(",")[0]) == pid)


def diff(a, limit=900):
    d = "\n".join(l for l in difflib.unified_diff(a["pre"].split("\n"), a["post"].split("\n"), lineterm="", n=2) if not l.startswith(("---", "+++")))
    return d[:limit]


def functions(text):
    """Each top-level `def feature...(` in the model's answer, as its own candidate named `feature`.
    The model often numbers them (feature1, feature2) or adds headings; both are tolerated, nothing else is repaired."""
    lines = text.replace("```python", "").replace("```", "").split("\n")
    starts = [i for i, l in enumerate(lines) if re.match(r"def feature\w*\(", l)]
    out = []
    for a, b in zip(starts, starts[1:] + [len(lines)]):
        body = [lines[a]] + [l for l in lines[a + 1:b] if l.startswith((" ", "	")) or not l.strip()]
        out.append(re.sub(r"^def feature\w*\(", "def feature(", "\n".join(body)).rstrip())
    return out


def sandbox(image, cand_path, stdin, timeout=600):
    cmd = ["docker", "run", "--rm", "-i", "--network", "none", "--read-only", "--tmpfs", "/tmp:rw,size=64m",
           # The image holds the packages' test suites under /corpus; a candidate must not be able to read them. An empty mount hides them.
           "--tmpfs", "/corpus:ro,size=4k", "--cpus", "1", "--memory", "1g", "--pids-limit", "64",
           "-e", "PYTHONHASHSEED=0", "-v", f"{HERE}:/tools:ro", "-v", f"{cand_path}:/cand.py:ro", image, "python", "/tools/llm_feature_runner.py", "/cand.py"]
    try:
        p = subprocess.run(cmd, input=stdin, capture_output=True, text=True, timeout=timeout)
    except subprocess.TimeoutExpired:
        return None, "sandbox time limit exceeded"
    lines = p.stdout.strip().splitlines()
    if p.returncode != 0 or not lines:
        try:
            return None, json.loads(lines[-1])["error"]
        except Exception:
            return None, f"sandbox exit {p.returncode}: {p.stderr[-200:]}"
    return [json.loads(l) for l in lines], None


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--store", required=True)
    ap.add_argument("--data", required=True)
    ap.add_argument("--dataset", required=True)
    ap.add_argument("--image", required=True)
    ap.add_argument("--model", required=True)
    ap.add_argument("--model-sha256", required=True)
    ap.add_argument("--server", required=True)
    ap.add_argument("--prior", nargs="*", default=[])
    ap.add_argument("--prior-proposals", nargs="*", default=[])
    ap.add_argument("--generation", type=int, required=True)
    ap.add_argument("--calls", type=int, default=4)
    ap.add_argument("--per-call", type=int, default=3)
    ap.add_argument("--out", required=True)
    ap.add_argument("--seed", type=int, default=20261210)
    ap.add_argument("--port", type=int, default=9979)
    ap.add_argument("--bin-dir", default="target/release")
    args = ap.parse_args()
    actual = sha256_file(args.model)
    if actual != args.model_sha256:
        print(json.dumps({"code": "ERR_SEAL_MISMATCH", "message": f"model file hashes to {actual}, not the pinned {args.model_sha256}"}), file=sys.stderr)
        raise SystemExit(2)
    manifest = json.load(open(os.path.join(args.data, "manifest.json")))
    atoms = [json.loads(l) for l in open(os.path.join(args.data, "code_atoms.jsonl"))]
    train = set(split_ids(args.store, args.dataset, "proposer", "design-train", args.bin_dir))
    label = {}
    for line in open(os.path.join(args.data, "anchors.jsonl")):
        a = json.loads(line)
        if a["id"] in train:
            label[a["id"]] = a["y"]
    visible = [a for a in atoms if a["id"] in train]
    rng = random.Random(args.seed + args.generation)
    prior = []
    code_of = {}
    for d in args.prior_proposals:
        for f in sorted(os.listdir(d)):
            if f.endswith(".py"):
                code_of[f[:-3]] = open(os.path.join(d, f)).read()
    for path in args.prior:
        rep = json.load(open(path))
        done = set()
        for r in rep.get("certification", []):
            prior.append((r["verdict"] + (" on " + "; ".join(x.split(" ")[0] for x in r["admitted_on"]) if r["admitted_on"] else ""), r["name"]))
            done.add(r["name"])
        prior += [(r["status"], r["name"]) for r in rep.get("design_screen", []) if r["name"] not in done]
    os.makedirs(os.path.join(args.out, "proposals"), exist_ok=True)
    subprocess.run([f"{args.bin_dir}/autosense", "gpu-preflight", "--need-mib", "7000"], check=True, stdout=subprocess.DEVNULL)
    log = open(os.path.join(args.out, "llama-server.log"), "w")
    server = subprocess.Popen([args.server, "-m", args.model, "--port", str(args.port), "--host", "127.0.0.1", "-ngl", "99", "-c", "12288", "--seed", str(args.seed)], stdout=log, stderr=subprocess.STDOUT)
    raw, prompts, loaded = [], [], 0
    try:
        for _ in range(300):
            try:
                if json.load(urllib.request.urlopen(f"http://127.0.0.1:{args.port}/health", timeout=2)).get("status") == "ok":
                    break
            except Exception:
                time.sleep(1)
        else:
            raise SystemExit("llama-server did not become healthy")
        loaded = gpu_used_by(server.pid)
        classes = "\n".join(f"  {i}: {c}" for i, c in enumerate(manifest["classes"]))
        for call in range(args.calls):
            shown = rng.sample(visible, 8)
            lines = [TASK.format(classes=classes, n=args.per_call), "Examples (label, then the patch as a diff):"]
            for a in shown:
                lines += [f"label {label[a['id']]} ({manifest['classes'][label[a['id']]]}):", diff(a), ""]
            if prior:
                lines.append("Earlier feature functions and what the measurement said (write something different; build on what was admitted):")
                for status, name in prior[-10:]:
                    lines += [f"--- {status}:", code_of.get(name, name)[:500]]
            prompt = "\n".join(lines)
            prompts.append(prompt)
            text = chat(args.port, [{"role": "system", "content": SYSTEM}, {"role": "user", "content": prompt}], seed=args.seed + 100 * args.generation + call)
            raw += functions(text)
    finally:
        server.terminate()
        try:
            server.wait(timeout=60)
        except subprocess.TimeoutExpired:
            server.kill()
            server.wait()
        log.close()
    time.sleep(2)
    still = gpu_used_by(server.pid)
    if still:
        print(json.dumps({"code": "ERR_GPU_NOT_EXCLUSIVE", "message": f"proposer pid {server.pid} still holds {still} MiB"}), file=sys.stderr)
        raise SystemExit(2)
    prompt_sha = hashlib.sha256("\n\x1e\n".join(prompts).encode()).hexdigest()
    open(os.path.join(args.out, "prompts.txt"), "w").write("\n\n=====\n\n".join(prompts))
    open(os.path.join(args.out, "raw.txt"), "w").write("\n### FEATURE\n".join(raw))
    props = os.path.join(args.out, "proposals")
    with open(os.path.join(props, "ids.txt"), "w") as f:
        f.write("\n".join(a["id"] for a in atoms) + "\n")
    feed = "".join(json.dumps({"pre": a["pre"], "post": a["post"]}) + "\n" for a in atoms)
    head = "".join(json.dumps({"pre": a["pre"], "post": a["post"]}) + "\n" for a in atoms[:PROBE_ROWS])
    accepted, rejected, seen = [], [], set()
    image_id = subprocess.check_output(["docker", "image", "inspect", args.image, "--format", "{{.Id}}"], text=True).strip()
    for src in raw:
        name = "llm_" + hashlib.sha256(src.encode()).hexdigest()[:12]
        if name in seen or name in code_of:
            continue
        seen.add(name)
        with tempfile.NamedTemporaryFile("w", suffix=".py", delete=False, dir=args.out) as tf:
            tf.write(src + "\n")
        os.chmod(tf.name, 0o644)
        rows, err = sandbox(args.image, tf.name, feed)
        again, err2 = (None, None) if err else sandbox(args.image, tf.name, head)
        os.unlink(tf.name)
        err = err or err2
        if not err:
            arr = np.array(rows, dtype=np.float32)
            if arr.shape[0] != len(atoms):
                err = "did not return one row per atom"
            elif float(arr.std(axis=0).max()) == 0.0:
                err = "DEGENERATE_OUTPUT: constant on every atom"
            elif digest(arr) != digest(np.array(again, dtype=np.float32)):
                err = "ERR_NONDETERMINISTIC_TRANSFORM: two sandbox runs differ"
        if err:
            rejected.append({"name": name, "status": "COMPILE_REJECTED", "reason": err})
            continue
        open(os.path.join(props, name + ".py"), "w").write(src + "\n")
        write_reading(props, name, arr, arm="local-llm", track="local-llm", signal_kind="deterministic_transform", model_sha256=actual, determinism=(digest(arr), digest(np.array(again, dtype=np.float32))),
                      extra={"generation": args.generation, "prompt_sha256": prompt_sha, "source_sha256": hashlib.sha256(src.encode()).hexdigest(), "sandbox_image": image_id})
        accepted.append({"name": name, "cols": int(arr.shape[1])})
    json.dump({"accepted": accepted, "rejected": rejected}, open(os.path.join(args.out, "import.json"), "w"), indent=1)
    print(json.dumps({"status": "wake-complete", "generation": args.generation, "model_sha256": actual, "prompt_sha256": prompt_sha, "proposer_gpu_mib_while_loaded": loaded,
                      "proposer_gpu_mib_after_unload": still, "raw_functions": len(raw), "accepted": len(accepted), "rejected": len(rejected), "reject_reasons": [r["reason"][:90] for r in rejected]}))


if __name__ == "__main__":
    main()
