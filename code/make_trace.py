"""Host wrapper for the pre-patch trace and the differential replay.

  --stage trace    one container per package: the UNPATCHED suite under
                   trace_plugin. Writes <out>/<package>.summary.json and
                   <out>/<package>.captures.json. Refuses a package whose
                   traced run does not pass the same tests as its base runs.
  --stage replay   one container per function: captured argument sets through
                   the untouched and each patched function. Appends raw codes
                   to <out>/replay.jsonl (resumable).
  --stage entry    one container per function: for tests that execute a patch's
                   statement, the calls those tests made into the package,
                   replayed on the untouched and the patched tree. Appends raw
                   codes to <out>/entry_replay.jsonl (resumable).

What this may see (ruling D19): the unpatched codebase, the unpatched suite's
execution (which tests run which lines, argument values at function entry),
and the candidate patch. It never parses a test file, never evaluates an
assertion, and never runs a test on patched code.
"""
import argparse
import collections
import concurrent.futures
import hashlib
import json
import os
import subprocess
import sys
import threading

HERE = os.path.dirname(os.path.abspath(__file__))
LOCK = threading.Lock()
UNTRACED_MAX = 0.01


# The replays run with address randomization off, so memory addresses repeat from run to run. Some functions return in
# address order (v4: semantic-version's LegacySpec.__iter__ yields a set of objects hashed by id), and with randomization
# on, that order changed between runs and so did their reading (2026-12-12, D25 on #3). Docker's default seccomp profile
# refuses personality(ADDR_NO_RANDOMIZE). seccomp_replay.json is that default profile (moby/profiles main,
# seccomp/default.json, sha256 3320527d4568265ac97a077609b1bfd4cfd0d789eeb9239b7e094b1526675406) with one rule added:
# personality with argument 0x40000 (ADDR_NO_RANDOMIZE). Nothing else is opened; the network stays off.
SECCOMP_REPLAY = os.path.join(HERE, "seccomp_replay.json")


def sandbox(image, argv, stdin, timeout, fixed_addresses=False):
    opt = ["--security-opt", "seccomp=" + SECCOMP_REPLAY] if fixed_addresses else []
    run = ["setarch", "x86_64", "-R", *argv] if fixed_addresses else list(argv)
    cmd = ["docker", "run", "--rm", "-i", "--network", "none", "--read-only", "--tmpfs", "/tmp:rw,exec,size=1536m", "--cpus", "1", "--memory", "3g", "--pids-limit", "256",
           "-e", "PYTHONHASHSEED=0", *opt, "-v", f"{HERE}:/tools:ro", image, *run]
    return subprocess.run(cmd, input=stdin, capture_output=True, text=True, timeout=timeout)


def addresses_repeat(image):
    """Stop unless two sandboxes with fixed addresses run and put the same object at the same address."""
    got = [sandbox(image, ["python", "-c", "print(id(object()))"], "", 120, fixed_addresses=True) for _ in range(2)]
    if any(p.returncode != 0 for p in got) or got[0].stdout != got[1].stdout or not got[0].stdout.strip():
        sys.exit("replay sandbox: addresses do not repeat with randomization off: " + " | ".join((p.stdout + p.stderr)[-200:] for p in got))


def last_json(text):
    lines = [l for l in text.strip().splitlines() if l.startswith("{")]
    return json.loads(lines[-1]) if lines else None


def load_cohort(args):
    atoms = [json.loads(l) for l in open(os.path.join(args.data, "code_atoms.jsonl"))]
    keep = {a["id"] for a in atoms}
    mutants = {}
    for l in open(os.path.join(args.raw, "mutants.jsonl")):
        m = json.loads(l)
        if m["id"] in keep:
            mutants[m["id"]] = m
    missing = keep - set(mutants)
    if missing:
        sys.exit(f"{len(missing)} cohort atoms have no record in the raw mutant list")
    return atoms, mutants


def base_facts(raw):
    by = collections.defaultdict(list)
    for l in open(os.path.join(raw, "base_runs.jsonl")):
        r = json.loads(l)
        by[r["package"]].append(dict(r["result"], ignore=r.get("ignore", [])))
    return {p: {"deselect": sorted({f[0] for f in rs[0].get("failures", [])}), "ignore": rs[0]["ignore"], "passed": rs[0].get("counts", {}).get("passed")} for p, rs in by.items()}


