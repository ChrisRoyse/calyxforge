"""Refuses a replay with holes in it.

A patch with captures but no replay record means its container timed out or
died: a hole in the reading, not a value of it. code/make_trace.py writes such
rows with "no_record": true; this check stops the pipeline when any exist.
Kept outside code/ so that the trace senses' tool hash is not changed by it.

usage: python scripts/check_replay.py <trace dir>
"""
import collections
import json
import os
import sys

bad_total = 0
for name in ("replay.jsonl", "entry_replay.jsonl"):
    path = os.path.join(sys.argv[1], name)
    bad = collections.Counter(r["group"] for r in map(json.loads, open(path)) if r["no_record"])
    print(json.dumps({"file": path, "rows_without_record": sum(bad.values()), "functions": len(bad)}))
    if bad:
        print(f"first: {next(iter(bad))}; remove those rows and rerun the stage", file=sys.stderr)
    bad_total += sum(bad.values())
sys.exit(1 if bad_total else 0)
