"""Readings computed from the pre-patch trace and the differential replay.

Pure functions of the files make_trace.py wrote: no container, no anchor, no
test source. Each block is aimed at one factor of the label:

  fn_reach       how many tests execute the function            -> failing-test count
  site_reach     how many tests execute the patched statement   -> pass/fail, count
  call_profile   how the suite uses the function (calls, exceptions passing through)
  replay_kind    what changed when the patched function was called on captured arguments
  replay_breadth on how many of the capturing tests it changed, scaled to the site's reach
  entry_kind     what changed when the calls that reaching tests made into the package were replayed on the patched tree
  entry_breadth  on what share of those tests something changed, scaled to the site's reach
  test_set       which tests execute the patched statement (hashed bag)  -> identity
  reveal         what the tests reaching the patched statement do with the values package code
                 hands back to them in the UNPATCHED run (ruling D23): discarded, compared, checked
                 later, stored, raised; and how many checks they run       -> pass/fail (RIPR "reveal")
  reveal_x_entry the same, joined call by call with the entry replay: of the reaching tests whose entry
                 call changed under the patch, how many checked that very value -> pass/fail, count
  fork_replay    the fork-at-entry replay (Route 3): what changed when the patched function ran on the live
                 arguments of calls whose arguments could not be pickled, and on how many tests
"""
import hashlib
import json
import math
import os

L = lambda n, s=7.0: math.log1p(max(0.0, n)) / s
BUCKETS = lambda n: [float(n == 1), float(2 <= n <= 5), float(6 <= n <= 20), float(n >= 21)]
KINDS = ["same", "diff", "assert", "type", "key", "other", "timeout", "newly_ok"]
HASH_DIM = 32
USES = ["discarded", "compared", "checked_later", "stored_used", "stored_unused", "raised", "other", "unwatched"]
CHECKING = {"compared", "checked_later", "raised"}
NAMES = ["fn_reach", "site_reach", "call_profile", "replay_kind", "replay_breadth", "entry_kind", "entry_breadth", "test_set", "reveal", "reveal_x_entry", "fork_replay"]
REPLAY = {"replay_kind", "replay_breadth", "entry_kind", "entry_breadth", "reveal_x_entry", "fork_replay"}   # the blocks that run patched code (ruling D19, item 3)


def load(trace_dir):
    """id -> (function row, site row, suite tests list, package), id -> replay row, id -> entry-replay row."""
    atoms, replay, entry = {}, {}, {}
    for f in sorted(os.listdir(trace_dir)):
        if f.endswith(".summary.json"):  # (the .untraced.json lists beside them are read by make_trace only)
            s = json.load(open(os.path.join(trace_dir, f)))
            rp = os.path.join(trace_dir, f[:-len(".summary.json")] + ".reveal.json")
            rv = json.load(open(rp)) if os.path.exists(rp) else None
            for fn in s["functions"]:
                for i, site in fn["sites"].items():
                    atoms[i] = (fn, site, s["tests"], s["package"], rv, i)
    path = os.path.join(trace_dir, "replay.jsonl")
    if os.path.exists(path):
        for l in open(path):
            r = json.loads(l)
            replay[r["id"]] = r
    path = os.path.join(trace_dir, "entry_replay.jsonl")
    if os.path.exists(path):
        for l in open(path):
            r = json.loads(l)
            entry[r["id"]] = r
    return atoms, replay, entry


