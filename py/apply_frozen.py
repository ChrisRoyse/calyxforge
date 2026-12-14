"""Apply frozen Track A encoders, unchanged, to another cohort (the decoy), writing one reading per encoder.

Nothing is trained and no label is read: each `.pt` in the source directory is loaded with `track_a.embed`
and applied one atom at a time to the target cohort's shadows. Only the encoders in the admitted panel are applied.
  python py/apply_frozen.py --encoders DIR --panel PANEL.json --data TARGET_DATA --out DIR
"""
import argparse
import json
import os
import subprocess
import sys

sys.path.insert(0, os.path.dirname(__file__))
from common import digest, read_shadows, sha256_file, write_reading
import track_a


def main():
    ap = argparse.ArgumentParser()
    for a in ("--encoders", "--panel", "--data", "--out"):
        ap.add_argument(a, required=True)
    ap.add_argument("--probe")
    a = ap.parse_args()
    rows = read_shadows(a.data)
    if a.probe:
        print(digest(track_a.embed(os.path.join(a.encoders, a.probe + ".pt"), rows[:64])))
        return
    names = json.load(open(a.panel))
    names = names.get("admitted", names.get("panel", names)) if isinstance(names, dict) else names
    names = [n if isinstance(n, str) else (n.get("name") or n["file"][:-len(".f32")]) for n in names]
    os.makedirs(a.out, exist_ok=True)
    with open(os.path.join(a.out, "ids.txt"), "w") as f:
        f.write("\n".join(r["id"] for r in rows) + "\n")
    for n in names:
        path = os.path.join(a.encoders, n + ".pt")
        arr = track_a.embed(path, rows)
        probe = subprocess.run([sys.executable, __file__, "--encoders", a.encoders, "--panel", a.panel, "--data", a.data, "--out", a.out, "--probe", n],
                               capture_output=True, text=True, check=True).stdout.strip()
        write_reading(a.out, n, arr, arm="learned", track="residual", signal_kind="learned_encoder", model_sha256=sha256_file(path),
                      determinism=(digest(arr), probe), extra={"applied_to": a.data, "frozen_from": a.encoders})
        print(n, arr.shape, "deterministic" if digest(arr) == probe else "NONDETERMINISTIC", flush=True)


if __name__ == "__main__":
    main()
