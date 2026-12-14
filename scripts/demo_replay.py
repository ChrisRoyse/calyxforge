#!/usr/bin/env python3
"""Three-column replay of the ME-JEPA-Code.v5 sealed test.

Reads the files the sealed run left behind, checks that they join and that the
recorded figures can be recomputed from them, and writes one self-contained
HTML page (data inlined, no network) plus a JSON of the scoreboard totals.

Nothing is rerun: no model, no panel, no test suite. Any figure this script
adds beyond the sealed verdict is post-hoc and is labelled so on the page.

  python3 scripts/demo_replay.py --run var/run/mejepa-code.v5 \
      --data var/data/mejepa-code.v5 --out var/demo

Row order is by id. The seal-seeded reading order of the betting test is not
stored in the row file, so it is not used.
"""
import argparse
import difflib
import hashlib
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
# Figures recorded in docs/report_v5.md. The script stops if the files do not give them back.
RECORDED = {"rows": 3403, "served": 1664, "wrong_served": 17, "coverage": 0.489, "risk": 0.0102,
            "served_majority": 0.984, "arm3a_ydiag_accuracy": 0.626, "arm1_accuracy": 0.103,
            "arm1_ece": 0.772, "arm1_coverage": 0.981}
MODEL_SAW = 900  # characters of the diff Arm 1 was shown (code/arm1_code.py)
DIFF_KEPT = 4000  # characters of the diff the page keeps


def jsonl(path):
    with open(path, encoding="utf-8") as f:
        return [json.loads(line) for line in f if line.strip()]


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def patch(atom):
    """The diff as code/wake_code.py builds it for Arm 1, before its 900-character cut."""
    lines = difflib.unified_diff(atom["pre"].split("\n"), atom["post"].split("\n"), lineterm="", n=2)
    return "\n".join(l for l in lines if not l.startswith(("---", "+++")))


def ece(conf, ok):
    """Ten equal-width bins, as crates/autosense-pipeline/src/sealed_test.rs computes it."""
    bins = [[0.0, 0.0] for _ in range(10)]
    for c, o in zip(conf, ok):
        b = bins[min(int(c * 10.0), 9)]
        b[0] += c
        b[1] += float(o)
    return sum(abs(b[0] - b[1]) for b in bins) / len(conf)


class Checks:
    def __init__(self):
        self.rows = []

    def same(self, name, got, want, tol=0.0):
        ok = abs(got - want) <= tol if isinstance(got, (int, float)) and isinstance(want, (int, float)) else got == want
        self.rows.append({"check": name, "got": got, "want": want, "ok": bool(ok)})

    def recorded(self, name, got, key):
        """Agreement with a figure as the report printed it: same value at the printed precision."""
        want = RECORDED[key]
        digits = len(str(want).split(".")[1]) if isinstance(want, float) else 0
        self.rows.append({"check": name, "got": got, "want": want, "ok": round(got, digits) == want})

    def failed(self):
        return [r for r in self.rows if not r["ok"]]