def stage_trace(args):
    atoms, mutants = load_cohort(args)
    if args.trace_cohort:
        # The determinism probe re-traces the suite exactly as the full run did: every function of each package the
        # probe touches is traced, not only the probe's own. What the tracer records can change what a test observes
        # (tracemalloc peaks, reference counts), so a smaller traced set would be a different run, not the same one again.
        pkgs = {m["package"] for m in mutants.values()}
        _, every = load_cohort(argparse.Namespace(data=args.trace_cohort, raw=args.raw))
        mutants = {k: m for k, m in every.items() if m["package"] in pkgs}
    base = base_facts(args.raw)
    per_pkg = collections.defaultdict(dict)
    for m in mutants.values():
        f = per_pkg[m["package"]].setdefault(m["group"], {"group": m["group"], "module": m["module"], "qualname": m["qualname"], "start": m["patch"]["start"], "end": m["patch"]["end"], "sites": [], "patches": []})
        f["sites"].append({"id": m["id"], "site": m["site"]})
        if args.fork_replay:
            f["patches"].append({"id": m["id"], "replacement": m["patch"]["replacement"]})
    os.makedirs(args.out, exist_ok=True)
    def run(pkg, fork):
        """One package's suite under the tracer, with or without fork replay: (None, record, untraced list, tests left out), or (why not, ...)."""
        # Tests that pass untraced but fail under the tracer (too slow, or they watch reference counts) are left
        # untraced: at most UNTRACED_MAX of the suite, decided from the unpatched suite alone. The list is written
        # once and reused, so a second run of this stage traces exactly the same tests. A test that times out under the
        # tracer leaves with its whole parametrized family (the node id up to "[", which pytest's --deselect matches as a
        # prefix): its siblings are the same code on other parameters and as slow. The list may grow over up to three
        # runs. A run is accepted only if every test it selected passed and the tests it left out number at most the cap.
        # (Tests can be left out with an empty list: --deselect matches by prefix, so deselecting a test that fails on
        # the untouched code also removes any passing test whose id begins with its id. They count toward the same cap.)
        known = os.path.join(args.untraced_from or args.out, f"{pkg}.untraced.json")
        untraced = json.load(open(known)) if os.path.exists(known) else None
        given = untraced is not None
        allowed = max(1, int(UNTRACED_MAX * base[pkg]["passed"]))
        functions = [f if fork else dict(f, patches=[]) for f in sorted(per_pkg[pkg].values(), key=lambda f: f["group"])]
        for attempt in (0, 1, 2):
            req = {"package": pkg, "deselect": base[pkg]["deselect"] + (untraced or []), "ignore": base[pkg]["ignore"], "functions": functions}
            try:
                p = sandbox(args.image, ["python", "/tools/trace_runner.py"], json.dumps(req), timeout=7200)
            except subprocess.TimeoutExpired:
                return "container timeout", None, None, None
            r = last_json(p.stdout)
            if r is None or "functions" not in r:
                return "no record: " + ((r or {}).get("error", "") + " " + (r or {}).get("tail", "") + p.stderr[-300:])[:600], None, None, None
            left_out = base[pkg]["passed"] - r["counts"]["passed"]
            clean = r["exit"] == 0 and not r["failures"] and not r["collect_errors"]
            if clean and 0 <= left_out <= allowed:
                return None, r, untraced or [], left_out
            failing = sorted(f[0].split("[")[0] + "[" if f[1] == "Timeout" and "[" in f[0] else f[0] for f in r["failures"])
            grown = sorted(set(untraced or []) | set(failing))
            if attempt < 2 and not given and not r["collect_errors"] and failing and left_out - len(r["failures"]) <= allowed:
                untraced = grown
                continue
            # The traced suite must otherwise be the suite the oracle ran: same tests passing, none newly failing.
            return (f"REFUSED: traced run exit {r['exit']} passed {r['counts']['passed']} of {base[pkg]['passed']}; left out {left_out} (cap {allowed}); failures {r['failures'][:3]}; "
                    f"collect errors {r['collect_errors'][:3]}; attempt {attempt}; untraced entries so far {len(untraced or [])}; list {'given' if given else 'built here'}"), None, None, None

    def one(pkg):
        dest = os.path.join(args.out, f"{pkg}.summary.json")
        if os.path.exists(dest):
            return pkg, "kept"
        # Fork replay re-runs a function in forked children, and what those children do to files on disk is real: a
        # suite that writes files can fail under it. Such a package is traced without fork replay (its fork block
        # then reads empty, as it does for any function whose arguments pickle). The rule is decided by the untouched
        # suite alone. The determinism probe follows whatever the full run settled on for the package.
        prior = os.path.join(args.untraced_from, f"{pkg}.summary.json") if args.untraced_from else None
        prior = json.load(open(prior)) if prior and os.path.exists(prior) else None
        if prior is not None:
            modes = [] if prior.get("trace_refused") else [bool(prior.get("fork_replay"))]
        else:
            modes = [True, False] if args.fork_replay and pkg not in args.no_fork else [False]
        refused = [prior["trace_refused"]] if prior is not None and prior.get("trace_refused") else []
        why = refused[0] if refused else None
        for fork in modes:
            why, r, untraced, left_out = run(pkg, fork)
            if why is None:
                break
            refused.append(("with" if fork else "without") + " fork replay: " + why)
        if why is not None and (pkg in args.no_trace_ok or (prior is not None and prior.get("trace_refused"))):
            # No accepted trace, and the package was named beforehand as one that may go without: the record says so, and
            # every function reads as one the tracer did not find. Nothing from the refused runs is kept.
            fork, untraced, left_out = False, [], 0
            r = {"package": pkg, "trace_refused": " | ".join(refused) if prior is None else prior["trace_refused"], "seconds": 0.0, "tests": [], "tests_traced": 0, "found": 0, "with_captures": 0,
                 "tests_with_entries": 0, "entry_failures": 0, "captures": {}, "entries": {},
                 "functions": [{"group": f["group"], "found": False, "sites": {x["id"]: {"found": False} for x in f["sites"]}} for f in sorted(per_pkg[pkg].values(), key=lambda f: f["group"])]}
        elif why is not None:
            return pkg, " | ".join(refused)
        r["fork_replay"] = fork
        r["fork_replay_refusal"] = refused[0] if refused else None
        json.dump(untraced, open(os.path.join(args.out, f"{pkg}.untraced.json"), "w"))
        r["untraced_tests"] = untraced
        r["untraced_test_count"] = left_out
        json.dump(r.pop("captures"), open(os.path.join(args.out, f"{pkg}.captures.json"), "w"))
        json.dump(r.pop("entries"), open(os.path.join(args.out, f"{pkg}.entries.json"), "w"))
        json.dump({"entry_use": r.pop("entry_use", {}), "checks": r.pop("checks", {}), "forks": r.pop("forks", {})}, open(os.path.join(args.out, f"{pkg}.reveal.json"), "w"))
        json.dump(r, open(dest + ".tmp", "w"))
        os.replace(dest + ".tmp", dest)
        return pkg, {"seconds": r["seconds"], "tests": r["tests_traced"], "functions": len(r["functions"]), "found": r["found"], "with_captures": r["with_captures"],
                     "tests_with_entries": r["tests_with_entries"], "entry_failures": r["entry_failures"], "untraced_tests": r["untraced_test_count"], "fork_replay": fork, **({"trace_refused": r["trace_refused"][:300]} if r.get("trace_refused") else {})}
    bad = []
    with concurrent.futures.ThreadPoolExecutor(args.workers) as pool:
        for pkg, status in pool.map(one, sorted(per_pkg)):
            print(json.dumps({"package": pkg, "trace": status}), flush=True)
            if isinstance(status, str) and status != "kept":
                bad.append(pkg)
    if bad:
        sys.exit(f"trace refused or failed for {len(bad)} package(s): {', '.join(bad)}")


