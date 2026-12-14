"""Builds the ME-JEPA-Code.v2 cohort from the raw oracle record and its audit.

Only atoms the audit calls valid are kept. Labels come from the first repeat
(the audit has already required all repeats to agree).

Y_diag, the sufficiency anchor: "pass", or failure archetype x how many tests
fail (1, 2-5, 6+). A class holding under MIN_SHARE of the atoms is pooled
into its archetype, and an archetype still under it into "other_failure".
The class list is fixed here from all valid atoms: it defines the label
space, it fits nothing.

Identity anchor: the atom's `item` is its function plus the first failing
test (or PASS), so "which test does this patch break" is what a sense must
help retrieve.
"""
import argparse
import collections
import hashlib
import json
import math
import os

ARCHETYPE = {
    "AssertionError": "assertion_mismatch",
    "TypeError": "type_attr_error", "AttributeError": "type_attr_error", "NameError": "type_attr_error", "UnboundLocalError": "type_attr_error",
    "KeyError": "key_index_error", "IndexError": "key_index_error", "LookupError": "key_index_error",
    "Timeout": "timeout_regression", "RecursionError": "timeout_regression",
}
ORDER = ["assertion_mismatch", "type_attr_error", "key_index_error", "boundary_exception", "timeout_regression"]
MIN_SHARE = 0.015


def diagnose(run):
    if run["exit"] == 0:
        return "pass", None
    kinds = [ARCHETYPE.get(f[1], "boundary_exception") for f in run["failures"]] + [ARCHETYPE.get(c[1], "boundary_exception") for c in run["collect_errors"]]
    if run["suite_timeout"]:
        return "timeout_regression", "6+"
    if not kinds:
        return "boundary_exception", "6+"
    count = collections.Counter(kinds)
    top = max(ORDER, key=lambda a: (count[a], -ORDER.index(a)))
    n = len(run["failures"]) + (6 if run["collect_errors"] else 0)
    return top, "1" if n == 1 else "2-5" if n <= 5 else "6+"


