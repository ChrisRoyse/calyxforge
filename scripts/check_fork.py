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
        # The untouched function never returns in a forked child, so every attempt times out and none is kept. The
        # attempts must still be counted and capped (v4: an uncounted attempt froze the test for seconds, over and over,
        # while a background thread filled the container's memory). Ten calls from one test: six attempts, no reading.
        {"file": mod, "qualname": "stuck", "start": 18, "end": 21, "group": "stuck", "patches": [{"id": "same", "replacement": "def stuck(f, x):\n    return f(x)"}]},
    ]
    tf = os.path.join(tmp, "targets.json")
    json.dump(targets, open(tf, "w"))
    out = os.path.join(tmp, "out.json")
    env = dict(os.environ, TRACE_ROOT=pkg + "/", TRACE_OUT=out, TRACE_TARGETS=tf, PYTHONPATH=os.pathsep.join([os.path.join(HERE, "..", "code"), pkg]), PYTHONHASHSEED="0")
    p = subprocess.run([sys.executable, "-m", "pytest", "tests", "-q", "-p", "trace_plugin", "-p", "no:cacheprovider"], cwd=pkg, env=env, capture_output=True, text=True)
    written = json.load(open(out))
    forks = written["forks"]
got = {g: (v[0][1] if v else None) for g, v in forks.items()}
bad = {g: (got.get(g), w) for g, w in WANT.items() if got.get(g) != w}
tries = written.get("fork_tries", {}).get("stuck")
if tries != 6 or forks.get("stuck"):
    bad["stuck_attempts"] = ([tries, forks.get("stuck")], [6, None])
# A test may replace the traced function with a Mock. Every attribute read on a Mock makes a new Mock, so a lookup that
# follows attributes without a bound never ends and takes all the memory it is given (v4: the container was killed at 3 GB).
# Known answer: the lookup returns None, inside a 1 GiB address-space limit and 20 seconds.
MOCK = """
import resource, sys, types
from unittest import mock
resource.setrlimit(resource.RLIMIT_AS, (1 << 30, 1 << 30))
import replay_probe as rp
class K:
    def f(self):
        return 1
with mock.patch.object(K, "f"):
    m = types.SimpleNamespace(K=K)
    print("mocked:", rp.raw_function(m, "K.f"))
print("plain:", rp.raw_function(types.SimpleNamespace(K=K), "K.f").__qualname__)
"""
try:
    q = subprocess.run([sys.executable, "-c", MOCK], env=dict(os.environ, PYTHONPATH=os.path.join(HERE, "..", "code")), capture_output=True, text=True, timeout=20)
    mocked = q.stdout.split()
except subprocess.TimeoutExpired:
    mocked = ["timeout"]
if mocked != ["mocked:", "None", "plain:", "K.f"]:
    bad["mocked_function_lookup"] = (mocked or q.stderr[-200:], ["mocked:", "None", "plain:", "K.f"])
# A replayed function that draws randomness (v4: dnspython's message ids) must give the same reading on a second run,
# or the untouched and patched calls read "diff" or "same" by chance. Known answer: two replays, same output.
import base64, pickle
with tempfile.TemporaryDirectory() as tmp:
    open(os.path.join(tmp, "draw.py"), "w").write("import os, random, time, uuid\ndef draw(n):\n    return (os.urandom(4).hex(), random.random(), uuid.uuid4().hex, time.time())[:n]\n")
    json.dump([["draw.py", "draw", base64.b64encode(pickle.dumps({"n": 4})).decode()]] * 2, open(os.path.join(tmp, "caps.json"), "w"))
    runs = [subprocess.run([sys.executable, os.path.join(HERE, "..", "code", "replay_probe.py"), tmp, ".", os.path.join(tmp, "caps.json")], capture_output=True, text=True, cwd=tmp,
                           env=dict(os.environ, PYTHONHASHSEED="0")).stdout.strip() for _ in range(2)]
draws_repeat = runs[0] == runs[1] and runs[0].count('"ok:') == 2
if not draws_repeat:
    bad["replay_draws_repeat"] = (runs, "two equal outputs, two ok calls")
print(json.dumps({"pytest_exit": p.returncode, "forks": got, "mocked_lookup": mocked, "replay_draws_repeat": draws_repeat, "mismatched": bad}))
sys.exit(1 if bad or p.returncode != 0 else 0)
