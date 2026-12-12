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
    by = collections.defaultdict(lambda: [0.0, 0.0])
    for r in rs:
        c = max(r["p"], 1 - r["p"])
        if c >= lam:
            by[r["group"]][1] += 1
            by[r["group"]][0] += float((r["p"] >= 0.5) != (r["y_bin"] == 1))
    groups = sorted({r["group"] for r in rs})
    return [by[g] if g in by else [0.0, 0.0] for g in groups]


def judge_p(betting_mart, lambda_aKelly, rs, lam, seed):
    wf = per_function(rs, lam)
    u = np.array([(w - R * s + R * M_ROWS) / ((1 + R) * M_ROWS) for w, s in wf])
    u = u[np.random.default_rng(seed).permutation(len(u))]
    m = R / (1 + R)
    # confseq's negative capital process multiplies by 1 - lambda (x - m): it wants bets that are positive for
    # "the mean is below m". lambda_aKelly is signed the other way (positive when the running mean is above m),
    # so it is negated; and clipped at 0, because the null is composite (mean >= m) and a bet on "above" is
    # not a valid test of it. (Passing aKelly unnegated, as a first version of this judge did, bets the wrong way.)
    mart = betting_mart(u, m, theta=0.0, lambdas_fn_negative=lambda x, mm: np.maximum(0.0, -lambda_aKelly(x, mm)), trunc_scale=0.9)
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
    decided = []
    for t in c["tested_in_order"]:
        lam = t["threshold"]
        served = [r for r in crows if max(r["p"], 1 - r["p"]) >= lam]
        wrong = sum((r["p"] >= 0.5) != (r["y_bin"] == 1) for r in served)
        check(f"threshold {lam:.6f}: served and wrong counts", len(served) == t["served"] and wrong == t["wrong_served"], {"served": [len(served), t["served"]], "wrong": [wrong, t["wrong_served"]]})
        pj = judge_p(betting_mart, lambda_aKelly, crows, lam, 0xD22)
        decided.append({"threshold": lam, "pipeline_p": t["p_value"], "confseq_p": pj, "pipeline_rejects": t["p_value"] <= alpha, "confseq_rejects": pj <= alpha})
    # The pipeline's certificate must be what its own p-values give under the fixed-sequence rule.
    own = None
    for t in c["tested_in_order"]:
        if t["p_value"] > alpha:
            break
        own = t["threshold"]
    cert0 = c.get("certified")
    check("the certified threshold is the fixed-sequence result of the reported p-values", (own is None and cert0 is None) or (own is not None and cert0 is not None and own == cert0["threshold"]),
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
    out = {"judge": "J4 (numpy, scipy, confseq by the betting test's authors); script by the builder", "alpha": alpha, "sequence": decided, "second_test": second}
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
        verified = cov >= 0.40 and up <= R
        check("the verdict 'verified' is what the recomputed figures give", verified == sel["verified"], {"recomputed": verified, "reported": sel["verified"]})
        # Reported beside the criterion, not the criterion: packages as clusters (group names are "package::file::fn").
        up_pkg = bootstrap_upper(wrong, [r["group"].split("::")[0] for r in served], 0.001)
        out["sealed"] = {"coverage": cov, "risk": risk, "upper": up, "verified": verified, "upper_packages_resampled": up_pkg,
                         "packages_served": len({r["group"].split("::")[0] for r in served})}
    failed = [x for x in checks if not x["ok"]]
    out.update({"checks": checks, "failed": len(failed), "status": "agrees" if not failed else "DISAGREES"})
    print(json.dumps(out, indent=1))
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
