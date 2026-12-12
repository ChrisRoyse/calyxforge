"""Runs one package's test suite inside the container, optionally with one patch applied.

stdin: {"package": name, "patch": null | {"module": rel, "start": l1, "end": l2, "replacement": text},
        "deselect": [nodeid, ...], "suite_timeout": seconds, "test_timeout": seconds}
stdout: one JSON object. Nothing here reads the network or the clock for a decision."""
import json, os, shutil, subprocess, sys, time

CORPUS = "/corpus"

def sources():
    return json.load(open(os.path.join(CORPUS, "SOURCES.json")))

def register_fixtures():
    s = sources()
    for name in sorted(os.listdir(os.path.join(CORPUS, "_fixtures"))):
        shutil.copytree(os.path.join(CORPUS, "_fixtures", name), os.path.join(CORPUS, name))
        s[name] = {"version": "0", "import": name, "src": ".", "tests": "tests", "fixture": True, "sha256": None}
    shutil.rmtree(os.path.join(CORPUS, "_fixtures"))
    json.dump(s, open(os.path.join(CORPUS, "SOURCES.json"), "w"), indent=1, sort_keys=True)

def apply_patch(root, patch):
    path = os.path.join(root, patch["module"])
    lines = open(path, encoding="utf-8").read().split("\n")
    lines[patch["start"] - 1:patch["end"]] = patch["replacement"].split("\n")
    open(path, "w", encoding="utf-8").write("\n".join(lines))

def main():
    req = json.load(sys.stdin)
    info = sources()[req["package"]]
    work = "/tmp/w"
    shutil.copytree(os.path.join(CORPUS, req["package"]), work, symlinks=True)
    if req.get("patch"):
        apply_patch(work, req["patch"])
    out = "/tmp/result.json"
    env = dict(os.environ, HARNESS_OUT=out, PYTHONPATH=os.pathsep.join(["/harness", os.path.join(work, info["src"]), work]), HOME="/tmp", PYTHONHASHSEED="0")
    cmd = [sys.executable, "-m", "pytest", *info["tests"].split(), "-q", "-p", "harness_plugin", "-p", "no:cacheprovider", "--tb=short", "-o", "addopts=", "-W", "ignore",
           f"--timeout={req.get('test_timeout', 10)}", "--timeout-method=signal"]
    for d in req.get("deselect", []):
        cmd += ["--deselect", d]
    # Test files that could not be collected on the untouched code (a missing test-only dependency):
    # left out of every run, never edited.
    for g in req.get("ignore", []):
        cmd += ["--deselect", g] if "::" in g else ["--ignore", g]
    t0 = time.time()
    timed_out = False
    try:
        p = subprocess.run(cmd, cwd=work, env=env, capture_output=True, text=True, timeout=req.get("suite_timeout", 120))
        code, tail = p.returncode, (p.stdout[-600:] + p.stderr[-300:])
    except subprocess.TimeoutExpired:
        timed_out, code, tail = True, -9, "suite timeout"
    res = json.load(open(out)) if os.path.exists(out) else {"exit": code, "counts": {}, "failures": [], "collect_errors": []}
    res.update({"package": req["package"], "returncode": code, "suite_timeout": timed_out, "seconds": round(time.time() - t0, 2), "tail": tail if (code not in (0, 1) or not os.path.exists(out)) else ""})
    print(json.dumps(res))

if __name__ == "__main__":
    register_fixtures() if "--register-fixtures" in sys.argv else main()