def region(rows, name):
    """Post-hoc counts for one set of rows: how the model alone and the panel did on them."""
    n = len(rows)
    answered = [r for r in rows if r["l"] is not None]
    said_pass = [r for r in answered if r["l"] == 0]
    right = [r for r in answered if (r["l"] == 0) == (r["y"] == 1)]
    conf = [r["c"] for r in answered if r["c"] is not None]
    wrong_conf = [r["c"] for r in answered if r["c"] is not None and (r["l"] == 0) != (r["y"] == 1)]
    passes = sum(r["y"] for r in rows)
    panel_right = sum((r["p"] >= 0.5) == (r["y"] == 1) for r in rows)
    return {"region": name, "rows": n, "truth_pass": passes, "truth_fail": n - passes,
            "constant_guess_accuracy": max(passes, n - passes) / n,
            "panel_right": panel_right, "panel_accuracy": panel_right / n,
            "model_answered": len(answered), "model_no_answer": n - len(answered),
            "model_said_pass": len(said_pass), "model_said_pass_and_passed": sum(r["y"] for r in said_pass),
            "model_right": len(right), "model_wrong": len(answered) - len(right),
            "model_accuracy_all_rows": len(right) / n,
            "model_accuracy_answered": len(right) / max(len(answered), 1),
            "model_13way_right": sum(r["l"] == r["yd"] for r in rows),
            "model_13way_accuracy": sum(r["l"] == r["yd"] for r in rows) / n,
            "model_mean_stated_confidence": sum(conf) / max(len(conf), 1),
            "model_mean_stated_confidence_when_wrong": sum(wrong_conf) / len(wrong_conf) if wrong_conf else None}


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--run", required=True, help="the run directory, holding sealed/")
    ap.add_argument("--data", required=True, help="the cohort directory, holding manifest.json")
    ap.add_argument("--out", required=True, help="directory for replay.html and replay_totals.json")
    ap.add_argument("--arm", default="arm3a")
    args = ap.parse_args()
    sealed = os.path.join(args.run, "sealed")
    rows_path = os.path.join(sealed, f"selective_{args.arm}_rows.jsonl")

    verdict = json.load(open(os.path.join(sealed, "sealed_verdict.json"), encoding="utf-8"))
    manifest = json.load(open(os.path.join(args.data, "manifest.json"), encoding="utf-8"))
    arm = next(a for a in verdict["arms"] if a["arm"] == args.arm)
    arm1 = next(a for a in verdict["arms"] if a["arm"] == "arm1")
    sel = arm["selective"]
    threshold, positive, classes = sel["threshold"], manifest["y_bin_positive_class"], manifest["classes"]

    panel = jsonl(rows_path)
    model = {r["id"]: r for r in jsonl(os.path.join(sealed, "arm1_predictions.jsonl"))}
    queries = [r["id"] for r in jsonl(os.path.join(sealed, "sealed_queries.jsonl"))]
    ids = {r["id"] for r in panel}
    anchors = {a["id"]: a for a in jsonl(os.path.join(args.data, "anchors.jsonl")) if a["id"] in ids}
    code = {a["id"]: a for a in jsonl(os.path.join(args.data, "code_atoms.jsonl")) if a["id"] in ids}

    ck = Checks()
    ck.same("row file sha256 equals the one in the sealed verdict", sha256(rows_path), sel["rows_jsonl_sha256"])
    for name in ("anchors.jsonl", "code_atoms.jsonl"):
        ck.same(f"{name} sha256 equals the cohort manifest", sha256(os.path.join(args.data, name)), manifest["sha256"][name])
    ck.same("verdict is the sealed split, consumed", (verdict["split"], verdict["sealed_consumed"]), ("sealed-final", True))
    ck.same("panel rows have unique ids", len(ids), len(panel))
    ck.same("ids joined across panel rows, model answers, queries, labels and code",
            len(ids & set(model) & set(queries) & set(anchors) & set(code)), len(panel))
    ck.same("no id in the model answers or queries is missing from the panel rows", (len(model), len(set(queries))), (len(panel), len(panel)))
    if ck.failed():
        return report(ck, None, args)

    out = []
    for r in sorted(panel, key=lambda r: r["id"]):
        a, c, m = anchors[r["id"]], code[r["id"]], model[r["id"]]
        d = patch(c)
        out.append({"i": r["id"], "g": [c["package"], c["module"], c["qualname"]], "p": r["p"], "y": r["y_bin"], "yd": a["y"],
                    "t": a["item"].split("|", 1)[1] if "|" in a["item"] else "", "l": m["label"], "c": m["confidence"],
                    "d": d[:DIFF_KEPT], "dn": len(d), "r": m["raw"], "group": r["group"]})
    ck.same("y_bin = 1 exactly where the 13-way label is the manifest's positive class", sum(r["y"] == int(r["yd"] == positive) for r in out), len(out))
    ck.same("the manifest's positive class is 'pass'", classes[positive], "pass")
    ck.same("the row's function equals package::module::qualname of its code", sum(r["group"] == "::".join(r["g"]) for r in out), len(out))

    served = [r for r in out if max(r["p"], 1.0 - r["p"]) >= threshold]
    refused = [r for r in out if max(r["p"], 1.0 - r["p"]) < threshold]
    wrong = [r for r in served if (r["p"] >= 0.5) != (r["y"] == 1)]
    s, f, a = region(served, "answered by the panel"), region(refused, "refused by the panel"), region(out, "all sealed rows")
    with_conf = [r for r in out if r["l"] is not None and r["c"] is not None]
    m_ece = ece([min(max(r["c"], 0.0), 1.0) for r in with_conf], [r["l"] == r["yd"] for r in with_conf])

    ck.same("rows", len(out), verdict["rows"])
    ck.same("served rows equal the verdict", len(served), sel["served"])
    ck.same("refused rows equal the verdict", len(refused), sel["refused"])
    ck.same("served coverage equals the verdict", len(served) / len(out), sel["coverage"], 1e-12)
    ck.same("risk among served equals the verdict", len(wrong) / len(served), sel["risk_served"]["mean"], 1e-12)
    # Not compared: the verdict's "binary" block reads the pass column of the 13-way posterior (sealed_test.rs,
    # binary_readout), while these rows come from the tier's own two-class fit (selective_tier.rs, binary_scores).
    # They are different predictors, so their all-row accuracies differ (0.853 against 0.860 on v5).
    ck.same("served-region accuracy equals the verdict", s["panel_accuracy"], sel["served_region_bits"]["accuracy"]["mean"], 1e-12)
    ck.same("Arm 1 13-way accuracy equals the verdict", a["model_13way_accuracy"], arm1["accuracy"]["mean"], 1e-12)
    ck.same("Arm 1 coverage equals the verdict", a["model_answered"] / len(out), arm1["coverage"], 1e-12)
    ck.same("Arm 1 calibration error equals the verdict", m_ece, arm1["ece"], 1e-9)
    ck.recorded("report: rows", len(out), "rows")
    ck.recorded("report: served", len(served), "served")
    ck.recorded("report: wrong among served", len(wrong), "wrong_served")
    ck.recorded("report: coverage", len(served) / len(out), "coverage")
    ck.recorded("report: risk", len(wrong) / len(served), "risk")
    ck.recorded("report: constant-guess accuracy in the served region", s["constant_guess_accuracy"], "served_majority")
    ck.recorded("report: Arm 1 13-way accuracy", a["model_13way_accuracy"], "arm1_accuracy")
    ck.recorded("report: Arm 1 calibration error", m_ece, "arm1_ece")
    ck.recorded("report: Arm 1 coverage", a["model_answered"] / len(out), "arm1_coverage")
    # The panel's 13-way answers per row were not written by the sealed run, so this one is read, not recomputed.
    ck.recorded("report: arm3a 13-way accuracy (read from the verdict; per-row answers not on disk)", arm["accuracy"]["mean"], "arm3a_ydiag_accuracy")

    totals = {"dataset": verdict["dataset"], "arm": args.arm, "split": verdict["split"], "merkle_root": verdict["merkle_root"],
              "threshold": threshold, "row_order": "by id", "classes": len(classes), "packages_in_manifest": len(manifest["packages"]),
              "packages_in_sealed_rows": len({r["g"][0] for r in out}), "functions_in_sealed_rows": len({r["group"] for r in out}),
              "criteria": sel["criteria"], "risk_upper": sel["risk_served"]["upper"], "betting_p": sel["finite_sample_check"]["p_value"],
              "verified": sel["verified"], "refusal_code": sel["refusal_for_unserved"]["code"],
              "arm3a_13way_accuracy_from_verdict": arm["accuracy"]["mean"], "arm1_ece": m_ece,
              "regions": [s, f, a], "checks": ck.rows,
              "post_hoc": "every figure under 'regions' about the model alone was computed for this page from opened sealed files; it confirms nothing"}
    return report(ck, (out, totals, classes), args)