def blocks(entry, rep, ent=None):
    fn, site, tests, pkg, *more = entry
    rv = more[0] if more else None
    mid = more[1] if len(more) > 1 else None
    out = {}
    n_suite = len(tests)
    n_f = len(fn.get("tests", [])) if fn["found"] else 0
    out["fn_reach"] = [L(n_f), *BUCKETS(n_f), n_f / max(1, n_suite), L(fn.get("test_files", 0), 3.0), L(n_suite, 8.0)]
    ok = fn["found"] and site.get("found", False)
    n_s = len(site["tests"]) if ok else 0
    out["site_reach"] = [float(n_s > 0), L(n_s), *BUCKETS(n_s), n_s / max(1, n_f), L(site.get("hits", 0), 12.0), L(site.get("test_files", 0), 3.0),
                         float(site.get("is_last_statement", False)), (fn.get("statements_run", 0) / max(1, fn.get("statements", 0))) if fn["found"] else 0.0]
    calls, tc = fn.get("calls", 0), fn.get("tests_calling", 0)
    ex = fn.get("exception_tests", {})
    out["call_profile"] = [L(calls, 12.0), L(calls / max(1, tc), 8.0), fn.get("direct_calls", 0) / max(1, calls), fn.get("exception_tests_any", 0) / max(1, n_f),
                           *[ex.get(a, 0) / max(1, n_f) for a in ("assert", "type", "key", "stop", "other")], L(fn.get("statements", 0), 5.0),
                           fn.get("captures", 0) / max(1, fn.get("captures", 0) + fn.get("capture_failures", 0))]
    codes = (rep or {}).get("codes") or []
    cap_tests = (rep or {}).get("tests") or []
    use = [(c, t) for c, t in zip(codes, cap_tests) if c != "unusable"]
    n = len(use)
    share = lambda k: sum(1 for c, _ in use if c == k) / n if n else 0.0
    base = (rep or {}).get("base") or []
    changed = [c != "same" for c, _ in use]
    out["replay_kind"] = [float(n > 0), L(n, 4.0), *[share(k) for k in KINDS], float(any(changed)), float(n > 0 and all(changed)), float(bool((rep or {}).get("crash"))),
                          (sum(1 for b in base if b == "ok") / len(base)) if base else 0.0]
    t_all = {t for _, t in use}
    t_changed = {t for c, t in use if c != "same"}
    frac = len(t_changed) / len(t_all) if t_all else 0.0
    est = frac * n_s
    out["replay_breadth"] = [float(len(t_all) > 0), L(len(t_all), 4.0), frac, L(est), float(0 < est < 1.5), float(1.5 <= est < 5.5), float(5.5 <= est < 20.5), float(est >= 20.5),
                             float(len(t_all) > 0 and not t_changed)]
    # Entry replay: one verdict per test that reaches this statement.
    reach = set(site["tests"]) if ok else set()
    per_test = {}
    for c, t in zip((ent or {}).get("codes") or [], (ent or {}).get("cap_test") or []):
        if t in reach and c != "unusable":
            per_test[t] = c if per_test.get(t, "same") == "same" else per_test[t]
    m = len(per_test)
    tshare = lambda k: sum(1 for c in per_test.values() if c == k) / m if m else 0.0
    moved = [c != "same" for c in per_test.values()]
    out["entry_kind"] = [float(m > 0), L(m, 3.0), *[tshare(k) for k in KINDS], float(any(moved)), float(m > 0 and all(moved)), float(bool((ent or {}).get("crash")))]
    efrac = sum(moved) / m if m else 0.0
    eest = efrac * n_s
    out["entry_breadth"] = [float(m > 0), efrac, L(eest), float(0 < eest < 1.5), float(1.5 <= eest < 5.5), float(5.5 <= eest < 20.5), float(eest >= 20.5), float(m > 0 and not any(moved))]
    v = [0.0] * HASH_DIM
    if ok:
        for t in site["tests"]:
            h = int(hashlib.sha256((pkg + "|" + tests[t]).encode()).hexdigest()[:8], 16)
            v[h % HASH_DIM] += 1.0 if (h >> 16) & 1 else -1.0
    norm = math.sqrt(sum(x * x for x in v))
    out["test_set"] = [x / norm if norm else 0.0 for x in v] + [float(norm == 0)]
    out["reveal"], out["reveal_x_entry"] = reveal_blocks(rv, reach, n_s, ent)
    out["fork_replay"] = fork_block(rv, fn.get("group"), mid, n_s)
    return out


def fork_block(rv, group, mid, n_s):
    """Codes of this patch over the forked calls of its function (Route 3)."""
    calls = ((rv or {}).get("forks") or {}).get(group) or []
    use = [(t, c[mid]) for t, c in calls if mid in c and c[mid] != "unusable"]
    n = len(use)
    share = lambda k: sum(1 for _, c in use if c == k) / n if n else 0.0
    tests = {t for t, _ in use}
    moved = {t for t, c in use if c != "same"}
    frac = len(moved) / len(tests) if tests else 0.0
    est = frac * n_s
    return [float(n > 0), L(n, 3.0), *[share(k) for k in KINDS], float(bool(moved)), float(n > 0 and len(moved) == len(tests)), frac, L(est),
            float(0 < est < 1.5), float(1.5 <= est < 5.5), float(5.5 <= est < 20.5), float(est >= 20.5)]


