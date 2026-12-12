"""Known answers for fork-at-entry replay in code/trace_plugin.py. The traced functions take a lambda, which
pickle refuses, so only the forked replay can see them. Patches with known effects: an identical body ("same"),
a different value ("diff"), a body that raises TypeError ("type"). Run with the image's Python (3.12):
  python scripts/check_fork.py      (exits 1 on any mismatch)"""
import json, os, shutil, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
WANT = {"apply": {"same": "same", "diff": "diff", "raise": "type"}, "run": {"same": "same", "diff": "diff", "raise": "type"}}
with tempfile.TemporaryDirectory() as tmp:
    pkg = os.path.join(tmp, "pkg")
    shutil.copytree(os.path.join(HERE, "fork_truth"), pkg)
    mod = os.path.join(pkg, "fpkg", "__init__.py")
    targets = [
        {"file": mod, "qualname": "apply", "start": 1, "end": 2, "group": "apply", "patches": [
            {"id": "same", "replacement": "def apply(f, x):\n    return f(x) + 1 + 0"},
            {"id": "diff", "replacement": "def apply(f, x):\n    return f(x) + 2"},
            {"id": "raise", "replacement": "def apply(f, x):\n    return f(x) + None"}]},
        {"file": mod, "qualname": "Box.run", "start": 9, "end": 10, "group": "run", "patches": [
            {"id": "same", "replacement": "    def run(self, x):\n        return self.f(x) * 2"},
            {"id": "diff", "replacement": "    def run(self, x):\n        return self.f(x) * 3"},
            {"id": "raise", "replacement": "    def run(self, x):\n        return self.f(x) * None"}]},
    ]
    tf = os.path.join(tmp, "targets.json")
    json.dump(targets, open(tf, "w"))
    out = os.path.join(tmp, "out.json")
    env = dict(os.environ, TRACE_ROOT=pkg + "/", TRACE_OUT=out, TRACE_TARGETS=tf, PYTHONPATH=os.pathsep.join([os.path.join(HERE, "..", "code"), pkg]), PYTHONHASHSEED="0")
    p = subprocess.run([sys.executable, "-m", "pytest", "tests", "-q", "-p", "trace_plugin", "-p", "no:cacheprovider"], cwd=pkg, env=env, capture_output=True, text=True)
    forks = json.load(open(out))["forks"]
got = {g: (v[0][1] if v else None) for g, v in forks.items()}
bad = {g: (got.get(g), w) for g, w in WANT.items() if got.get(g) != w}
print(json.dumps({"pytest_exit": p.returncode, "forks": got, "mismatched": bad}))
sys.exit(1 if bad or p.returncode != 0 else 0)
