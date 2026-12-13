"""Design-only audit of the `reveal` readings (J5's open finding on report_v4 §8). No Eval-Certify or sealed row is read.

J5 asked how close `reveal` comes to the label's own mechanism. This measures it three ways, fitted on Design-Train and
scored on Design-Select:
  1. what reveal, reveal_x_entry and the learned hsic_reveal carry on their own and beside entry_kind, against the rest
     of the panel with and without them (bits and accuracy, Y_diag and Y_bin, a linear and a boosted reader);
  2. how many Design-Select rows a reveal pattern alone nearly decides: patterns seen at least MIN_SUPPORT times on
     Design-Train, scored by how pure their label is on Design-Select;
  3. a null: the reveal-only linear reader refitted on Design-Train labels shuffled within package, NULL_REPS times.
  python audit_reveal.py <data> <senses_a> <senses_h> <train_ids.json> <select_ids.json> <out.json>
"""
import glob
import json
import os
import sys

import numpy as np
from sklearn.ensemble import HistGradientBoostingClassifier
from sklearn.linear_model import LogisticRegression
from sklearn.pipeline import make_pipeline
from sklearn.preprocessing import StandardScaler

MIN_SUPPORT, PURE, NULL_REPS = 20, 0.95, 20
REVEAL = ("reveal", "reveal_x_entry")


def H(y, k):
    p = np.bincount(y, minlength=k) / len(y)
    return float(-(p[p > 0] * np.log2(p[p > 0])).sum())


def score(p, y, k):
    ll = float(-np.log2(np.clip(p[np.arange(len(y)), y], 1e-9, 1)).mean())
    return {"accuracy": round(float((p.argmax(1) == y).mean()), 4), "bits": round(H(y, k) - ll, 4)}


def full(p, m, k):
    q = np.full((p.shape[0], k), 1e-6)
    q[:, m.classes_] = p
    return q / q.sum(1, keepdims=True)


def readings(sdir):
    ids = [l.strip() for l in open(os.path.join(sdir, "ids.txt"))]
    out = {}
    for f in sorted(glob.glob(os.path.join(sdir, "*.f32"))):
        out[os.path.basename(f)[:-4]] = np.fromfile(f, dtype=np.float32).reshape(len(ids), -1).astype(float)
    return ids, out


def fit_score(Z, tr, se, yy, k, boosted=True):
    lin = make_pipeline(StandardScaler(), LogisticRegression(max_iter=3000)).fit(Z[tr], yy[tr])
    res = {"linear": score(full(lin.predict_proba(Z[se]), lin, k), yy[se], k)}
    if boosted:
        gb = HistGradientBoostingClassifier(max_iter=400, learning_rate=0.06, max_leaf_nodes=31, l2_regularization=1.0,
                                            early_stopping=True, validation_fraction=0.15, random_state=0).fit(Z[tr], yy[tr])
        res["boosted"] = score(full(gb.predict_proba(Z[se]), gb, k), yy[se], k)
    return res


