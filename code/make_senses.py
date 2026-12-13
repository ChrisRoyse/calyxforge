"""Host wrapper: computes instruments for the code cohort and writes them in
the format assay-sleep loads (float32 rows + ids.txt + a proposal JSON with
hashes and a two-run determinism probe).

  --family syntax   nine form-only sensors (the baseline panel): sizes, token
                    and AST histograms, hashed identifiers, frozen embedders
  --family static   patch-site kind, site context, dataflow, API surface
  --family exec     differential execution and doctest probes, in the sandbox
  --family trace    readings from the unpatched suite's trace and from replaying
                    captured arguments through patched code (ruling D19)

Nothing here reads an anchor or a test file.
"""
import argparse
import ast
import collections
import concurrent.futures
import difflib
import hashlib
import io
import json
import math
import os
import subprocess
import sys
import tokenize

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "py"))
from common import PROBE_ROWS, digest, sha256_file, sha256_tree, write_reading


def sandbox(image, argv, stdin, timeout=3600):
    cmd = ["docker", "run", "--rm", "-i", "--network", "none", "--read-only", "--tmpfs", "/tmp:rw,exec,size=768m", "--cpus", "1", "--memory", "2g", "--pids-limit", "256",
           "-e", "PYTHONHASHSEED=0", "-v", f"{HERE}:/tools:ro", image, *argv]
    return subprocess.run(cmd, input=stdin, capture_output=True, text=True, timeout=timeout)


def tools_hash():
    h = hashlib.sha256()
    for f in ("senses_static.py", "senses_exec.py", "exec_probe.py", "make_senses.py"):
        h.update(sha256_file(os.path.join(HERE, f)).encode())
    return h.hexdigest()


def emit(out, name, arr, probe_digest, track, kind, model):
    body = write_reading(out, name, arr, arm=track, track=track, signal_kind=kind, model_sha256=model, determinism=(digest(arr), probe_digest))
    print(name, arr.shape, "deterministic" if digest(arr) == probe_digest else "NONDETERMINISTIC", body["source"]["sha256"][:12], flush=True)


# ---- static ---------------------------------------------------------------
def static_rows(image, atoms):
    p = sandbox(image, ["python", "/tools/senses_static.py"], "".join(json.dumps(a) + "\n" for a in atoms))
    if p.returncode != 0:
        sys.exit("static senses failed: " + p.stderr[-1500:])
    return [json.loads(l) for l in p.stdout.splitlines()]


def family_static(args, atoms):
    rows = static_rows(args.image, atoms)
    again = static_rows(args.image, atoms[:PROBE_ROWS])
    assert [r["id"] for r in rows] == [a["id"] for a in atoms]
    model = "image:" + args.image_id + "+tools:" + tools_hash()
    for fam in ("site_kind", "site_context", "dataflow", "api_surface"):
        arr = np.array([r[fam] for r in rows], dtype=np.float32)
        emit(args.out, fam, arr, digest(np.array([r[fam] for r in again], dtype=np.float32)), "static-analysis", "deterministic_transform", model)


# ---- exec -----------------------------------------------------------------
def exec_rows(args, atoms, patches):
    groups = collections.OrderedDict()
    for a in atoms:
        groups.setdefault((a["package"], a["module"], a["qualname"]), []).append({"id": a["id"], "patch": patches[a["id"]]})
    def one(item):
        (pkg, module, qual), ps = item
        try:
            p = sandbox(args.image, ["python", "/tools/senses_exec.py"], json.dumps({"package": pkg, "module": module, "qualname": qual, "patches": ps}), timeout=900)
            got = {r["id"]: r for r in map(json.loads, [l for l in p.stdout.splitlines() if l.startswith("{")])}
        except subprocess.TimeoutExpired:
            got = {}
        # A patch the sandbox gave no record for reads as "nothing observed", flagged in the last column.
        return [got.get(x["id"], {"id": x["id"], "exec_diff": [0.0] * 12, "doctest": [0.0] * 4, "missing": True}) for x in ps]
    with concurrent.futures.ThreadPoolExecutor(args.workers) as pool:
        out = [r for rs in pool.map(one, groups.items()) for r in rs]
    by = {r["id"]: r for r in out}
    return [by[a["id"]] for a in atoms]


