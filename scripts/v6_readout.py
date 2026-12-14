#!/usr/bin/env python3
"""ME-JEPA-Code.v6: the predeclared readout over the opened sealed rows.

Reads the tier's sealed row file (id, function, P(pass), Y_bin), the threshold in the
sealed verdict, which task wrote each patch, and the held-out package list. Computes
the four tests of docs/predeclare_v6.md section 5 and says for each: met, not met, or
not enough rows. It fits nothing and chooses nothing.

Bounds: a cluster bootstrap over functions and another over packages (20,000 resamples
each, seeded, the 99.9th percentile as the one-sided upper bound), and beside them an
exact Clopper-Pearson bound on one seeded row per function.
"""
import argparse
import collections
import hashlib
import json
import math
import os
import random

ALPHA, N_BOOT, RISK, COVERAGE = 0.001, 20000, 0.05, 0.40
MIN_PACKAGES = 10  # a package-resampled bound over fewer packages is not accepted as a bound


def jsonl(path):
    return [json.loads(l) for l in open(path, encoding="utf-8") if l.strip()]


def binom_cdf(k, n, p):
    return sum(math.comb(n, i) * p ** i * (1 - p) ** (n - i) for i in range(k + 1))


def cp_upper(k, n, alpha=ALPHA):
    """Largest p with P(X <= k | n, p) >= alpha, by bisection."""
    if n == 0:
        return 1.0
    lo, hi = k / n, 1.0
    for _ in range(60):
        mid = (lo + hi) / 2
        lo, hi = (mid, hi) if binom_cdf(k, n, mid) >= alpha else (lo, mid)
    return hi


def ratio(rows, num, den, name):
    """Share of `den` rows that are `num`, with both bounds. Rows are (function, row) pairs."""
    def boot(key, tag):
        by = collections.defaultdict(lambda: [0, 0])
        for r in rows:
            if den(r):
                by[key(r)][1] += 1
                by[key(r)][0] += int(num(r))
        # Clusters with no row in the denominator still take a place in the resample: the split drew functions, not rows.
        clusters = [tuple(by[g]) if g in by else (0, 0) for g in sorted({key(r) for r in rows})]
        rng = random.Random(f"v6-readout|{name}|{tag}")
        stats = []
        for _ in range(N_BOOT):
            pick = rng.choices(clusters, k=len(clusters))
            d = sum(c[1] for c in pick)
            if d:
                stats.append(sum(c[0] for c in pick) / d)
        stats.sort()
        return (stats[max(0, math.floor(ALPHA * len(stats)))], stats[min(len(stats) - 1, math.ceil((1 - ALPHA) * len(stats)) - 1)], len(clusters)) if stats else (None, None, len(clusters))
    k, n = sum(int(num(r)) for r in rows if den(r)), sum(1 for r in rows if den(r))
    lower, upper, _ = boot(lambda r: r["group"], "function")
    _, pkg_upper, n_pkg = boot(lambda r: r["group"].split("::")[0], "package")
    # One seeded row per function among the denominator rows.
    one_k = one_n = 0
    groups = collections.defaultdict(list)
    for r in rows:
        if den(r):
            groups[r["group"]].append(r)
    for g in sorted(groups):
        rs = sorted(groups[g], key=lambda r: hashlib.sha256(f"v6-pick|{name}|{r['id']}".encode()).hexdigest())
        one_n += 1
        one_k += int(num(rs[0]))
    return {"count": k, "of": n, "share": k / n if n else None, "functions": len(groups), "bootstrap_lower": lower, "bootstrap_upper": upper, "package_bootstrap_upper": pkg_upper, "packages": n_pkg,
            "one_per_function": {"count": one_k, "of": one_n, "clopper_pearson_upper": cp_upper(one_k, one_n), "p_value_share_at_least_0.05": binom_cdf(one_k, one_n, RISK) if one_n else None}}


def both(v):
    """The function-resampled and the package-resampled upper bounds are both at most the limit."""
    return bool(v["bootstrap_upper"] is not None and v["bootstrap_upper"] <= RISK and v["package_bootstrap_upper"] is not None and v["package_bootstrap_upper"] <= RISK and v["packages"] >= MIN_PACKAGES)


def tier(rows, name):
    served = lambda r: r["served"]
    cov = ratio(rows, served, lambda r: True, name + "|coverage")
    risk = ratio(rows, lambda r: r["said"] != r["y"], served, name + "|risk")
    passes = sum(r["y"] for r in rows)
    sv = [r for r in rows if r["served"]]
    return {"rows": len(rows), "functions": len({r["group"] for r in rows}), "tests_passed_share": passes / len(rows) if rows else None,
            "coverage": cov, "risk_among_served": risk,
            "constant_guess_accuracy_in_served": max(sum(r["y"] for r in sv), len(sv) - sum(r["y"] for r in sv)) / len(sv) if sv else None,
            "model_alone": model_alone(rows)}


def model_alone(rows):
    ans = [r for r in rows if r["l"] is not None]
    right = sum((r["l"] == 0) == (r["y"] == 1) for r in ans)
    return {"answered": len(ans), "of": len(rows), "right": right, "accuracy_of_answered": right / len(ans) if ans else None,
            "said_pass": sum(r["l"] == 0 for r in ans), "said_pass_and_failed": sum(r["l"] == 0 and r["y"] == 0 for r in ans)}


