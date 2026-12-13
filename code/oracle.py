"""Host side of the ME-JEPA-Code.v2 oracle: runs every candidate patch in the
pinned image with no network, and writes the raw record. It judges nothing:
`autosense audit-oracle` reads these files and decides what is valid.

Stages (each resumable; a finished record is never rerun):
  probe     one unpatched run per package; test files that fail to collect there
            (a missing test-only dependency) are left out of every later run
  base      every package's unpatched suite, REPEATS times
  mutants   the patch list, generated inside the image
  sentinel  one run per function with its body replaced by a raise
  runs      REPEATS runs of every mutant of a function whose sentinel was caught
"""
import argparse
import concurrent.futures
import json
import os
import subprocess
import sys
import threading

LOCK = threading.Lock()


def docker(image, argv, stdin=None, timeout=900):
    cmd = ["docker", "run", "--rm", "-i", "--network", "none", "--read-only", "--tmpfs", "/tmp:rw,exec,size=768m", "--cpus", "1", "--memory", "2g", "--pids-limit", "256",
           "-e", "PYTHONHASHSEED=0", image, *argv]
    return subprocess.run(cmd, input=stdin, capture_output=True, text=True, timeout=timeout)


def run_suite(image, request):
    """One container, one suite run. Returns the runner's record, or a record of why there is none."""
    try:
        p = docker(image, ["python", "/harness/runner.py"], json.dumps(request), timeout=request["suite_timeout"] + 120)
        line = p.stdout.strip().splitlines()[-1] if p.stdout.strip() else ""
        return json.loads(line) if line.startswith("{") else {"harness_error": (p.stderr or p.stdout)[-400:], "returncode": p.returncode}
    except subprocess.TimeoutExpired:
        return {"harness_error": "container exceeded its wall-clock limit", "returncode": -9}
    except Exception as e:
        return {"harness_error": repr(e), "returncode": -1}


def signature(r):
    """What two runs must agree on to count as the same outcome."""
    if "harness_error" in r:
        return ["HARNESS", r["harness_error"][:80]]
    return [r.get("exit"), bool(r.get("suite_timeout")), sorted([f[0], f[1]] for f in r.get("failures", [])), sorted(c[1] for c in r.get("collect_errors", []))]


def load(path):
    return [json.loads(l) for l in open(path)] if os.path.exists(path) else []