def family_exec(args, atoms):
    patches = {}
    for line in open(os.path.join(args.raw, "mutants.jsonl")):
        m = json.loads(line)
        patches[m["id"]] = m["patch"]
    rows = exec_rows(args, atoms, patches)
    # Determinism probe: the whole functions that cover the first rows, run again.
    first = {(a["package"], a["module"], a["qualname"]) for a in atoms[:PROBE_ROWS]}
    subset = [a for a in atoms if (a["package"], a["module"], a["qualname"]) in first]
    again = {r["id"]: r for r in exec_rows(args, subset, patches)}
    model = "image:" + args.image_id + "+tools:" + tools_hash()
    missing = sum(1 for r in rows if r.get("missing"))
    print(json.dumps({"exec_rows": len(rows), "no_record": missing}), flush=True)
    for fam in ("exec_diff", "doctest"):
        arr = np.array([r[fam] + [1.0 if r.get("missing") else 0.0] for r in rows], dtype=np.float32)
        probe = np.array([again[a["id"]][fam] + [1.0 if again[a["id"]].get("missing") else 0.0] for a in atoms[:PROBE_ROWS]], dtype=np.float32)
        emit(args.out, fam, arr, digest(probe), "sandboxed-execution", "deterministic_transform", model)


# ---- trace and replay -------------------------------------------------------
TRACE_TOOLS = ("trace_plugin.py", "trace_runner.py", "replay_probe.py", "senses_replay.py", "make_trace.py", "trace_features.py", "seccomp_replay.json")


def trace_arrays(trace_dir, atoms):
    import trace_features as tf
    entries, replay, entry = tf.load(trace_dir)
    for what, have in (("trace", entries), ("replay", replay), ("entry replay", entry)):
        gone = [a["id"] for a in atoms if a["id"] not in have]
        if gone:
            sys.exit(f"{len(gone)} atoms have no {what} record in {trace_dir} (first: {gone[0]}); run code/make_trace.py to the end first")
    got = [tf.blocks(entries[a["id"]], replay[a["id"]], entry[a["id"]]) for a in atoms]
    return {k: np.array([g[k] for g in got], dtype=np.float32) for k in tf.NAMES}


def family_trace(args, atoms):
    import shutil
    import tempfile
    import trace_features as tf
    full = trace_arrays(args.trace, atoms)
    # Determinism probe: the whole pipeline again (suite trace, both replays) for the functions that cover the first rows.
    key = lambda a: (a["package"], a["module"], a["qualname"])
    first = {key(a) for a in atoms[:PROBE_ROWS]}
    tmp = tempfile.mkdtemp(dir=args.out, prefix="probe_")
    try:
        with open(os.path.join(tmp, "code_atoms.jsonl"), "w") as f:
            f.writelines(json.dumps(a) + "\n" for a in atoms if key(a) in first)
        for stage in ("trace", "replay", "entry"):
            subprocess.run([sys.executable, os.path.join(HERE, "make_trace.py"), "--data", tmp, "--raw", args.raw, "--image", args.image, "--out", os.path.join(tmp, "trace"), "--stage", stage,
                            "--workers", str(args.workers), "--untraced-from", args.trace, "--trace-cohort", args.data, "--fork-replay"], check=True, stdout=sys.stderr)
        again = trace_arrays(os.path.join(tmp, "trace"), atoms[:PROBE_ROWS])
    finally:
        shutil.rmtree(tmp, ignore_errors=True)
    h = hashlib.sha256()
    for f in TRACE_TOOLS:
        h.update(sha256_file(os.path.join(HERE, f)).encode())
    model = "image:" + args.image_id + "+tools:" + h.hexdigest()
    for name in tf.NAMES:
        emit(args.out, name, full[name], digest(again[name]), "differential-replay" if name in tf.REPLAY else "pre-patch-trace", "deterministic_transform", model)


# ---- syntax (baseline) ----------------------------------------------------
TOK = [tokenize.NAME, tokenize.NUMBER, tokenize.STRING, tokenize.OP, tokenize.NEWLINE, tokenize.INDENT, tokenize.COMMENT, tokenize.NL]
NODES = ["Assign", "AugAssign", "Return", "If", "For", "While", "Try", "With", "Raise", "Call", "Compare", "BinOp", "BoolOp", "UnaryOp", "Subscript", "Attribute", "Name", "Constant",
         "Lambda", "ListComp", "Yield", "Assert", "Expr", "Pass"]


def tok_hist(src):
    c = collections.Counter()
    try:
        for t in tokenize.generate_tokens(io.StringIO(src).readline):
            c[t.type] += 1
    except (tokenize.TokenError, IndentationError):
        pass
    n = max(1, sum(c.values()))
    return [c[t] / n for t in TOK] + [math.log1p(n) / 8.0]


def node_hist(src):
    c = collections.Counter(type(n).__name__ for n in ast.walk(ast.parse(src)))
    return [math.log1p(c[k]) / 4.0 for k in NODES]


