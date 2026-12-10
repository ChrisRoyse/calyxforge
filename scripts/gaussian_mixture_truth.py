"""Exact I(X;Y) in bits for Y uniform on `classes` and X | Y=c ~ N(sep*(c-mid), 1).

Numerical integration with the standard library only. Independent of the Rust
estimators it is used to judge.
"""
import math
import sys


def truth_bits(classes: int, sep: float, lo: float = -40.0, hi: float = 40.0, steps: int = 400_000) -> float:
    mid = (classes - 1) / 2.0
    means = [sep * (c - mid) for c in range(classes)]
    h = (hi - lo) / steps
    total = 0.0
    for i in range(steps + 1):
        x = lo + i * h
        dens = [math.exp(-0.5 * (x - m) ** 2) / math.sqrt(2 * math.pi) for m in means]
        mix = sum(dens) / classes
        if mix <= 0.0:
            continue
        term = sum(d * math.log2(d / mix) for d in dens if d > 0.0) / classes
        total += term * (0.5 if i in (0, steps) else 1.0)
    return total * h


if __name__ == "__main__":
    classes, sep = int(sys.argv[1]), float(sys.argv[2])
    print(f"{truth_bits(classes, sep):.6f}")
