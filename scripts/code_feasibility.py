"""Feasibility study on a sealed-and-spent code cohort (development data only).

Question: how many bits of the label can each kind of input explain on
functions it was not fitted on? Nothing here touches a shot or a seal.

Every number is a held-out number: 5 folds, split by function (group), a
multinomial logistic readout fitted on 4 folds and scored on the fifth.
bits = cross-entropy of the fold's training prior minus cross-entropy of the
fitted readout, both on the held-out fold, averaged over atoms.

Inputs that are NOT allowed to a sense are marked [bound]: they are computed
from post-patch results and only say what a perfect sense of that kind could
reach.
"""
import argparse
import collections
import hashlib
import json
import math
import os
import sys

import numpy as np
from sklearn.linear_model import LogisticRegression
from sklearn.preprocessing import OneHotEncoder, StandardScaler

FOLDS = 5


def fold_of(group):
    return int(hashlib.sha256(("feasibility|" + group).encode()).hexdigest(), 16) % FOLDS


def bucket(n):
    return 0 if n == 0 else 1 if n == 1 else 2 if n <= 5 else 3 if n <= 20 else 4


def heldout_bits(X, y, folds, C=1.0):
    """X: dense float matrix or None (prior only). Returns (bits, prior_ce)."""
    gain, prior_ce = heldout_rows(X, y, folds, C)
    return float(gain.mean()), float(prior_ce.mean())


def heldout_rows(X, y, folds, C=1.0):
    """Per-atom held-out gain over the fold prior, and per-atom prior cross-entropy, in bits."""
    classes = np.unique(y)
    index = {c: i for i, c in enumerate(classes)}
    yi = np.array([index[c] for c in y])
    gain = np.zeros(len(y))
    prior_ce = np.zeros(len(y))
    for f in range(FOLDS):
        tr, te = folds != f, folds == f
        if te.sum() == 0:
            continue
        counts = np.bincount(yi[tr], minlength=len(classes)) + 0.5
        prior = counts / counts.sum()
        prior_ce[te] = -np.log2(prior[yi[te]])
        if X is None:
            continue
        present = np.unique(yi[tr])
        sc = StandardScaler().fit(X[tr])
        m = LogisticRegression(C=C, max_iter=400).fit(sc.transform(X[tr]), yi[tr])
        p = np.full((te.sum(), len(classes)), 1e-6)
        p[:, present] = m.predict_proba(sc.transform(X[te]))
        p = np.clip(p, 1e-6, None)
        p /= p.sum(axis=1, keepdims=True)
        gain[te] = prior_ce[te] + np.log2(p[np.arange(te.sum()), yi[te]])
    return gain, prior_ce


Z_ALPHA, Z_POWER, DELTA = 3.0902323, 0.8416212, 0.05   # one-sided 0.001; 80% power; the admission threshold


def power(rows, group_index, eval_groups):
    """From per-atom conditional gains: the cluster-bootstrap standard error at the observed number of
    function groups, scaled to `eval_groups`, and the number of groups 80% power would need."""
    rng = np.random.default_rng(20261210)
    g = np.asarray(group_index)
    n_g = g.max() + 1
    sums, counts = np.bincount(g, weights=rows, minlength=n_g), np.bincount(g, minlength=n_g).astype(float)
    means = []
    for _ in range(2000):
        pick = rng.integers(0, n_g, n_g)
        means.append(sums[pick].sum() / counts[pick].sum())
    se_obs = float(np.std(means))
    mu = float(rows.mean())
    se_eval = se_obs * (n_g / eval_groups) ** 0.5
    need = None if mu <= DELTA else int(np.ceil(n_g * ((Z_ALPHA + Z_POWER) * se_obs / (mu - DELTA)) ** 2))
    from statistics import NormalDist
    return {"mean_gain_bits": round(mu, 4), "se_at_observed_groups": round(se_obs, 4), "observed_groups": int(n_g), "eval_groups": eval_groups,
            "expected_lower_bound_at_eval_groups": round(mu - Z_ALPHA * se_eval, 4), "power_at_eval_groups": round(NormalDist().cdf((mu - DELTA) / se_eval - Z_ALPHA), 3) if se_eval > 0 else None,
            "groups_for_80pct_power": need}


