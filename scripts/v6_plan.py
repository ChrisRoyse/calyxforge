#!/usr/bin/env python3
"""ME-JEPA-Code.v6: what the drand value fixes, and nothing else.

  v6_plan.py <drand round> <drand randomness> <v5 cohort dir> [--write DIR]

Prints the held-out packages, the seal seed and the count of functions the seal will send to Sealed-Final.
With --write it also writes DIR/seal_seed.txt, DIR/held_out.txt and DIR/sealed_groups.txt (the functions
offered the sealed-only task). It reads function names only: no patch, no label.
"""
import hashlib
import json
import os
import sys

HELD_OUT_COUNT = 8
DATASET = "mejepa-code.v6"


def main():
    rnd, randomness, cohort = sys.argv[1:4]
    groups = sorted({json.loads(l)["group"] for l in open(os.path.join(cohort, "atoms.jsonl"))})
    packages = sorted({g.split("::")[0] for g in groups})
    base = f"{DATASET}|drand-default|{rnd}|{randomness}"
    # The held-out packages: the eight with the smallest hash of (base, package).
    held = sorted(sorted(packages, key=lambda p: hashlib.sha256(f"{base}|held-out|{p}".encode()).hexdigest())[:HELD_OUT_COUNT])
    seed = base + "|held-out=" + ",".join(held)

    def sealed(group):
        d = hashlib.sha256(b"autosense.split.v1\x1f" + seed.encode() + b"\x1f" + group.encode()).digest()
        return group.split("::")[0] in held or int.from_bytes(d[:8], "big") % 10_000 >= 8_000
    sealed_groups = [g for g in groups if sealed(g)]
    print(json.dumps({"seal_seed": seed, "held_out": held, "packages": len(packages), "functions": len(groups), "sealed_functions": len(sealed_groups),
                      "sealed_functions_in_held_out_packages": sum(g.split("::")[0] in held for g in sealed_groups)}, indent=1))
    if "--write" in sys.argv:
        out = sys.argv[sys.argv.index("--write") + 1]
        os.makedirs(out, exist_ok=True)
        open(os.path.join(out, "seal_seed.txt"), "w").write(seed + "\n")
        open(os.path.join(out, "held_out.txt"), "w").write(",".join(held) + "\n")
        open(os.path.join(out, "sealed_groups.txt"), "w").write("\n".join(sealed_groups) + "\n")


if __name__ == "__main__":
    main()
