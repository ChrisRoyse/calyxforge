"""Standalone information of a planted control, in bits.

The control is a score vector z over n alternatives with z[true] ~ N(d, 1) and
every other coordinate ~ N(0, 1). The exact posterior is softmax(d * z), so
I = log2 n + E[log2 softmax(d * z)[true]], by Monte Carlo. The paper's
closed form d^2 / (2 ln 2) is the n -> infinity divergence, printed beside it.
Standard library only.
"""
import json
import math
import random
import sys


def planted_bits(n, d, draws, seed):
    rng = random.Random(seed)
    acc = 0.0
    for _ in range(draws):
        z = [rng.gauss(0.0, 1.0) for _ in range(n)]
        z[0] += d
        top = max(z) * d if d > 0 else 0.0
        acc += d * z[0] - top - math.log(sum(math.exp(d * v - top) for v in z))
    return math.log2(n) + acc / draws / math.log(2)


if __name__ == "__main__":
    n = int(sys.argv[1])
    draws = int(sys.argv[2]) if len(sys.argv) > 2 else 200_000
    out = {"alternatives": n, "draws": draws}
    for label, d in (("weak", 0.5), ("strong", 2.0)):
        out[f"{label}_bits"] = round(planted_bits(n, d, draws, 7), 4)
        out[f"{label}_divergence_bits"] = round(d * d / (2 * math.log(2)), 4)
    print(json.dumps(out))