def stage_replay(args):
    addresses_repeat(args.image)
    atoms, mutants = load_cohort(args)
    path = os.path.join(args.out, "replay.jsonl")
    done = {json.loads(l)["id"] for l in open(path)} if os.path.exists(path) else set()
    groups = collections.OrderedDict()
    for a in atoms:
        m = mutants[a["id"]]
        groups.setdefault(m["group"], []).append(m)
    caps = {}
    for pkg in sorted({m["package"] for m in mutants.values()}):
        f = os.path.join(args.out, f"{pkg}.captures.json")
        if not os.path.exists(f):
            sys.exit(f"no trace for package {pkg}; run --stage trace first")
        caps.update(json.load(open(f)))
    def one(item):
        group, ms = item
        todo = [m for m in ms if m["id"] not in done]
        if not todo:
            return 0
        got_caps = caps.get(group, [])
        rows = {}
        base = None
        if got_caps:
            req = {"package": ms[0]["package"], "captures": [[ms[0]["module"], ms[0]["qualname"], b] for _, b in got_caps], "patches": [{"id": m["id"], "patch": m["patch"]} for m in todo]}
            try:
                p = sandbox(args.image, ["python", "/tools/senses_replay.py"], json.dumps(req), timeout=1800, fixed_addresses=True)
                for l in p.stdout.splitlines():
                    if l.startswith("{"):
                        r = json.loads(l)
                        if r.get("base"):
                            base = r
                        else:
                            rows[r["id"]] = r
            except subprocess.TimeoutExpired:
                pass
        with LOCK, open(path, "a") as f:
            for m in todo:
                r = rows.get(m["id"])
                f.write(json.dumps({"id": m["id"], "group": group, "captures": len(got_caps), "tests": [t for t, _ in got_caps], "base": (base or {}).get("calls"),
                                    "codes": r["codes"] if r else None, "crash": r["crash"] if r else None, "no_record": r is None and bool(got_caps)}, sort_keys=True) + "\n")
        return len(todo)
    n = 0
    with concurrent.futures.ThreadPoolExecutor(args.workers) as pool:
        for k in pool.map(one, groups.items()):
            n += k
    print(json.dumps({"replay_rows_written": n, "already_present": len(done)}), flush=True)