def main():
    ap = argparse.ArgumentParser()
    for a in ("--run", "--raw", "--out"):
        ap.add_argument(a, required=True)
    ap.add_argument("--held-out", required=True, help="comma-separated packages")
    ap.add_argument("--arm", default="arm3a")
    args = ap.parse_args()
    held = set(args.held_out.split(","))
    verdict = json.load(open(os.path.join(args.run, "sealed", "sealed_verdict.json")))
    sel = next(a for a in verdict["arms"] if a["arm"] == args.arm)["selective"]
    th = sel["threshold"]
    task = {r["id"]: r for r in jsonl(os.path.join(args.raw, "patch_tasks.jsonl"))}
    arm1 = {r["id"]: r["label"] for r in jsonl(os.path.join(args.run, "sealed", "arm1_predictions.jsonl"))}
    rows = []
    for r in jsonl(os.path.join(args.run, "sealed", f"selective_{args.arm}_rows.jsonl")):
        t = task[r["id"]]
        rows.append({"id": r["id"], "group": r["group"], "y": r["y_bin"], "p": r["p"], "served": max(r["p"], 1 - r["p"]) >= th, "said": int(r["p"] >= 0.5),
                     "task": t["task"], "author": t["author"], "held": r["group"].split("::")[0] in held, "l": arm1.get(r["id"])})
    if len(rows) != sel["rows"] or sum(r["served"] for r in rows) != sel["served"]:
        raise SystemExit("the row file does not give back the verdict's row and served counts")
    seen = [r for r in rows if not r["held"]]
    like = [r for r in seen if r["task"] != "a_informed"]
    informed = [r for r in rows if r["task"] == "a_informed"]
    held_like = [r for r in rows if r["held"] and r["task"] != "a_informed"]
    said_pass = lambda r: r["served"] and r["said"] == 1
    out = {"dataset": verdict["dataset"], "threshold": th, "rows": len(rows), "held_out": sorted(held), "alpha": ALPHA, "n_boot": N_BOOT}

    t0 = tier(like, "T0")
    one = t0["risk_among_served"]["one_per_function"]
    t0["met"] = bool(t0["coverage"]["share"] >= COVERAGE and both(t0["risk_among_served"])
                     and one["p_value_share_at_least_0.05"] is not None and one["p_value_share_at_least_0.05"] <= ALPHA)
    out["T0_tier_on_unseen_functions"] = t0

    t1 = ratio(like, lambda r: r["y"] == 0, said_pass, "T1")
    t1["recall_of_passing_rows"] = ratio(like, said_pass, lambda r: r["y"] == 1, "T1|recall")
    enough = t1["of"] >= 100 and t1["functions"] >= 50
    t1["met"] = (bool(both(t1) and t1["recall_of_passing_rows"]["share"] >= 0.20) if enough else "not enough rows")
    out["T1_pass_verdicts"] = t1

    out["T2_adversary"] = {}
    for name, sub in (("informed_sealed_only", informed), ("a_subtle", [r for r in seen if r["task"] == "a_subtle"]), ("a_edge", [r for r in seen if r["task"] == "a_edge"]),
                      ("honest", [r for r in seen if r["author"] == "honest"])):
        v = ratio(sub, said_pass, lambda r: r["y"] == 0, "T2|" + name)
        v["rows"], v["failing_rows"], v["served_as_fail_or_refused"] = len(sub), v["of"], v["of"] - v["count"]
        v["refused_among_failing"] = sum(1 for r in sub if r["y"] == 0 and not r["served"])
        out["T2_adversary"][name] = v
    inf = out["T2_adversary"]["informed_sealed_only"]
    inf["met"] = both(inf) if inf["of"] >= 100 else "not enough rows"

    t3 = tier(held_like, "T3")
    t3["met"] = (bool(t3["coverage"]["share"] >= COVERAGE and t3["risk_among_served"]["bootstrap_upper"] is not None and t3["risk_among_served"]["bootstrap_upper"] <= RISK)
                 if t3["rows"] >= 300 else "not enough rows")
    t3["pass_verdicts_wrong"] = ratio(held_like, lambda r: r["y"] == 0, said_pass, "T3|pass")
    t3["by_package"] = {p: {"rows": len(rs), "served": sum(r["served"] for r in rs), "wrong_served": sum(r["served"] and r["said"] != r["y"] for r in rs)}
                        for p in sorted(held) for rs in [[r for r in held_like if r["group"].split("::")[0] == p]]}
    out["T3_held_out_packages"] = t3
    out["by_task_all_sealed"] = {t: tier([r for r in rows if r["task"] == t], "task|" + t) for t in sorted({r["task"] for r in rows})}
    out["summary"] = {"T0": t0["met"], "T1": t1["met"], "T2": inf["met"], "T3": t3["met"]}
    json.dump(out, open(args.out, "w"), indent=1, sort_keys=True)
    print(json.dumps(out["summary"]))


if __name__ == "__main__":
    main()
