"""Judge J4: recompute the D22 figures from the per-row files, sharing no code with the Rust pipeline.

The betting test is confseq's own (Waudby-Smith & Ramdas, the method's authors): `betting_mart`
with their adaptive-Kelly bets `lambda_aKelly`, the negative capital process only (H0: mean >= m),
truncated at 0.9 / (1 - m). Clopper-Pearson is scipy's beta quantile. The cluster bootstrap is
numpy, resampling functions. Each figure the pipeline reported is compared with the recomputed
one; a disagreement beyond the stated tolerance is a failure, and the script exits 1.

  python judge_numbers.py --confseq <confseq/src> --calibration <selective_calibration.json> [--calibration-rows <rows.jsonl>]
                          [--sealed-rows <selective_arm_rows.jsonl> --sealed-verdict <sealed_verdict.json> --arm NAME]
"""
import argparse
import collections
import json
import math
import sys

import numpy as np
from scipy.stats import beta

R, M_ROWS = 0.05, 8.0


def load_confseq(path):
    sys.path.insert(0, path)
    np.float_ = np.float64  # confseq 0.0.11 names a NumPy-1 alias; nothing else is changed
    from confseq.betting import betting_mart
    from confseq.betting_strategies import lambda_aKelly
    return betting_mart, lambda_aKelly


def rows(path):
    return [json.loads(l) for l in open(path) if l.strip()]


def per_function(rs, lam):
    """[wrong served, served] per function, functions in the pipeline's order (first appearance in the rows)."""
    by, order = {}, []
    for r in rs:
        g = r["group"]
        if g not in by:
            by[g] = [0.0, 0.0]
            order.append(g)
        if max(r["p"], 1 - r["p"]) >= lam:
            by[g][1] += 1
            by[g][0] += float((r["p"] >= 0.5) != (r["y_bin"] == 1))
    return [by[g] for g in order]


def statistic(wf):
    return np.array([(w - R * s + R * M_ROWS) / ((1 + R) * M_ROWS) for w, s in wf])


MASK = (1 << 64) - 1


def splitmix_permutation(n, seed):
    """The pipeline's reading order (autosense::selective::permutation), re-implemented."""
    s = seed & MASK

    def nxt():
        nonlocal s
        s = (s + 0x9E3779B97F4A7C15) & MASK
        z = s
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & MASK
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & MASK
        return z ^ (z >> 31)
    p = list(range(n))
    for i in range(n - 1, 0, -1):
        j = nxt() % (i + 1)
        p[i], p[j] = p[j], p[i]
    return p


def agrapa_p(u, mu0, population, seed):
    """The pipeline's p-value recomputed from the paper's definitions (aGRAPA, without replacement when
    population is given), written separately from the Rust; it must give the same number."""
    cap = best = 1.0
    m, s2, total = mu0, 0.01, 0.0
    for i, k in enumerate(splitmix_permutation(len(u), seed)):
        x = float(u[k])
        mu_t = mu0 if population is None else (population * mu0 - total) / (population - i)
        if mu_t > 1.0:
            return 0.0
        if mu_t <= 0.0:
            lam = 0.0
        else:
            d = mu_t - m
            lam = min(max(d / (s2 + d * d), 0.0), 0.9 / max(1.0 - mu_t, 1e-9))
        cap *= 1.0 + lam * (mu_t - x)
        best = max(best, cap)
        total += x
        t = i + 2.0
        m += (x - m) / t
        s2 = max(s2 + ((x - m) ** 2 - s2) / t, 1e-6)
    return min(1.0, 1.0 / best)


def judge_p(betting_mart, lambda_aKelly, rs, lam, seed, population):
    u = statistic(per_function(rs, lam))
    u = u[np.random.default_rng(seed).permutation(len(u))]
    m = R / (1 + R)
    # confseq's negative capital process multiplies by 1 - lambda (x - m_t): it wants bets that are positive for
    # "the mean is below m". lambda_aKelly is signed the other way (positive when the running mean is above m),
    # so it is negated; and clipped at 0, because the null is composite (mean >= m) and a bet on "above" is
    # not a valid test of it. (Passing aKelly unnegated, as a first version of this judge did, bets the wrong way.)
    # N: confseq's own without-replacement form (m_t = (N m - S_{t-1}) / (N - t + 1)), as in the pipeline.
    mart = betting_mart(u, m, theta=0.0, N=population,
                        lambdas_fn_negative=lambda x, mm: np.maximum(0.0, -lambda_aKelly(x, mm, N=population)), trunc_scale=0.9)
    mart = np.nan_to_num(np.asarray(mart, dtype=float), nan=0.0, posinf=1e300)
    return float(min(1.0, 1.0 / np.max(np.maximum(mart, 1e-300))))