ENTRY_TESTS_PER_SITE = 6
ENTRY_TESTS_PER_FUNCTION = 40


def stage_entry(args):
    """For each patch: replay what tests that reach its statement handed the package, on the untouched and the patched tree."""
    addresses_repeat(args.image)
    atoms, mutants = load_cohort(args)
    path = os.path.join(args.out, "entry_replay.jsonl")
    done = {json.loads(l)["id"] for l in open(path)} if os.path.exists(path) else set()
    groups = collections.OrderedDict()
    for a in atoms:
        m = mutants[a["id"]]
        groups.setdefault(m["group"], []).append(m)
    site_tests, entries, names = {}, {}, {}
    for pkg in sorted({m["package"] for m in mutants.values()}):
        s = json.load(open(os.path.join(args.out, f"{pkg}.summary.json")))
        names[pkg] = s["tests"]
        entries[pkg] = json.load(open(os.path.join(args.out, f"{pkg}.entries.json")))
        for fn in s["functions"]:
            for i, site in fn["sites"].items():
                site_tests[i] = site.get("tests", []) if fn["found"] and site.get("found") else []
    order = lambda group, pkg, t: hashlib.sha256((group + "|" + names[pkg][t]).encode()).hexdigest()
    def one(item):
        group, ms = item
        todo = [m for m in ms if m["id"] not in done]
        if not todo:
            return 0
        pkg = ms[0]["package"]
        chosen = []
        # Every patch of the function, not only those still to do, so a resumed run picks the same tests.
        for m in ms:
            with_entries = [t for t in site_tests.get(m["id"], []) if entries[pkg].get(str(t))]
            for t in sorted(with_entries, key=lambda t: order(group, pkg, t))[:ENTRY_TESTS_PER_SITE]:
                if t not in chosen and len(chosen) < ENTRY_TESTS_PER_FUNCTION:
                    chosen.append(t)
        caps, cap_test = [], []
        for t in chosen:
            for c in entries[pkg][str(t)]:
                caps.append(c)
                cap_test.append(t)
        rows, base = {}, None
        if caps:
            try:
                p = sandbox(args.image, ["python", "/tools/senses_replay.py"], json.dumps({"package": pkg, "captures": caps, "patches": [{"id": m["id"], "patch": m["patch"]} for m in todo]}), timeout=3000, fixed_addresses=True)
                for l in p.stdout.splitlines():
                    if l.startswith("{"):
                        r = json.loads(l)
                        if r.get("base"):
                            base = r
                        else:
                            rows[r["id"]] = r
            except subprocess.TimeoutExpired:
                pass
        with LOCK, open(path, "a") as f:
            for m in todo:
                r = rows.get(m["id"])
                f.write(json.dumps({"id": m["id"], "group": group, "cap_test": cap_test, "base": (base or {}).get("calls"), "codes": r["codes"] if r else None, "crash": r["crash"] if r else None,
                                    "no_record": r is None and bool(caps)}, sort_keys=True) + "\n")
        return len(todo)
    n = 0
    with concurrent.futures.ThreadPoolExecutor(args.workers) as pool:
        for k in pool.map(one, groups.items()):
            n += k
    print(json.dumps({"entry_rows_written": n, "already_present": len(done)}), flush=True)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--data", required=True)
    ap.add_argument("--raw", required=True)
    ap.add_argument("--image", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--stage", required=True, choices=["trace", "replay", "entry"])
    ap.add_argument("--workers", type=int, default=8)
    ap.add_argument("--untraced-from", help="a trace directory whose lists of untraced tests are to be reused (the determinism probe)")
    ap.add_argument("--fork-replay", action="store_true", help="give the tracer each function's patches, for fork-at-entry replay where arguments cannot be pickled")
    ap.add_argument("--no-fork", nargs="*", default=[], help="packages traced without fork replay from the start (a suite seen to fail under it on a repeat run)")
    ap.add_argument("--no-trace-ok", nargs="*", default=[], help="packages that may be recorded as having no accepted trace (their functions read as not found) instead of stopping the stage")
    ap.add_argument("--trace-cohort", help="a cohort directory: --stage trace traces every function it holds for the packages in --data (the determinism probe)")
    args = ap.parse_args()
    {"trace": stage_trace, "replay": stage_replay, "entry": stage_entry}[args.stage](args)


if __name__ == "__main__":
    main()
