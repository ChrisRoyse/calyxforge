"""Exact conditional information for the cases in known_truth_cases.json.

Y is uniform on the classes. Each reading coordinate is N(mean[class], 1),
independent given Y. I(R;Y) = log2 C + E[log2 p(y | r)] from the exact class
posterior, by Monte Carlo. I(X;Y|Z) = I(X,Z;Y) - I(Z;Y), both terms on the same
draws. Standard library only; shares no code with the Rust estimator.
"""
import json
import math
import random
import sys


def info_bits(rows_means, classes, draws, rng):
    """rows_means: list of coordinates, each a list of per-class means."""
    acc = 0.0
    for i in range(draws):
        y = i % classes
        r = [m[y] + rng.gauss(0.0, 1.0) for m in rows_means]
        ll = [-0.5 * sum((v - m[c]) ** 2 for v, m in zip(r, rows_means)) for c in range(classes)]
        top = max(ll)
        acc += ll[y] - top - math.log(sum(math.exp(v - top) for v in ll))
    return math.log2(classes) + acc / draws / math.log(2)


def main(path, draws):
    spec = json.load(open(path))
    classes = spec["classes"]
    out = {}
    for case in spec["cases"]:
        panel = case["panel"]
        cand = case["candidate"]
        if cand == "copy":
            out[case["name"]] = {"panel_bits": round(info_bits(panel, classes, draws, random.Random(1)), 4), "true_gain_bits": 0.0}
            continue
        # Same seed for both terms: common random numbers on the shared coordinates.
        z = info_bits(panel, classes, draws, random.Random(1)) if panel else 0.0
        zx = info_bits(panel + cand, classes, draws, random.Random(1))
        zero = all(v == 0 for row in cand for v in row)
        out[case["name"]] = {"panel_bits": round(z, 4), "true_gain_bits": 0.0 if zero else round(zx - z, 4)}
    print(json.dumps(out, indent=1))


if __name__ == "__main__":
    main(sys.argv[1], int(sys.argv[2]) if len(sys.argv) > 2 else 200_000)