def append(path, rec):
    with LOCK, open(path, "a") as f:
        f.write(json.dumps(rec, sort_keys=True) + "\n")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--image", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--repeats", type=int, default=3)
    ap.add_argument("--workers", type=int, default=20)
    ap.add_argument("--per-function", type=int, default=10)
    ap.add_argument("--max-functions", type=int, default=140)
    ap.add_argument("--min-tests", type=int, default=20)
    ap.add_argument("--max-base-seconds", type=float, default=40.0)
    ap.add_argument("--only", nargs="*", help="restrict to these packages (for a dry run)")
    ap.add_argument("--limit-groups", type=int, default=0)
    ap.add_argument("--through", choices=["base", "runs"], default="runs", help="stop after this stage (base: probe and base only)")
    ap.add_argument("--exclude-groups-from", help="a mutants.jsonl whose functions another run already covers; they are dropped here")
    args = ap.parse_args()
    os.makedirs(args.out, exist_ok=True)
    digest = subprocess.check_output(["docker", "image", "inspect", args.image, "--format", "{{.Id}}"], text=True).strip()
    sources = json.loads(docker(args.image, ["cat", "/corpus/SOURCES.json"]).stdout)
    freeze = docker(args.image, ["cat", "/corpus/pip_freeze.txt"]).stdout
    json.dump({"image": args.image, "image_id": digest, "repeats": args.repeats, "sources": sources, "pip_freeze": freeze.split()}, open(os.path.join(args.out, "image.json"), "w"), indent=1, sort_keys=True)
    packages = [p for p, s in sorted(sources.items()) if "error" not in s and s.get("tests") and (not args.only or p in args.only)]
    pool = concurrent.futures.ThreadPoolExecutor(args.workers)

    # Stage: probe. Collection errors on the untouched code name the test files to leave out.
    probe_path = os.path.join(args.out, "collect_probe.jsonl")
    probed = {r["package"] for r in load(probe_path)}
    def probe(pkg):
        r = run_suite(args.image, {"package": pkg, "patch": None, "deselect": [], "suite_timeout": 300, "test_timeout": 30})
        append(probe_path, {"package": pkg, "result": r})
    list(pool.map(probe, [p for p in packages if p not in probed]))
    ignore = {r["package"]: sorted({c[0] for c in r["result"].get("collect_errors", [])}) for r in load(probe_path)}

    # Stage: base.
    base_path = os.path.join(args.out, "base_runs.jsonl")
    done = {(r["package"], r["repeat"]) for r in load(base_path)}
    def base(job):
        pkg, rep = job
        r = run_suite(args.image, {"package": pkg, "patch": None, "deselect": [], "ignore": ignore.get(pkg, []), "suite_timeout": 300, "test_timeout": 30})
        append(base_path, {"package": pkg, "repeat": rep, "ignore": ignore.get(pkg, []), "signature": signature(r), "result": r})
    list(pool.map(base, [(p, k) for p in packages for k in range(args.repeats) if (p, k) not in done]))
    by_pkg = {}
    for r in load(base_path):
        by_pkg.setdefault(r["package"], []).append(r)
    usable, deselect, budget = [], {}, {}
    for pkg in packages:
        runs = by_pkg.get(pkg, [])
        sigs = {json.dumps(r["signature"]) for r in runs}
        res = runs[0]["result"] if runs else {}
        ok = len(runs) >= args.repeats and len(sigs) == 1 and "harness_error" not in res and not res.get("suite_timeout") and not res.get("collect_errors") \
            and res.get("counts", {}).get("passed", 0) >= args.min_tests and max(r["result"].get("seconds", 1e9) for r in runs) <= args.max_base_seconds \
            and len(res.get("failures", [])) <= 0.05 * max(1, res["counts"]["passed"])
        if ok and not sources[pkg].get("fixture"):
            usable.append(pkg)
            # Tests that fail on the untouched code, the same way every time, are left out of every later run.
            deselect[pkg] = sorted({f[0] for f in res["failures"]})
            budget[pkg] = int(max(30, 8 * max(r["result"]["seconds"] for r in runs)))
    fixtures = [p for p in packages if sources[p].get("fixture")]
    for p in fixtures:
        deselect[p], budget[p] = [], 60
    print(json.dumps({"stage": "base", "candidates": len(packages), "usable": usable, "fixtures": fixtures, "ignored_files": {p: ignore[p] for p in usable if ignore.get(p)}}), flush=True)
    if args.through == "base":
        return

    # Stage: mutants (generated inside the image).
    mut_path = os.path.join(args.out, "mutants.jsonl")
    if not os.path.exists(mut_path):
        p = docker(args.image, ["python", "/harness/mutate.py", "--packages", *usable, *fixtures, "--per-function", str(args.per_function), "--max-functions", str(args.max_functions)], timeout=3600)
        if p.returncode != 0:
            sys.exit("mutate failed: " + p.stderr[-800:])
        open(mut_path + ".tmp", "w").write(p.stdout)
        os.replace(mut_path + ".tmp", mut_path)
    mutants = load(mut_path)
    if args.exclude_groups_from:
        covered = {m["group"] for m in load(args.exclude_groups_from)}
        mutants = [m for m in mutants if m["group"] not in covered]
    if args.limit_groups:
        keep = set(sorted({m["group"] for m in mutants})[:: max(1, len({m["group"] for m in mutants}) // args.limit_groups)][:args.limit_groups])
        keep |= {m["group"] for m in mutants if m["package"] in fixtures}
        mutants = [m for m in mutants if m["group"] in keep]

    # Stages: sentinel, then runs.
    run_path = os.path.join(args.out, "oracle_runs.jsonl")
    done = {(r["id"], r["repeat"]) for r in load(run_path)}
    def one(job):
        m, rep = job
        r = run_suite(args.image, {"package": m["package"], "patch": m["patch"], "deselect": deselect[m["package"]], "ignore": ignore.get(m["package"], []), "suite_timeout": budget[m["package"]], "test_timeout": 10})
        append(run_path, {"id": m["id"], "group": m["group"], "kind": m["kind"], "repeat": rep, "signature": signature(r), "returncode": r.get("returncode"), "exit": r.get("exit"),
                          "seconds": r.get("seconds"), "suite_timeout": bool(r.get("suite_timeout")), "failures": r.get("failures", []), "collect_errors": r.get("collect_errors", []),
                          "harness_error": r.get("harness_error"), "passed": r.get("counts", {}).get("passed")})
    list(pool.map(one, [(m, 0) for m in mutants if m["kind"] == "sentinel" and (m["id"], 0) not in done]))
    caught = {r["group"] for r in load(run_path) if r["kind"] == "sentinel" and r["harness_error"] is None and (r["exit"] not in (0, 5) or r["suite_timeout"])}
    is_fixture = lambda m: m["package"] in fixtures
    jobs = [(m, k) for m in mutants if m["kind"] == "mutant" and (m["group"] in caught or is_fixture(m)) for k in range(args.repeats) if (m["id"], k) not in done]
    print(json.dumps({"stage": "sentinel", "groups": len({m["group"] for m in mutants}), "caught": len(caught), "mutant_runs_to_do": len(jobs)}), flush=True)
    n = 0
    for _ in pool.map(one, jobs):
        n += 1
        if n % 2000 == 0:
            print(json.dumps({"stage": "runs", "done": n, "of": len(jobs)}), flush=True)
    print(json.dumps({"stage": "done", "runs": len(load(run_path))}), flush=True)


if __name__ == "__main__":
    main()
