"""Design-only feasibility study for the D22 selective tier (no Eval-Certify or sealed row is read).

Fit on Design-Train, threshold grid from Design-Train group-cross-validated confidences, calibrate on
Design-Select exactly as Eval-Certify would be calibrated, and report what coverage each p-value
method certifies at risk <= 0.05, alpha = 0.001:
  wsr       Waudby-Smith & Ramdas betting test on per-function (served-error - r * served) shares
  binom1    exact binomial on one seeded row per function
  python study_selective.py <data> <senses_dir> <train_ids.json> <select_ids.json> [out.json]
"""
import json
import math
import sys

import numpy as np
from scipy.stats import binom
from sklearn.ensemble import HistGradientBoostingClassifier
from sklearn.linear_model import LogisticRegression
from sklearn.model_selection import GroupKFold
from sklearn.pipeline import make_pipeline
from sklearn.preprocessing import StandardScaler

R, ALPHA = 0.05, 0.001
COVERAGES = [round(0.20 + 0.05 * j, 2) for j in range(16)]  # 0.20 .. 0.95, strictest first


def wsr_pvalue(u, mu0, seed=0):
    """p-value for H0: E[u] >= mu0, u in [0, 1]; aGRAPA bets from past values only, Ville's inequality."""
    u = np.asarray(u, float)[np.random.default_rng(seed).permutation(len(u))]
    cap, best, m, s2 = 1.0, 1.0, mu0, 0.01
    lam_max = 0.9 / (1.0 - mu0)
    for i, x in enumerate(u):
        d = mu0 - m
        lam = min(max(d / (s2 + d * d), 0.0), lam_max)
        cap *= 1.0 + lam * (mu0 - x)
        best = max(best, cap)
        t = i + 2
        m += (x - m) / t
        s2 = max(s2 + ((x - m) ** 2 - s2) / t, 1e-6)
    return min(1.0, 1.0 / best)


M = 10.0  # rows per function at most


def wsr_for(conf, wrong, groups, lam):
    served = conf >= lam
    us = []
    for g in np.unique(groups):
        k = groups == g
        w, s = float((served[k] & wrong[k]).sum()), float(served[k].sum())
        us.append((w - R * s + R * M) / ((1 + R) * M))
    return wsr_pvalue(us, R / (1 + R))


def binom1_for(conf, wrong, groups, lam, seed=7):
    rng = np.random.default_rng(seed)
    pick = [rng.choice(np.where(groups == g)[0]) for g in np.unique(groups)]
    s = [i for i in pick if conf[i] >= lam]
    k = int(sum(wrong[i] for i in s))
    return float(binom.cdf(k, len(s), R)) if s else 1.0, len(s), k


def fixed_sequence(pvals):
    ok = None
    for j, p in enumerate(pvals):
        if p > ALPHA:
            break
        ok = j
    return ok


def main():
    data, sdir, ftr, fse = sys.argv[1:5]
    out_path = sys.argv[5] if len(sys.argv) > 5 else None
    man = json.load(open(f"{data}/manifest.json"))
    pos = man["classes"].index("pass")
    y_of = {json.loads(l)["id"]: json.loads(l)["y"] for l in open(f"{data}/anchors.jsonl")}
    grp = {json.loads(l)["id"]: json.loads(l)["group"] for l in open(f"{data}/atoms.jsonl")}
    ids = [l.strip() for l in open(f"{sdir}/ids.txt")]
    row = {i: k for k, i in enumerate(ids)}
    import glob, os
    X = np.hstack([np.fromfile(f, dtype=np.float32).reshape(len(ids), -1).astype(float) for f in sorted(glob.glob(f"{sdir}/*.f32"))])
    tr = [i for i in json.load(open(ftr))["ids"] if i in row]
    se = [i for i in json.load(open(fse))["ids"] if i in row]
    gtr = np.array([hash(grp[i]) % (1 << 31) for i in tr]); gse = np.array([grp[i] for i in se])
    ytr = np.array([int(y_of[i] == pos) for i in tr]); yse = np.array([int(y_of[i] == pos) for i in se])
    Xtr, Xse = X[[row[i] for i in tr]], X[[row[i] for i in se]]
    report = {"rows": {"train": len(tr), "select": len(se)}, "functions_select": int(len(np.unique(gse))), "risk": R, "alpha": ALPHA, "readers": {}}
    readers = {
        "linear": lambda: make_pipeline(StandardScaler(), LogisticRegression(max_iter=3000)),
        "boosted": lambda: HistGradientBoostingClassifier(max_iter=400, learning_rate=0.06, max_leaf_nodes=31, l2_regularization=1.0, early_stopping=True, validation_fraction=0.15, random_state=0),
    }
    for name, make in readers.items():
        oof = np.zeros(len(tr))
        for a, b in GroupKFold(5).split(Xtr, ytr, gtr):
            oof[b] = make().fit(Xtr[a], ytr[a]).predict_proba(Xtr[b])[:, 1]
        conf_tr = np.maximum(oof, 1 - oof)
        grid = [float(np.quantile(conf_tr, 1 - c)) for c in COVERAGES]
        p = make().fit(Xtr, ytr).predict_proba(Xse)[:, 1]
        conf, wrong = np.maximum(p, 1 - p), (p >= 0.5).astype(int) != yse
        rows = []
        for c, lam in zip(COVERAGES, grid):
            served = conf >= lam
            pb, nb, kb = binom1_for(conf, wrong, gse, lam)
            rows.append({"design_coverage": c, "threshold": round(lam, 5), "select_coverage": round(float(served.mean()), 4),
                         "select_error_served": round(float(wrong[served].mean()), 4) if served.any() else None,
                         "p_wsr": float(wsr_for(conf, wrong, gse, lam)), "p_binom1": pb, "binom1_n": nb, "binom1_k": kb})
        jw = fixed_sequence([r["p_wsr"] for r in rows]); jb = fixed_sequence([r["p_binom1"] for r in rows])
        report["readers"][name] = {"accuracy_all": round(float(1 - wrong.mean()), 4), "grid": rows,
                                   "certified_wsr": rows[jw] if jw is not None else None, "certified_binom1": rows[jb] if jb is not None else None}
    s = json.dumps(report, indent=1)
    print(s)
    if out_path:
        open(out_path, "w").write(s)


if __name__ == "__main__":
    main()
