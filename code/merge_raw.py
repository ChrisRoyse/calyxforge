"""Merge the raw record of an extension oracle run into a new directory with
the main run's. Nothing is judged here and neither input is modified.
Refuses if the two runs used different images, if the extension's mutant list
is not a superset of the main one, or if any (id, repeat) was run in both."""
import argparse
import collections
import json
import os
import shutil
import sys


def rows(path):
    return [json.loads(l) for l in open(path) if l.strip()]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--main", required=True)
    ap.add_argument("--ext", required=True)
    ap.add_argument("--out", required=True)
    a = ap.parse_args()
    img = [json.load(open(os.path.join(d, "image.json"))) for d in (a.main, a.ext)]
    if img[0]["image_id"] != img[1]["image_id"]:
        sys.exit("the two runs used different images")
    main_m, ext_m = rows(os.path.join(a.main, "mutants.jsonl")), rows(os.path.join(a.ext, "mutants.jsonl"))
    # Ids can repeat (a group that names two functions); the audit judges that. Here the main
    # list must simply be contained, record for record, in the extension list.
    ext_by = {m["id"] for m in ext_m}
    count = lambda ms: collections.Counter(json.dumps(m, sort_keys=True) for m in ms)
    missing = count(main_m) - count(ext_m)
    if missing:
        sys.exit(f"{sum(missing.values())} mutant records of the main run are absent from or differ in the extension list")
    main_r, ext_r = rows(os.path.join(a.main, "oracle_runs.jsonl")), rows(os.path.join(a.ext, "oracle_runs.jsonl"))
    key = lambda r: (r["id"], r["repeat"])
    both = {key(r) for r in main_r} & {key(r) for r in ext_r}
    if both:
        sys.exit(f"{len(both)} runs appear in both records, e.g. {sorted(both)[0]}")
    unknown = [r["id"] for r in main_r + ext_r if r["id"] not in ext_by]
    if unknown:
        sys.exit(f"{len(unknown)} runs name an id that is in no mutant list, e.g. {unknown[0]}")
    if rows(os.path.join(a.main, "base_runs.jsonl")) != rows(os.path.join(a.ext, "base_runs.jsonl")):
        sys.exit("the two runs do not share the same base-suite record")
    os.makedirs(a.out)
    for f in ("image.json", "base_runs.jsonl"):
        shutil.copy(os.path.join(a.main, f), os.path.join(a.out, f))
    shutil.copy(os.path.join(a.ext, "mutants.jsonl"), os.path.join(a.out, "mutants.jsonl"))
    with open(os.path.join(a.out, "oracle_runs.jsonl"), "w") as out:
        for d in (a.main, a.ext):
            with open(os.path.join(d, "oracle_runs.jsonl")) as f:
                for line in f:
                    if line.strip():
                        out.write(line if line.endswith("\n") else line + "\n")
    print(json.dumps({"status": "merged", "mutants": len(ext_m), "runs_main": len(main_r), "runs_ext": len(ext_r), "image_id": img[0]["image_id"]}))


if __name__ == "__main__":
    main()