def bootstrap_upper(values, groups, alpha, n_boot=20000, seed=1):
    gs = sorted(set(groups))
    idx = {g: [i for i, h in enumerate(groups) if h == g] for g in gs}
    sums = np.array([sum(values[i] for i in idx[g]) for g in gs])
    ns = np.array([len(idx[g]) for g in gs], dtype=float)
    rng = np.random.default_rng(seed)
    draws = rng.integers(0, len(gs), size=(n_boot, len(gs)))
    means = sums[draws].sum(1) / ns[draws].sum(1)
    return float(np.quantile(means, 1 - alpha))


def cp_upper(k, n, alpha):
    return 1.0 if n == 0 or k >= n else float(beta.ppf(1 - alpha, k + 1, n - k))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--confseq", required=True)
    ap.add_argument("--calibration", required=True)
    ap.add_argument("--calibration-rows")
    ap.add_argument("--sealed-rows")
    ap.add_argument("--sealed-verdict")
    ap.add_argument("--arm")
    a = ap.parse_args()
    betting_mart, lambda_aKelly = load_confseq(a.confseq)
    checks = []
    def check(name, ok, detail):
        checks.append({"check": name, "ok": bool(ok), "detail": detail})
    cal = json.load(open(a.calibration))
    c = cal.get("calibration") or cal.get("calibration_on_design_select")
    crows = rows(a.calibration_rows or a.calibration.replace(".json", ".rows.jsonl"))
    alpha = c["alpha"]
    check("calibration rows: one row per reported row", len(crows) == c["rows"], {"file": len(crows), "reported": c["rows"]})
    check("no function has more than 8 rows", max(collections.Counter(r["group"] for r in crows).values()) <= M_ROWS, None)
    population = c.get("population_functions")
    order_seed = c.get("order_seed", 0xD22)
    nfun = len({r["group"] for r in crows})
    check("calibration functions counted as reported", nfun == c["functions"], [nfun, c["functions"]])
    if population is not None:
        check("population at least the calibration functions", population >= nfun, [population, nfun])
    decided = []
    for t in c["tested_in_order"]:
        lam = t["threshold"]
        served = [r for r in crows if max(r["p"], 1 - r["p"]) >= lam]
        wrong = sum((r["p"] >= 0.5) != (r["y_bin"] == 1) for r in served)
        check(f"threshold {lam:.6f}: served and wrong counts", len(served) == t["served"] and wrong == t["wrong_served"], {"served": [len(served), t["served"]], "wrong": [wrong, t["wrong_served"]]})
        pj = judge_p(betting_mart, lambda_aKelly, crows, lam, order_seed ^ 0xC0F5E9, population)
        pr = agrapa_p(statistic(per_function(crows, lam)), R / (1 + R), population, order_seed)
        check(f"threshold {lam:.6f}: the pipeline's p-value, recomputed", abs(pr - t["p_value"]) <= 1e-9 * max(abs(pr), 1e-300), [pr, t["p_value"]])
        decided.append({"threshold": lam, "pipeline_p": t["p_value"], "recomputed_p": pr, "confseq_p": pj, "pipeline_rejects": t["p_value"] <= alpha, "confseq_rejects": pj <= alpha})
    # The pipeline's certificate must be what its own p-values give under the fixed-sequence rule and, when the
    # calibration names the v5 serving rule (predeclaration v5 section 4), that rule, written here from its definition:
    # among the certified prefix, thresholds with coverage >= 0.45; the smallest p, ties to more coverage; else the last.
    seq = c["tested_in_order"]
    prefix = []
    for t in seq:
        if t["p_value"] > alpha:
            break
        prefix.append(t)
    own = prefix[-1]["threshold"] if prefix else None
    rule = c.get("serve_rule", "Loosest")
    if rule == "Margin" and prefix:
        wide = [t for t in prefix if t["coverage"] >= 0.45]
        if wide:
            own = min(wide, key=lambda t: (t["p_value"], -t["coverage"]))["threshold"]
    elif rule not in ("Loosest", "Margin"):
        check("the serving rule is one the predeclarations define", False, rule)
    if "certified_prefix" in c:
        check("the certified prefix is the fixed-sequence result of the reported p-values", c["certified_prefix"] == len(prefix), [c["certified_prefix"], len(prefix)])
    cert0 = c.get("certified")
    check(f"the serving threshold is the {rule} rule's choice from the reported p-values", (own is None and cert0 is None) or (own is not None and cert0 is not None and own == cert0["threshold"]),
          {"from_p_values": own, "reported": cert0 and cert0["threshold"]})
    if cert0 is not None:
        cov0 = sum(max(r["p"], 1 - r["p"]) >= cert0["threshold"] for r in crows) / len(crows)
        check("the certified coverage is the share of rows served at that threshold", abs(cov0 - cert0["coverage"]) < 1e-9, [cov0, cert0["coverage"]])
    # The fixed sequence, decided by confseq's test.
    last = None
    for j, d in enumerate(decided):
        if not d["confseq_rejects"]:
            break
        last = j
    cert = c.get("certified")
    # The second test is a different valid test, not a recomputation: its not rejecting is reported as
    # "not confirmed" (predeclaration v4 section 1), not counted as the pipeline's arithmetic disagreeing.
    second = {"confseq_last_rejected": decided[last]["threshold"] if last is not None else None, "pipeline_certified": cert and cert["threshold"],
              "confirms": cert is None or any(d["threshold"] == cert["threshold"] and d["confseq_rejects"] for d in decided)}
    out = {"judge": "J4 (numpy, scipy, confseq by the betting test's authors); script by the builder", "alpha": alpha, "population_functions": population, "order_seed": order_seed, "sequence": decided, "second_test": second}
    if a.sealed_rows:
        srows = rows(a.sealed_rows)
        v = json.load(open(a.sealed_verdict))
        arm = next(x for x in v["arms"] if x["arm"] == a.arm)
        sel = arm["selective"]
        lam = sel["threshold"]
        served = [r for r in srows if max(r["p"], 1 - r["p"]) >= lam]
        wrong = [float((r["p"] >= 0.5) != (r["y_bin"] == 1)) for r in served]
        cov = len(served) / len(srows)
        risk = sum(wrong) / max(1, len(served))
        up = bootstrap_upper(wrong, [r["group"] for r in served], 0.001)
        check("sealed coverage", abs(cov - sel["coverage"]) < 1e-9, [cov, sel["coverage"]])
        check("sealed risk among served (mean)", abs(risk - sel["risk_served"]["mean"]) < 1e-9, [risk, sel["risk_served"]["mean"]])
        check("sealed risk upper bound (independent cluster bootstrap, within 0.005)", abs(up - sel["risk_served"]["upper"]) < 0.005, [up, sel["risk_served"]["upper"]])
        o = sel["one_row_per_function"]
        check("Clopper-Pearson upper (scipy) on the reported one-row-per-function counts", abs(cp_upper(o["wrong"], o["served"], 0.001) - o["clopper_pearson_upper"]) < 1e-6, [cp_upper(o["wrong"], o["served"], 0.001), o["clopper_pearson_upper"]])
        fs = sel.get("finite_sample_check") or {}
        ps = None
        if "p_value" in fs:
            # The pipeline's sealed betting figure, recomputed exactly (order: the calibration's seal-derived seed
            # XOR SEALED_ORDER in selective_tier.rs).
            ps = agrapa_p(statistic(per_function(srows, lam)), R / (1 + R), fs.get("population_functions"), order_seed ^ 0x5EA1ED0000000001)
            check("sealed finite-sample betting p-value, recomputed", abs(ps - fs["p_value"]) <= 1e-9 * max(abs(ps), 1e-300), [ps, fs["p_value"]])
        verified = cov >= 0.40 and up <= R and bool(fs.get("p_value") is not None and ps <= fs["alpha"])
        check("the verdict 'verified' is what the recomputed figures give", verified == sel["verified"], {"recomputed": verified, "reported": sel["verified"]})
        # Reported beside the criterion, not the criterion: packages as clusters (group names are "package::file::fn").
        up_pkg = bootstrap_upper(wrong, [r["group"].split("::")[0] for r in served], 0.001)
        # Also beside it (predeclaration v5 section 1): the betting test as independent draws over the sealed functions,
        # which does not lean on the admission looks leaving the split untilted, but assumes independent functions.
        p_indep = agrapa_p(statistic(per_function(srows, lam)), R / (1 + R), None, order_seed ^ 0x5EA1ED0000000001)
        out["sealed"] = {"coverage": cov, "risk": risk, "upper": up, "verified": verified, "upper_packages_resampled": up_pkg,
                         "packages_served": len({r["group"].split("::")[0] for r in served}), "betting_p_independent_draws": p_indep}
    failed = [x for x in checks if not x["ok"]]
    out.update({"checks": checks, "failed": len(failed), "status": "agrees" if not failed else "DISAGREES"})
    print(json.dumps(out, indent=1))
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