def hashed(tokens, dim=32):
    v = [0.0] * dim
    for t in tokens:
        h = int(hashlib.sha256(t.encode()).hexdigest()[:8], 16)
        v[h % dim] += 1.0 if (h >> 16) & 1 else -1.0
    return v


def idents(src):
    return [n.id for n in ast.walk(ast.parse(src)) if isinstance(n, ast.Name)] + [n.attr for n in ast.walk(ast.parse(src)) if isinstance(n, ast.Attribute)]


def diff_text(a):
    return "\n".join(l for l in difflib.unified_diff(a["pre"].split("\n"), a["post"].split("\n"), lineterm="", n=1) if not l.startswith(("---", "+++")))


def syntax_array(name, atoms):
    if name == "diff_size":
        return np.array([[math.log1p(len(a["pre"])) / 10, math.log1p(len(a["post"])) / 10, (len(a["post"]) - len(a["pre"])) / 20.0, math.log1p(a["pre"].count("\n")) / 6,
                          sum(1 for l in diff_text(a).split("\n") if l.startswith(("+", "-"))) / 10.0] for a in atoms], dtype=np.float32)
    if name == "token_hist_pre":
        return np.array([tok_hist(a["pre"]) for a in atoms], dtype=np.float32)
    if name == "token_hist_delta":
        return np.array([[x - y for x, y in zip(tok_hist(a["post"]), tok_hist(a["pre"]))] for a in atoms], dtype=np.float32) * 50.0
    if name == "ast_hist_pre":
        return np.array([node_hist(a["pre"]) for a in atoms], dtype=np.float32)
    if name == "ast_hist_delta":
        return np.array([[x - y for x, y in zip(node_hist(a["post"]), node_hist(a["pre"]))] for a in atoms], dtype=np.float32) * 10.0
    if name == "ident_hash_pre":
        return np.array([hashed(idents(a["pre"])) for a in atoms], dtype=np.float32)
    texts = [a["pre"][:1500] for a in atoms] if name.endswith("__pre") else [diff_text(a)[:1500] for a in atoms]
    sys.path.insert(0, os.path.join(HERE, "..", "py"))
    import frozen_panel as fp
    repo, loader = {"bge_small": ("BAAI/bge-small-en-v1.5", fp.st_encoder), "potion_32m": ("minishlab/potion-base-32M", fp.static_encoder)}[name.split("__")[0]]
    return np.asarray(loader(repo)(texts), dtype=np.float32)


SYNTAX = ["diff_size", "token_hist_pre", "token_hist_delta", "ast_hist_pre", "ast_hist_delta", "ident_hash_pre", "bge_small__pre", "bge_small__diff", "potion_32m__diff"]


def family_syntax(args, atoms):
    import frozen_panel as fp
    for name in SYNTAX:
        arr = syntax_array(name, atoms)
        probe = subprocess.run([sys.executable, __file__, "--data", args.data, "--out", args.out, "--image", args.image, "--family", "syntax", "--probe", name],
                               capture_output=True, text=True, check=True).stdout.strip().splitlines()[-1]
        repo = {"bge_small": "BAAI/bge-small-en-v1.5", "potion_32m": "minishlab/potion-base-32M"}.get(name.split("__")[0])
        model = sha256_tree(fp.snapshot(repo)) if repo else "none:form-only:" + sha256_file(__file__)
        emit(args.out, name, arr, probe, "frozen-panel", "frozen_embedder" if repo else "form_only_syntax", model)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--data", required=True)
    ap.add_argument("--raw")
    ap.add_argument("--image", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--trace", help="directory make_trace.py wrote (for --family trace)")
    ap.add_argument("--family", required=True, choices=["syntax", "static", "exec", "trace"])
    ap.add_argument("--workers", type=int, default=16)
    ap.add_argument("--probe")
    args = ap.parse_args()
    atoms = [json.loads(l) for l in open(os.path.join(args.data, "code_atoms.jsonl"))]
    if args.probe:
        print(digest(syntax_array(args.probe, atoms[:PROBE_ROWS])))
        return
    args.image_id = subprocess.check_output(["docker", "image", "inspect", args.image, "--format", "{{.Id}}"], text=True).strip()
    os.makedirs(args.out, exist_ok=True)
    with open(os.path.join(args.out, "ids.txt"), "w") as f:
        f.write("\n".join(a["id"] for a in atoms) + "\n")
    {"syntax": family_syntax, "static": family_static, "exec": family_exec, "trace": family_trace}[args.family](args, atoms)


if __name__ == "__main__":
    main()