def reveal_blocks(rv, reach, n_s, ent):
    """D23 readings. `rv` is the package's {"entry_use": {test: [code]}, "checks": {test: n}} from the unpatched trace."""
    use = (rv or {}).get("entry_use", {})
    checks = (rv or {}).get("checks", {})
    per = {t: use.get(str(t), []) for t in reach}
    with_use = [t for t in reach if per[t]]
    calls = [c for t in with_use for c in per[t]]
    share = lambda k: sum(1 for c in calls if c == k) / len(calls) if calls else 0.0
    checking = [t for t in with_use if any(c in CHECKING for c in per[t])]
    cshare = len(checking) / len(with_use) if with_use else 0.0
    est = cshare * n_s
    mean_checks = sum(checks.get(str(t), 0) for t in reach) / len(reach) if reach else 0.0
    a = [float(rv is not None), float(bool(with_use)), len(with_use) / max(1, len(reach)), *[share(k) for k in USES], cshare, L(mean_checks, 4.0), L(est),
         float(0 < est < 1.5), float(1.5 <= est < 5.5), float(5.5 <= est < 20.5), float(est >= 20.5)]
    # Joined with the entry replay, call by call: a test's k-th capture is its k-th entry-use code.
    seen, moved_checked, moved_unchecked, moved_raised_base, moved = {}, set(), set(), set(), set()
    for c, t in zip((ent or {}).get("codes") or [], (ent or {}).get("cap_test") or []):
        k = seen.get(t, 0)
        seen[t] = k + 1
        if t not in reach or c in ("same", "unusable"):
            continue
        u = (use.get(str(t)) or [])
        code = u[k] if k < len(u) else "unwatched"
        moved.add(t)
        if code in ("compared", "checked_later"):
            moved_checked.add(t)
        elif code == "raised":
            moved_raised_base.add(t)
        else:
            moved_unchecked.add(t)
    m = len({t for t in seen if t in reach})
    f = lambda s: len(s) / m if m else 0.0
    est2 = f(moved_checked | moved_raised_base) * n_s
    b = [float(m > 0), f(moved), f(moved_checked), f(moved_raised_base), f(moved_unchecked - moved_checked - moved_raised_base), float(bool(moved) and not (moved_checked or moved_raised_base)),
         L(est2), float(0 < est2 < 1.5), float(1.5 <= est2 < 5.5), float(5.5 <= est2 < 20.5), float(est2 >= 20.5)]
    return a, b


def facts(entry, rep, ent=None):
    """The same measurements as plain named numbers: what a model-written feature function receives as `trace`."""
    fn, site, tests, pkg, *_ = entry
    ok = fn["found"] and site.get("found", False)
    reach = set(site["tests"]) if ok else set()
    codes = [c for c in ((rep or {}).get("codes") or []) if c != "unusable"]
    per_test = {}
    for c, t in zip((ent or {}).get("codes") or [], (ent or {}).get("cap_test") or []):
        if t in reach and c != "unusable":
            per_test[t] = c if per_test.get(t, "same") == "same" else per_test[t]
    count = lambda xs: {k: sum(1 for c in xs if c == k) for k in KINDS}
    return {
        "tests_in_suite": len(tests),
        "tests_reaching_function": len(fn.get("tests", [])) if fn["found"] else 0,
        "tests_reaching_patched_statement": len(reach),
        "test_files_reaching_patched_statement": site.get("test_files", 0) if ok else 0,
        "patched_statement_executions": site.get("hits", 0) if ok else 0,
        "patched_statement_line": site.get("line", 0) if ok else 0,
        "patched_statement_is_last": bool(site.get("is_last_statement", False)) if ok else False,
        "function_statements": fn.get("statements", 0), "function_statements_run": fn.get("statements_run", 0),
        "function_calls": fn.get("calls", 0), "function_calls_from_outside_package": fn.get("direct_calls", 0),
        "tests_where_exception_passed_through_function": dict(fn.get("exception_tests", {})),
        "replay_calls": len(codes), "replay": count(codes),
        "entry_tests": len(per_test), "entry": count(per_test.values()),
    }


if __name__ == "__main__":
    import sys
    atoms, replay, entry = load(sys.argv[1])
    for i, e in atoms.items():
        print(json.dumps({"id": i, "blocks": blocks(e, replay.get(i), entry.get(i))}))
