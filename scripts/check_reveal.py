"""Known answers for the D23 use codes of code/trace_plugin.py: a tiny package and tests whose use of each
returned value is known by construction. Run with the image's Python (3.12):
  python scripts/check_reveal.py            (from the repo root; exits 1 on any mismatch)"""
import json, os, shutil, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
WANT = {"T::test_ut": ["compared"], "test_compare": ["compared"], "test_discard": ["discarded"], "test_passed_on": ["other"], "test_raised": ["raised"],
        "test_store_check": ["checked_later"], "test_store_late_check": ["checked_later"], "test_store_unused": ["stored_unused"], "test_store_used": ["stored_used"],
        "test_two_calls": ["stored_unused", "checked_later"]}
with tempfile.TemporaryDirectory() as tmp:
    pkg = os.path.join(tmp, "pkg")
    shutil.copytree(os.path.join(HERE, "reveal_truth"), pkg)
    out = os.path.join(tmp, "out.json")
    env = dict(os.environ, TRACE_ROOT=pkg + "/", TRACE_OUT=out, PYTHONPATH=os.pathsep.join([os.path.join(HERE, "..", "code"), pkg]), PYTHONHASHSEED="0")
    subprocess.run([sys.executable, "-m", "pytest", "tests", "-q", "-p", "trace_plugin", "-p", "no:cacheprovider"], cwd=pkg, env=env, check=True, capture_output=True)
    got = {k.split("test_a.py::")[-1]: v for k, v in json.load(open(out))["entry_use"].items()}
bad = {k: (got.get(k), v) for k, v in WANT.items() if got.get(k) != v}
print(json.dumps({"cases": len(WANT), "mismatched": bad}))
sys.exit(1 if bad else 0)