def report(ck, built, args):
    for r in ck.rows:
        print(("ok    " if r["ok"] else "FAIL  ") + r["check"] + f": got {r['got']!r}, want {r['want']!r}")
    if ck.failed() or built is None:
        print(f"STOP: {len(ck.failed())} check(s) failed; no page written", file=sys.stderr)
        return 1
    rows, totals, classes = built
    for r in rows:
        del r["group"]
    os.makedirs(args.out, exist_ok=True)
    data = json.dumps({"rows": rows, "totals": totals, "classes": classes, "model_saw": MODEL_SAW},
                      ensure_ascii=False, separators=(",", ":")).replace("<", "\\u003c")
    page = open(os.path.join(HERE, "demo_replay.html"), encoding="utf-8").read()
    if page.count("__DATA__") != 1:
        raise SystemExit("the template must hold exactly one __DATA__ marker")
    html_path, json_path = os.path.join(args.out, "replay.html"), os.path.join(args.out, "replay_totals.json")
    with open(html_path, "w", encoding="utf-8", newline="\n") as fh:
        fh.write(page.replace("__DATA__", data))
    with open(json_path, "w", encoding="utf-8", newline="\n") as fh:
        json.dump(totals, fh, indent=1, sort_keys=True)
        fh.write("\n")
    print(json.dumps({"status": "written", "html": html_path, "html_bytes": os.path.getsize(html_path), "html_sha256": sha256(html_path),
                      "totals": json_path, "checks": len(ck.rows), "rows": len(rows)}))
    return 0


if __name__ == "__main__":
    sys.exit(main())