def main():
    data, sa, sh, ftr, fse, out = sys.argv[1:7]
    ids, A = readings(sa)
    hids, Hr = readings(sh)
    hrow = {i: n for n, i in enumerate(hids)}
    order = np.array([hrow.get(i, -1) for i in ids])
    if (order < 0).any():
        raise SystemExit(f"{int((order < 0).sum())} rows of senses_a have no hsic reading")
    Hr = {k: v[order] for k, v in Hr.items()}
    man = json.load(open(os.path.join(data, "manifest.json")))
    K, pos = len(man["classes"]), man["classes"].index("pass")
    y_of, pkg_of = {}, {}
    for l in open(os.path.join(data, "anchors.jsonl")):
        r = json.loads(l)
        y_of[r["id"]] = r["y"]
    for l in open(os.path.join(data, "atoms.jsonl")):
        r = json.loads(l)
        pkg_of[r["id"]] = r["group"].split("::")[0]
    row = {i: n for n, i in enumerate(ids)}
    tr = np.array([row[i] for i in json.load(open(ftr))["ids"] if i in row])
    se = np.array([row[i] for i in json.load(open(fse))["ids"] if i in row])
    y = np.array([y_of[i] for i in ids])
    rep = {"rows": {"design_train": int(len(tr)), "design_select": int(len(se))},
           "readings_seen": sorted(A) + sorted(Hr), "settings": {"min_support": MIN_SUPPORT, "pure": PURE, "null_reps": NULL_REPS}}
    rest = [k for k in sorted(A) if k not in REVEAL]
    hrest = [k for k in sorted(Hr) if k != "hsic_reveal"]
    sets = {
        "reveal": [A["reveal"]],
        "reveal_x_entry": [A["reveal_x_entry"]],
        "entry_kind": [A["entry_kind"]],
        "reveal+entry_kind": [A["reveal"], A["entry_kind"]],
        "reveal+reveal_x_entry+entry_kind": [A["reveal"], A["reveal_x_entry"], A["entry_kind"]],
        "arm3a_rulers_without_reveal": [A[k] for k in rest],
        "arm3a_rulers_all": [A[k] for k in sorted(A)],
        "hsic_reveal": [Hr["hsic_reveal"]],
        "arm3c_without_hsic_reveal": [Hr[k] for k in hrest],
        "arm3c_all": [Hr[k] for k in sorted(Hr)],
    }
    rep["entropy_select"] = {"y_diag": round(H(y[se], K), 4), "y_bin": round(H((y[se] == pos).astype(int), 2), 4)}
    rep["readers"] = {}
    for label, yy, k in (("y_diag", y, K), ("y_bin", (y == pos).astype(int), 2)):
        rep["readers"][label] = {name: fit_score(np.hstack(parts), tr, se, yy, k) for name, parts in sets.items()}
        r = rep["readers"][label]
        rep["readers"][label]["gain_of_reveal_pair_over_rest"] = {m: round(r["arm3a_rulers_all"][m]["bits"] - r["arm3a_rulers_without_reveal"][m]["bits"], 4) for m in ("linear", "boosted")}
        rep["readers"][label]["gain_of_hsic_reveal_over_rest"] = {m: round(r["arm3c_all"][m]["bits"] - r["arm3c_without_hsic_reveal"][m]["bits"], 4) for m in ("linear", "boosted")}
    # 2. Patterns: a row's reveal vector, rounded, is its pattern.
    pat = [tuple(np.round(v, 3)) for v in A["reveal"]]
    rep["reveal_nonzero_share_select"] = round(float((np.abs(A["reveal"][se]).sum(1) > 0).mean()), 4)
    trc = {}
    for n in tr:
        trc.setdefault(pat[n], []).append(y[n])
    sec = {}
    for n in se:
        sec.setdefault(pat[n], []).append(y[n])
    pure_rows, decided, table = 0, 0, []
    for p, ys in trc.items():
        if len(ys) < MIN_SUPPORT or p not in sec:
            continue
        maj = int(np.bincount(ys).argmax())
        s = np.array(sec[p])
        share = float((s == maj).mean())
        decided += len(s)
        if share >= PURE:
            pure_rows += len(s)
        table.append({"train_rows": len(ys), "select_rows": int(len(s)), "majority": man["classes"][maj],
                      "select_majority_share": round(share, 4), "all_zero": bool(not any(p))})
    table.sort(key=lambda t: -t["select_rows"])
    rep["patterns"] = {"supported_patterns": len(table), "select_rows_in_supported_patterns": decided,
                       "select_rows_in_pure_patterns": pure_rows,
                       "select_share_in_pure_patterns": round(pure_rows / len(se), 4), "largest": table[:15],
                       "pure_patterns_not_all_zero": [t for t in table if t["select_majority_share"] >= PURE and not t["all_zero"]]}
    # 3. The null: labels shuffled within package on Design-Train.
    rng = np.random.default_rng(0)
    pk = np.array([pkg_of.get(ids[n], "?") for n in tr])
    null = []
    for _ in range(NULL_REPS):
        ys = y.copy()
        for g in np.unique(pk):
            m = tr[pk == g]
            ys[m] = rng.permutation(y[m])
        null.append(fit_score(A["reveal"], tr, se, ys, K, boosted=False)["linear"]["bits"])  # only train rows shuffled
    rep["null_reveal_linear_y_diag_bits"] = {"mean": round(float(np.mean(null)), 4), "max": round(float(np.max(null)), 4)}
    json.dump(rep, open(out, "w"), indent=1)
    print(json.dumps({k: rep[k] for k in ("rows", "entropy_select", "reveal_nonzero_share_select", "null_reveal_linear_y_diag_bits")}, indent=1))
    for label in ("y_diag", "y_bin"):
        for name, r in rep["readers"][label].items():
            print(label, name, r)
    print(json.dumps({k: v for k, v in rep["patterns"].items() if k != "largest"}, indent=1))


if __name__ == "__main__":
    main()
