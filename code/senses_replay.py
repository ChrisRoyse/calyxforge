"""Differential replay of one function and its candidate patches, in the sandbox.
stdin: {"package", "captures": [[module_rel, qualname, base64 pickle]], "patches": [{"id", "patch"}]}.
For the untouched tree (twice: a call that differs between the two reads "unusable") and for each patched tree: run replay_probe.py. Prints, per
patch, one code per capture saying how the patched call differed from the untouched one:
  same | diff (both returned, different value or argument state) | assert | type | key | other
  (patched call raised a different exception) | timeout | newly_ok | unusable
No test file is read or run."""
import json
import os
import shutil
import subprocess
import sys

CORPUS = "/corpus"
ARCH = {"AssertionError": "assert", "TypeError": "type", "AttributeError": "type", "NameError": "type", "UnboundLocalError": "type", "KeyError": "key", "IndexError": "key", "LookupError": "key"}


def probe(pkg, info, patch):
    work = "/tmp/probe"
    shutil.rmtree(work, ignore_errors=True)
    shutil.copytree(os.path.join(CORPUS, pkg), work, symlinks=True)
    if patch:
        path = os.path.join(work, patch["module"])
        lines = open(path, encoding="utf-8").read().split("\n")
        lines[patch["start"] - 1:patch["end"]] = patch["replacement"].split("\n")
        open(path, "w", encoding="utf-8").write("\n".join(lines))
    try:
        p = subprocess.run([sys.executable, "/tools/replay_probe.py", work, info["src"], "/tmp/caps.json"], capture_output=True, text=True, timeout=300, cwd="/tmp",
                           env=dict(os.environ, PYTHONHASHSEED="0", HOME="/tmp"))
        line = p.stdout.strip().splitlines()[-1] if p.stdout.strip() else ""
        return json.loads(line) if line.startswith("{") else {"crash": "Crash", "calls": []}
    except subprocess.TimeoutExpired:
        return {"crash": "Timeout", "calls": []}


def main():
    req = json.load(sys.stdin)
    info = json.load(open(os.path.join(CORPUS, "SOURCES.json")))[req["package"]]
    json.dump(req["captures"], open("/tmp/caps.json", "w"))
    base = probe(req["package"], info, None)
    # The untouched tree twice: a call whose result differs between the two cannot tell a patch from no patch, and reads
    # "unusable" (v4: semantic-version's LegacySpec.__iter__ yields a set in memory-address order, which no seed fixes).
    again = probe(req["package"], info, None)
    if len(again["calls"]) == len(base["calls"]):
        base["calls"] = [b if b == a else "unusable:unstable" for b, a in zip(base["calls"], again["calls"])]
    else:
        base["calls"] = ["unusable:unstable"] * len(base["calls"])
    print(json.dumps({"base": True, "crash": base.get("crash"), "calls": [c.split(":")[0] + (":" + c.split(":")[1] if c.startswith(("exc", "unusable")) else "") for c in base["calls"]]}), flush=True)
    for item in req["patches"]:
        m = probe(req["package"], info, item["patch"])
        codes = []
        if len(m["calls"]) == len(base["calls"]):
            for b, c in zip(base["calls"], m["calls"]):
                if b.startswith("unusable") or b == "timeout":
                    codes.append("unusable")
                elif c == b:
                    codes.append("same")
                elif c == "timeout":
                    codes.append("timeout")
                elif c.startswith("exc:"):
                    codes.append(ARCH.get(c[4:], "other"))
                elif c.startswith("unusable"):
                    codes.append("other")
                elif b.startswith("ok:"):
                    codes.append("diff")
                else:
                    codes.append("newly_ok")
        print(json.dumps({"id": item["id"], "codes": codes, "crash": m.get("crash")}), flush=True)


if __name__ == "__main__":
    main()
