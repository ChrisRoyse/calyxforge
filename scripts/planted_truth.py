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


def planted_bits_prior(prior, d, draws, seed):
    """The same control when the alternatives are not equally likely:
    I = H(prior) + E[log2 posterior(true)], posterior proportional to prior_j * exp(d * z_j)."""
    rng = random.Random(seed)
    n = len(prior)
    logp = [math.log(p) for p in prior]
    cum, acc = [], 0.0
    for p in prior:
        acc += p
        cum.append(acc)
    total = 0.0
    for _ in range(draws):
        u = rng.random()
        c = next((i for i, v in enumerate(cum) if u <= v), n - 1)
        z = [rng.gauss(0.0, 1.0) for _ in range(n)]
        z[c] += d
        s = [logp[j] + d * z[j] for j in range(n)]
        top = max(s)
        total += s[c] - top - math.log(sum(math.exp(v - top) for v in s))
    entropy = -sum(p * math.log2(p) for p in prior)
    return entropy + total / draws / math.log(2)


if __name__ == "__main__":
    out = {}
    if sys.argv[1] == "--prior":
        prior = [float(v) for v in sys.argv[2].split(",")]
        prior = [p / sum(prior) for p in prior]
        draws = int(sys.argv[3]) if len(sys.argv) > 3 else 200_000
        out = {"alternatives": len(prior), "draws": draws, "prior": prior}
        for label, d in (("weak", 0.5), ("strong", 2.0)):
            out[f"{label}_bits"] = round(planted_bits_prior(prior, d, draws, 7), 4)
        print(json.dumps(out))
        sys.exit(0)
    n = int(sys.argv[1])
    draws = int(sys.argv[2]) if len(sys.argv) > 2 else 200_000
    out = {"alternatives": n, "draws": draws}
    for label, d in (("weak", 0.5), ("strong", 2.0)):
        out[f"{label}_bits"] = round(planted_bits(n, d, draws, 7), 4)
        out[f"{label}_divergence_bits"] = round(d * d / (2 * math.log(2)), 4)
    print(json.dumps(out))
