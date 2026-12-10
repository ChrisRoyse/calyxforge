"""Independent reference for `autosense::split::assign`. Standard library only."""
import hashlib
import sys


def assign(seed: str, group: str) -> str:
    d = hashlib.sha256(b"autosense.split.v1\x1f" + seed.encode() + b"\x1f" + group.encode()).digest()
    v = int.from_bytes(d[:8], "big") % 10000
    if v < 4000:
        return "design-train"
    if v < 6000:
        return "design-select"
    if v < 8000:
        return "eval-certify"
    return "sealed-final"


if __name__ == "__main__":
    for pair in sys.argv[1:]:
        seed, group = pair.split(",", 1)
        print(seed, group, assign(seed, group))
