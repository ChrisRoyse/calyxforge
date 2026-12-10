"""Differential execution of one function and its candidate patches, inside
the sandbox. stdin: {"package", "module", "qualname", "patches": [{"id", "patch"}]}.
For the untouched function and for each patch: copy the package, apply the
patch, run exec_probe.py in a subprocess. Prints {"id", "exec_diff": [...],
"doctest": [...]} per patch. No test file is read or run."""
import json
import os
import shutil
import subprocess
import sys

CORPUS = "/corpus"
ARCH = {"AssertionError": 0, "TypeError": 1, "AttributeError": 1, "NameError": 1, "UnboundLocalError": 1, "KeyError": 2, "IndexError": 2, "LookupError": 2}


def probe(pkg, info, module, qualname, patch):
    work = "/tmp/probe"
    shutil.rmtree(work, ignore_errors=True)
    shutil.copytree(os.path.join(CORPUS, pkg), work, symlinks=True)
    if patch:
        path = os.path.join(work, patch["module"])
        lines = open(path, encoding="utf-8").read().split("\n")
        lines[patch["start"] - 1:patch["end"]] = patch["replacement"].split("\n")
        open(path, "w", encoding="utf-8").write("\n".join(lines))
    try:
        p = subprocess.run([sys.executable, "/tools/exec_probe.py", work, info["src"], module, qualname], capture_output=True, text=True, timeout=60, cwd="/tmp",
                           env=dict(os.environ, PYTHONHASHSEED="0", HOME="/tmp"))
        line = p.stdout.strip().splitlines()[-1] if p.stdout.strip() else ""
        return json.loads(line) if line.startswith("{") else {"import_error": "Crash", "calls": [], "doctest": [0, 0], "bound": False}
    except subprocess.TimeoutExpired:
        return {"import_error": "Timeout", "calls": [], "doctest": [0, 0], "bound": False}


def main():
    req = json.load(sys.stdin)
    info = json.load(open(os.path.join(CORPUS, "SOURCES.json")))[req["package"]]
    base = probe(req["package"], info, req["module"], req["qualname"], None)
    n = max(1, len(base["calls"]))
    base_ok = [c.startswith("ok:") for c in base["calls"]]
    for item in req["patches"]:
        m = probe(req["package"], info, req["module"], req["qualname"], item["patch"])
        same = diff = to = newly_ok = 0
        exc = [0, 0, 0, 0]
        if len(m["calls"]) == len(base["calls"]):
            for b, c in zip(base["calls"], m["calls"]):
                if c == b:
                    same += 1
                elif c == "timeout":
                    to += 1
                elif c.startswith("exc:"):
                    exc[ARCH.get(c[4:], 3)] += 1
                elif b.startswith("ok:"):
                    diff += 1
                else:
                    newly_ok += 1
        vec = [sum(base_ok) / n, same / n, diff / n, exc[0] / n, exc[1] / n, exc[2] / n, exc[3] / n, to / n, newly_ok / n,
               1.0 if m["import_error"] and not base["import_error"] else 0.0, 1.0 if base["import_error"] else 0.0, 1.0 if base["bound"] else 0.0]
        bt, bf = base["doctest"]
        mt, mf = m["doctest"]
        doc = [1.0 if bt > 0 else 0.0, min(1.0, max(0, bt) / 10.0), (max(0, mf - bf) / bt) if bt > 0 and mt >= 0 else 0.0, 1.0 if bt > 0 and mt < 0 else 0.0]
        print(json.dumps({"id": item["id"], "exec_diff": vec, "doctest": doc}), flush=True)


if __name__ == "__main__":
    main()