def sha(path):
    return hashlib.sha256(open(path, "rb").read()).hexdigest()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--raw", required=True)
    ap.add_argument("--audits", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--dataset", default="mejepa-code.v2")
    ap.add_argument("--only", nargs="*", default=None, help="keep these packages only")
    ap.add_argument("--exclude", nargs="*", default=[], help="drop these packages (held out for a rehearsal cohort)")
    ap.add_argument("--max-per-function", type=int, default=0, help="keep at most this many rows per function (0: no cap)")
    ap.add_argument("--sealed-only-tasks", nargs="*", default=[], help="patches of these operators are kept only for functions the seal sends to Sealed-Final")
    ap.add_argument("--seal-seed", help="the seed seal-splits will be given (needed with --sealed-only-tasks)")
    ap.add_argument("--held-out", nargs="*", default=[], help="packages whose every function is sealed (seal-splits --held-out)")
    args = ap.parse_args()
    valid = {a["id"] for a in map(json.loads, open(args.audits)) if a["oracle_valid"]}
    image = json.load(open(os.path.join(args.raw, "image.json")))
    first = {}
    for line in open(os.path.join(args.raw, "oracle_runs.jsonl")):
        r = json.loads(line)
        if r["kind"] == "mutant" and r["repeat"] == 0 and r["id"] in valid:
            first[r["id"]] = r
    rows = []
    for line in open(os.path.join(args.raw, "mutants.jsonl")):
        m = json.loads(line)
        if m["id"] in first and m["package"] not in args.exclude and (args.only is None or m["package"] in args.only):
            arch, bucket = diagnose(first[m["id"]])
            fails = sorted(f[0] for f in first[m["id"]]["failures"])
            rows.append({"m": m, "arch": arch, "bucket": bucket, "item": m["group"] + "|" + (fails[0] if fails else "PASS" if arch == "pass" else "NO_TEST_REACHED")})
    rows.sort(key=lambda r: r["m"]["id"])
    dropped_unsealed = 0
    if args.sealed_only_tasks:
        # autosense::split::assign, restated: the split is a public function of the seed and the function's name, so this reads no row.
        def sealed(group):
            d = hashlib.sha256(b"autosense.split.v1\x1f" + args.seal_seed.encode() + b"\x1f" + group.encode()).digest()
            return group.split("::")[0] in args.held_out or int.from_bytes(d[:8], "big") % 10_000 >= 8_000
        before = len(rows)
        rows = [r for r in rows if r["m"]["operator"] not in args.sealed_only_tasks or sealed(r["m"]["group"])]
        dropped_unsealed = before - len(rows)
    # At most MAX_PER_FUNCTION rows per function, the first by id: the D22 calibration needs a bound on rows per function fixed before any label is read.
    kept, per = [], collections.Counter()
    for r in rows:
        if args.max_per_function and per[r["m"]["group"]] >= args.max_per_function:
            continue
        per[r["m"]["group"]] += 1
        kept.append(r)
    dropped_cap = len(rows) - len(kept)
    rows = kept
    n = len(rows)
    name = lambda r: "pass" if r["arch"] == "pass" else f"{r['arch']}/{r['bucket']}"
    counts = collections.Counter(name(r) for r in rows)
    def pooled(r):
        c = name(r)
        if c == "pass" or counts[c] >= MIN_SHARE * n:
            return c
        return r["arch"]
    counts2 = collections.Counter(pooled(r) for r in rows)
    def final(r):
        c = pooled(r)
        return c if c == "pass" or counts2[c] >= MIN_SHARE * n else "other_failure"
    labels = collections.Counter(final(r) for r in rows)
    classes = ["pass"] + sorted(c for c in labels if c != "pass")
    index = {c: i for i, c in enumerate(classes)}
    os.makedirs(args.out, exist_ok=True)
    source = f"docker-oracle:{image['image_id']}"
    with open(os.path.join(args.out, "atoms.jsonl"), "w") as fa, open(os.path.join(args.out, "anchors.jsonl"), "w") as fy, \
            open(os.path.join(args.out, "shadows.jsonl"), "w") as fs, open(os.path.join(args.out, "code_atoms.jsonl"), "w") as fc:
        for r in rows:
            m = r["m"]
            fa.write(json.dumps({"id": m["id"], "group": m["group"], "oracle": "docker"}) + "\n")
            fy.write(json.dumps({"id": m["id"], "y": index[final(r)], "source": source, "confidence": 1.0, "item": r["item"]}) + "\n")
            # The assay pipeline's record type; the code domain's inputs are in code_atoms.jsonl.
            # Its text binds the record's content address to the patch bytes.
            patch_sha = hashlib.sha256((m["pre"] + "\x1f" + m["post"]).encode()).hexdigest()
            fs.write(json.dumps({"id": m["id"], "table": [0.0] * 8, "text": m["group"] + " " + patch_sha, "graph": [0] * 4}) + "\n")
            # What a sense may read: the codebase location and the patch. Not the operator name, not any test.
            fc.write(json.dumps({"id": m["id"], "package": m["package"], "module": m["module"], "qualname": m["qualname"], "pre": m["pre"], "post": m["post"]}) + "\n")
    h = lambda cs: -sum(v / n * math.log2(v / n) for v in cs.values() if v)
    groups = collections.Counter(r["m"]["group"] for r in rows)
    info = {
        "dataset": args.dataset, "atoms": n, "groups": len(groups), "items": len({r["item"] for r in rows}), "packages": sorted({r["m"]["package"] for r in rows}),
        "image_id": image["image_id"], "classes": classes, "class_counts": {c: labels[c] for c in classes}, "y_diag_entropy_bits": round(h(labels), 4),
        "y_bin_positive_class": 0, "y_bin_pass_share": round(labels["pass"] / n, 4),
        "y_bin_entropy_bits": round(h({"p": labels["pass"], "f": n - labels["pass"]}), 4), "raw_class_counts": dict(sorted(counts.items())), "min_share": MIN_SHARE, "packages_only": args.only, "packages_excluded": args.exclude, "max_per_function": args.max_per_function, "dropped_by_function_cap": dropped_cap, "sealed_only_tasks": args.sealed_only_tasks, "held_out": sorted(args.held_out), "dropped_outside_sealed": dropped_unsealed,
        "sha256": {f: sha(os.path.join(args.out, f)) for f in ("atoms.jsonl", "anchors.jsonl", "shadows.jsonl", "code_atoms.jsonl")},
    }
    json.dump(info, open(os.path.join(args.out, "manifest.json"), "w"), indent=1, sort_keys=True)
    print(json.dumps(info))


if __name__ == "__main__":
    main()
