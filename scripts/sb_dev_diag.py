"""DEV-WORLD ONLY diagnostic for Track S: which hidden constant does each learned reading carry?

It reads `truth/` (the hidden constants), so it must never run on a world whose results are claimed. Probes are
fitted on Design-Train atoms and scored on Design-Select atoms; no other split is read.
  python scripts/sb_dev_diag.py --data D --store S --dataset NAME --readings DIR [--bin-dir target/release]
"""
import argparse
import json
import os
import sys

import numpy as np
from sklearn.linear_model import LogisticRegression
from sklearn.neural_network import MLPClassifier
from sklearn.preprocessing import StandardScaler

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "py"))
from common import split_ids


def main():
    ap = argparse.ArgumentParser()
    for a in ("--data", "--store", "--dataset", "--readings"):
        ap.add_argument(a, required=True)
    ap.add_argument("--bin-dir", default="target/release")
    a = ap.parse_args()
    ids = open(os.path.join(a.readings, "ids.txt")).read().split()
    pos = {i: k for k, i in enumerate(ids)}
    truth = {t["id"]: t for t in map(json.loads, open(os.path.join(a.data, "truth", "truth.jsonl")))}
    tr = [pos[i] for i in split_ids(a.store, a.dataset, "proposer", "design-train", a.bin_dir)]
    ds = [pos[i] for i in split_ids(a.store, a.dataset, "selector", "design-select", a.bin_dir)]
    K = np.array([truth[i]["k"] + [truth[i]["y"]] for i in ids])
    names = sorted(f[:-4] for f in os.listdir(a.readings) if f.endswith(".f32"))
    out, zs = {}, []
    for n in names:
        meta = json.load(open(os.path.join(a.readings, n + ".json")))
        z = np.fromfile(os.path.join(a.readings, n + ".f32"), dtype="<f4").reshape(len(ids), meta["source"]["cols"])
        zs.append(z)
        s = StandardScaler().fit(z[tr])
        row = {}
        for j, lab in enumerate(["k1", "k2", "k3", "k4", "k5", "y"]):
            clf = MLPClassifier((64,), max_iter=600, random_state=0).fit(s.transform(z[tr]), K[tr, j])
            acc = float((clf.predict(s.transform(z[ds])) == K[ds, j]).mean())
            chance = float(np.bincount(K[ds, j]).max() / len(ds))
            row[lab] = (round(acc, 3), round(chance, 3))
        out[n] = row
        print(n, "(accuracy, majority class):", row, flush=True)
    allz = np.concatenate(zs, axis=1)
    s = StandardScaler().fit(allz[tr])
    for kind, clf in (("linear", LogisticRegression(max_iter=3000)), ("mlp", MLPClassifier((128,), max_iter=800, random_state=0))):
        clf.fit(s.transform(allz[tr]), K[tr, 5])
        p = np.clip(clf.predict_proba(s.transform(allz[ds])), 1e-9, 1)
        ll = float(-np.mean(np.log2(p[np.arange(len(ds)), K[ds, 5]])))
        prior = np.bincount(K[ds, 5]) / len(ds)
        h = float(-(prior * np.log2(prior)).sum())
        print(f"all readings -> y, {kind}: accuracy {float((p.argmax(1) == K[ds, 5]).mean()):.3f}, bits {h - ll:.3f} of {h:.3f}")


if __name__ == "__main__":
    main()
