"""v5 design study on v4's spent rows: how the served risk, coverage and finite-sample p-value move with the threshold.

v4's seal is spent, and v5 uses a new corpus, so reading v4's sealed rows here informs v5's design without touching
any v5 row. It is still a look at outcomes, so v5's predeclaration reports this study and its numbers.
For every threshold v4's calibration tested, and for each of the two splits (Eval-Certify calibration rows, Sealed-Final
rows), it gives coverage, risk among served, and the pipeline's aGRAPA without-replacement p-value (J4's re-implementation,
which matched the pipeline exactly on v4).
  python study_power_v4.py <selective_arm.json> <calibration_rows.jsonl> <sealed_rows.jsonl> <sealed_verdict.json> <out.json>
"""
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import judge_numbers as J  # noqa: E402


def at(rs, lam, population, seed):
    wf = J.per_function(rs, lam)
    w, s = sum(x[0] for x in wf), sum(x[1] for x in wf)
    return {"coverage": round(s / len(rs), 4), "served": int(s), "risk": round(w / s, 4) if s else None,
            "p": J.agrapa_p(J.statistic(wf), J.R / (1 + J.R), population, seed)}


def main():
    sel, crow, srow, verd, out = sys.argv[1:6]
    c = json.load(open(sel))["calibration"]
    v = json.load(open(verd))
    seed = c["order_seed"]
    # The sealed test's population is P, every unseen function (Eval-Certify and Sealed-Final), as in the pipeline.
    spop = next(a["selective"]["finite_sample_check"]["population_functions"] for a in v["arms"] if a.get("selective"))
    crs, srs = J.rows(crow), J.rows(srow)
    res = []
    for t in c["tested_in_order"]:
        lam = t["threshold"]
        res.append({"threshold": round(lam, 5), "pipeline_calibration_p": t.get("p_value"),
                    "eval_certify": at(crs, lam, c["population_functions"], seed),
                    "sealed": at(srs, lam, spop, seed ^ 0x5EA1ED0000000001)})
    # Every candidate tighter than the loosest tested one, too: a sweep over served share on the sealed rows.
    conf = sorted({max(r["p"], 1 - r["p"]) for r in srs}, reverse=True)
    sweep = []
    for q in (0.2, 0.25, 0.3, 0.35, 0.4, 0.45, 0.5, 0.55, 0.6):
        lam = conf[int(q * len(conf)) - 1]
        sweep.append({"target_coverage": q, "threshold": round(lam, 5), "sealed": at(srs, lam, spop, seed ^ 0x5EA1ED0000000001),
                      "eval_certify": at(crs, lam, c["population_functions"], seed)})
    rep = {"sealed_functions": spop, "calibration_population": c["population_functions"], "tested_in_order": res, "sweep": sweep}
    json.dump(rep, open(out, "w"), indent=1)
    for r in res:
        print("tested", r["threshold"], "EC", r["eval_certify"], "SF", r["sealed"])
    for r in sweep:
        print("sweep", r["target_coverage"], r["threshold"], "EC", r["eval_certify"], "SF", r["sealed"])


if __name__ == "__main__":
    main()
