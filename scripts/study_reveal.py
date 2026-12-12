"""Design-only gain test for the D23 readings (no Eval-Certify or sealed row is read).

The `reveal` and `reveal_x_entry` blocks are computed for every atom from a fresh UNPATCHED trace
(new_trace: summaries, entries and reveal files written by the current trace plugin) and the cohort's
existing entry replay (old_trace/entry_replay.jsonl). The new trace's entry captures must equal the
old ones call for call, or the join would pair codes with the wrong calls; the script refuses otherwise.
Then, fitted on Design-Train and scored on Design-Select, it reports what the panel's readings carry
with and without the new blocks, on Y_diag and Y_bin.
  python study_reveal.py <data> <new_trace> <old_trace> <senses_dir> <train_ids.json> <select_ids.json> <out.json>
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

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "code"))
import trace_features as tf  # noqa: E402


def H(y, k):
    p = np.bincount(y, minlength=k) / len(y)
    return float(-(p[p > 0] * np.log2(p[p > 0])).sum())


def bits(p, y, k):
    ll = float(-np.log2(np.clip(p[np.arange(len(y)), y], 1e-9, 1)).mean())
    return {"accuracy": round(float((p.argmax(1) == y).mean()), 4), "log_loss": round(ll, 4), "entropy": round(H(y, k), 4), "bits": round(H(y, k) - ll, 4)}


def full(p, m, k):
    q = np.full((p.shape[0], k), 1e-6)
    q[:, m.classes_] = p
    return q / q.sum(1, keepdims=True)


def main():
    data, new, old, sdir, ftr, fse, out = sys.argv[1:8]
    atoms, _, _ = tf.load(new)
    entry = {}
    for l in open(os.path.join(old, "entry_replay.jsonl")):
        r = json.loads(l)
        entry[r["id"]] = r
    # The join is call by call: a test's codes are used only where its captured calls are the same calls, in the
    # same order, as the captures the old entry replay ran on. Elsewhere that test counts as unwatched.
    same_tests, all_tests, joined = 0, 0, {}
    for f in sorted(glob.glob(os.path.join(new, "*.entries.json"))):
        pkg = os.path.basename(f)[:-len(".entries.json")]
        g = os.path.join(old, os.path.basename(f))
        newe, olde = json.load(open(f)), (json.load(open(g)) if os.path.exists(g) else {})
        rvp = json.load(open(os.path.join(new, pkg + ".reveal.json")))
        use = {}
        for t, calls in olde.items():
            all_tests += 1
            if newe.get(t) == calls and len(rvp["entry_use"].get(t, [])) == len(calls):
                same_tests += 1
                use[t] = rvp["entry_use"].get(t, [])  # a test with no captured calls has no codes
            else:
                use[t] = ["unwatched"] * len(calls)
        joined[pkg] = {"entry_use": use, "checks": rvp.get("checks", {})}
    ids = [l.strip() for l in open(os.path.join(sdir, "ids.txt"))]
    missing = [i for i in ids if i not in atoms]
    rep = {"tests_with_identical_entry_captures": same_tests, "tests_with_entry_captures": all_tests, "atoms_without_new_trace": len(missing)}

    def feats(i):
        fn, site, tests, pkg, rv, *_ = atoms[i]
        ok = fn["found"] and site.get("found")
        reach = set(site["tests"]) if ok else set()
        a, _ = tf.reveal_blocks(rv, reach, len(reach), None)          # unpatched only: the new trace's own codes
        _, b = tf.reveal_blocks(joined.get(pkg), reach, len(reach), entry.get(i))  # joined only where the calls match
        return a + b
    rv = np.array([feats(i) if i in atoms else [0.0] * 29 for i in ids])
    man = json.load(open(os.path.join(data, "manifest.json")))
    K = len(man["classes"])
    pos = man["classes"].index("pass")
    y_of = {json.loads(l)["id"]: json.loads(l)["y"] for l in open(os.path.join(data, "anchors.jsonl"))}
    row = {i: k for k, i in enumerate(ids)}
    X = np.hstack([np.fromfile(f, dtype=np.float32).reshape(len(ids), -1).astype(float) for f in sorted(glob.glob(os.path.join(sdir, "*.f32")))])
    # Rows whose package the new trace covers; both readers are fitted and scored on exactly these.
    tr = [row[i] for i in json.load(open(ftr))["ids"] if i in row and i in atoms]
    se = [row[i] for i in json.load(open(fse))["ids"] if i in row and i in atoms]
    rep["rows"] = {"train": len(tr), "select": len(se)}
    y = np.array([y_of[i] for i in ids])
    rep["reveal_dims"] = int(rv.shape[1])
    rep["reveal_nonzero_share_select"] = round(float((np.abs(rv[se]).sum(1) > 0).mean()), 4)
    codes = {}
    for i in np.array(ids)[se]:
        if i in atoms and atoms[i][4]:
            for t in (atoms[i][1].get("tests") or []):
                for c in atoms[i][4]["entry_use"].get(str(t), []):
                    codes[c] = codes.get(c, 0) + 1
    rep["use_codes_over_reaching_tests_select"] = codes
    rep["results"] = {}
    for label, yy, k in (("y_diag", y, K), ("y_bin", (y == pos).astype(int), 2)):
        res = {}
        for name, Z in (("panel", X), ("panel+reveal", np.hstack([X, rv]))):
            lin = make_pipeline(StandardScaler(), LogisticRegression(max_iter=3000)).fit(Z[tr], yy[tr])
            gb = HistGradientBoostingClassifier(max_iter=400, learning_rate=0.06, max_leaf_nodes=31, l2_regularization=1.0, early_stopping=True, validation_fraction=0.15, random_state=0).fit(Z[tr], yy[tr])
            res[name] = {"linear": bits(full(lin.predict_proba(Z[se]), lin, k), yy[se], k), "boosted": bits(full(gb.predict_proba(Z[se]), gb, k), yy[se], k)}
        res["gain_bits"] = {r: round(res["panel+reveal"][r]["bits"] - res["panel"][r]["bits"], 4) for r in ("linear", "boosted")}
        rep["results"][label] = res
    json.dump(rep, open(out, "w"), indent=1)
    print(json.dumps(rep, indent=1))


if __name__ == "__main__":
    main()