def onehot(values):
    return OneHotEncoder(handle_unknown="ignore", sparse_output=False, min_frequency=5).fit_transform(np.array(values, dtype=object).reshape(-1, 1))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--data", required=True)
    ap.add_argument("--raw", required=True)
    ap.add_argument("--senses", nargs="*", default=[], help="directories of <name>.f32/.json + ids.txt")
    ap.add_argument("--trace", default=None, help="trace features jsonl, if built")
    ap.add_argument("--skip-wide", action="store_true", help="leave out readings wider than 64 columns")
    ap.add_argument("--eval-groups", type=int, default=400, help="function groups expected in the evaluation split (for the power table)")
    ap.add_argument("--only-greedy", action="store_true", help="skip the per-input table")
    ap.add_argument("--greedy", type=int, default=0, help="forward selection of this many senses by conditional held-out bits on Y_diag")
    ap.add_argument("--out", required=True)
    args = ap.parse_args()

    manifest = json.load(open(os.path.join(args.data, "manifest.json")))
    classes = manifest["classes"]
    atoms = [json.loads(l) for l in open(os.path.join(args.data, "atoms.jsonl"))]
    y_of = {a["id"]: a["y"] for a in map(json.loads, open(os.path.join(args.data, "anchors.jsonl")))}
    ids = [a["id"] for a in atoms]
    group = {a["id"]: a["group"] for a in atoms}
    mut = {}
    for l in open(os.path.join(args.raw, "mutants.jsonl")):
        m = json.loads(l)
        mut[m["id"]] = m
    first, sentinel = {}, {}
    for l in open(os.path.join(args.raw, "oracle_runs.jsonl")):
        r = json.loads(l)
        if r["repeat"] != 0:
            continue
        if r["kind"] == "sentinel":
            sentinel[r["group"]] = r
        else:
            first[r["id"]] = r

    y = np.array([y_of[i] for i in ids])
    folds = np.array([fold_of(group[i]) for i in ids])
    n = len(ids)
    name = [classes[v] for v in y]
    passed = np.array([c == "pass" for c in name])
    arch = np.array([c.split("/")[0] for c in name], dtype=object)
    nfail = np.array([len(first[i]["failures"]) + (6 if first[i]["collect_errors"] else 0) for i in ids])
    cnt = np.array([bucket(v) for v in nfail])

    targets = {
        "Y_diag (12 classes)": (y, np.ones(n, bool)),
        "pass / fail": (passed.astype(int), np.ones(n, bool)),
        "archetype | fail": (arch, ~passed),
        "failing-count bucket | fail": (cnt, ~passed),
    }

    feats = {}
    feats["package"] = onehot([mut[i]["package"] for i in ids])
    feats["mutation operator [not allowed: names the edit]"] = onehot([mut[i]["operator"] for i in ids])
    s_n = np.array([len(sentinel[group[i]]["failures"]) + (6 if sentinel[group[i]]["collect_errors"] else 0) for i in ids], dtype=float)
    feats["tests failing when the function raises at entry: log count [bound for 'tests executing the function']"] = np.c_[np.log1p(s_n), s_n == 1, s_n <= 5, s_n <= 20]
    # share of the sentinel's failing tests that this mutant fails: post-patch, a bound only
    sent_set = {g: {f[0] for f in r["failures"]} for g, r in sentinel.items()}
    share = np.array([len({f[0] for f in first[i]["failures"]} & sent_set[group[i]]) / max(1, len(sent_set[group[i]])) for i in ids])
    outside = np.array([len({f[0] for f in first[i]["failures"]} - sent_set[group[i]]) for i in ids])
    # leave-one-out function identity: the label mix of the function's other mutants
    by_group = collections.defaultdict(list)
    for k, i in enumerate(ids):
        by_group[group[i]].append(k)
    loo = np.zeros((n, len(classes)))
    for g, ks in by_group.items():
        tot = np.bincount(y[ks], minlength=len(classes)).astype(float)
        for k in ks:
            v = tot.copy()
            v[y[k]] -= 1
            loo[k] = v / max(1.0, v.sum())
    feats["function identity, leave-one-out label mix of its other mutants [bound for any per-function sense]"] = loo
    site_line = np.array([mut[i].get("site_line", 0) for i in ids], dtype=float)
    pre_lines = np.array([mut[i]["pre"].count("\n") + 1 for i in ids], dtype=float)
    feats["site position (line offset, relative offset, function length)"] = np.c_[site_line, site_line / pre_lines, np.log1p(pre_lines)]

    sense_cols = {}
    for d in args.senses:
        order = [l.strip() for l in open(os.path.join(d, "ids.txt"))]
        pos = {i: k for k, i in enumerate(order)}
        for f in sorted(os.listdir(d)):
            if not f.endswith(".json"):
                continue
            src = json.load(open(os.path.join(d, f)))["source"]
            m = np.fromfile(os.path.join(d, src["file"]), dtype="<f4")
            m = m.reshape(len(order), -1)
            if all(i in pos for i in ids):
                sense_cols[src["name"]] = m[[pos[i] for i in ids]].astype(float)
    for k, v in sense_cols.items():
        feats["sense: " + k] = v
    if args.trace:
        sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "code"))
        import trace_features as tf
        entries, replay, entry = tf.load(args.trace)
        got = [tf.blocks(entries[i], replay.get(i), entry.get(i)) for i in ids]
        for k in tf.NAMES:
            sense_cols[k] = np.array([g[k] for g in got], dtype=float)
            feats["sense: " + k] = sense_cols[k]
        report_replay = {"atoms_with_a_replay_record": sum(1 for i in ids if i in replay), "share_with_usable_captures": float(sense_cols["replay_kind"][:, 0].mean()),
                         "atoms_with_an_entry_record": sum(1 for i in ids if i in entry), "share_with_usable_entry_tests": float(sense_cols["entry_kind"][:, 0].mean())}
    if args.skip_wide:
        feats = {k: v for k, v in feats.items() if v.shape[1] <= 64}

    combos = {}
    if "sense: site_kind" in sense_cols and "sense: api_surface" in sense_cols:
        combos["admitted v2 panel (site_kind + api_surface)"] = np.c_[sense_cols["site_kind"], sense_cols["api_surface"]]
    allowed = [v for k, v in feats.items() if "[" not in k and v.shape[1] <= 64]
    combos["every allowed input above together"] = np.c_[tuple(allowed)]
    combos["every allowed input + sentinel count [bound]"] = np.c_[tuple(allowed) + (feats["tests failing when the function raises at entry: log count [bound for 'tests executing the function']"],)]
    combos["every allowed input + sentinel count + function identity [bound]"] = np.c_[combos["every allowed input + sentinel count [bound]"], loo]
    feats.update(combos)

    report = {"dataset": manifest["dataset"], "atoms": n, "groups": len(by_group), "folds": FOLDS, "targets": {}, "rows": []}
    for t, (tv, mask) in targets.items():
        b, prior = heldout_bits(None, np.asarray(tv)[mask], folds[mask])
        report["targets"][t] = {"atoms": int(mask.sum()), "prior_cross_entropy_bits": round(prior, 4)}
    for k, X in ({} if args.only_greedy else feats).items():
        row = {"input": k, "cols": int(X.shape[1])}
        for t, (tv, mask) in targets.items():
            b, _ = heldout_bits(X[mask], np.asarray(tv)[mask], folds[mask])
            row[t] = round(b, 4)
        report["rows"].append(row)
        print(json.dumps(row), flush=True)

    if args.trace:
        report["replay"] = report_replay
    if args.greedy:
        # What the screen does, in miniature: each step adds the sense with the largest held-out gain given those chosen.
        pool = {k: v for k, v in sense_cols.items() if v.shape[1] <= 64}
        chosen, have, base_bits, steps = [], None, 0.0, []
        gid = {g: k for k, g in enumerate(sorted(by_group))}
        group_index = np.array([gid[group[i]] for i in ids])
        prev_rows = np.zeros(n)
        for _ in range(args.greedy):
            best = None
            for k, v in pool.items():
                if k in chosen:
                    continue
                X = v if have is None else np.c_[have, v]
                b, _ = heldout_bits(X, y, folds)
                if best is None or b > best[1]:
                    best = (k, b, X)
            if best is None:
                break
            row = {"step": len(chosen) + 1, "sense": best[0], "joint_bits": round(best[1], 4), "gain_bits": round(best[1] - base_bits, 4)}
            for t, (tv, mask) in targets.items():
                row[t] = round(heldout_bits(best[2][mask], np.asarray(tv)[mask], folds[mask])[0], 4)
            now_rows, _ = heldout_rows(best[2], y, folds)
            row["power"] = power(now_rows - prev_rows, group_index, args.eval_groups)
            prev_rows = now_rows
            steps.append(row)
            print(json.dumps(row), flush=True)
            chosen.append(best[0])
            have, base_bits = best[2], best[1]
        report["greedy"] = steps
    # exec_diff coverage: on what share of atoms did the made-up inputs show anything?
    if "exec_diff" in sense_cols:
        e = sense_cols["exec_diff"]
        base_ok, same, imp_new, imp_base = e[:, 0], e[:, 1], e[:, 9], e[:, 10]
        any_diff = (same < 1.0) | (imp_new > 0)
        report["exec_diff_coverage"] = {
            "share_base_import_failed": round(float((imp_base > 0).mean()), 4),
            "share_no_base_call_returned": round(float((base_ok == 0).mean()), 4),
            "mean_share_of_calls_returning_on_base": round(float(base_ok.mean()), 4),
            "share_any_difference": round(float(any_diff.mean()), 4),
            "share_any_difference_among_failing_atoms": round(float(any_diff[~passed].mean()), 4),
            "share_any_difference_among_passing_atoms": round(float(any_diff[passed].mean()), 4),
        }
    report["post_patch_facts"] = {
        "mean_share_of_sentinel_tests_a_failing_mutant_fails": round(float(share[~passed].mean()), 4),
        "share_of_failing_mutants_failing_a_test_the_sentinel_does_not": round(float((outside[~passed] > 0).mean()), 4),
        "sentinel_failing_tests_quartiles": [float(q) for q in np.percentile(s_n, [25, 50, 75, 95])],
    }
    json.dump(report, open(args.out, "w"), indent=1)
    print(json.dumps({k: report[k] for k in report if k != "rows"}, indent=1))


if __name__ == "__main__":
    main()
