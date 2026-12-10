"""ShadowBox.v1 design quantities, from the world's definition only.

Does not read any generated cohort. Part 1 enumerates Z_6^5 exactly and gives
the conditional bits each decoded constant adds about the 6-class outcome, for
every admission order. Part 2 draws fresh random worlds and gives the bits the
first j constants carry about trajectory identity among T trajectories.
"""
import itertools
import math
import random
import sys
from collections import Counter


def y_of(k):
    return 3 * ((k[0] + k[2]) % 2) + ((k[1] + k[3]) % 3)


def h_y_given(idx):
    """H(y | k[i] for i in idx) under the uniform law on Z_6^5, in bits."""
    joint = Counter()
    for k in itertools.product(range(6), repeat=5):
        joint[(tuple(k[i] for i in idx), y_of(k))] += 1
    marg = Counter()
    for (z, _), c in joint.items():
        marg[z] += c
    n = 6 ** 5
    return -sum(c / n * math.log2(c / marg[z]) for (z, _), c in joint.items())


def part1():
    print("H(y) =", round(h_y_given(()), 4))
    print("standalone I(y; k_j):", [round(h_y_given(()) - h_y_given((j,)), 4) for j in range(5)])
    best = Counter()
    for order in itertools.permutations(range(5)):
        gains = [h_y_given(order[:i]) - h_y_given(order[: i + 1]) for i in range(5)]
        best[sum(g >= 0.05 for g in gains)] += 1
        if order in [(0, 2, 1, 3, 4), (0, 1, 2, 3, 4)]:
            print("order", [f"k{j + 1}" for j in order], "conditional gains", [round(g, 4) for g in gains])
    print("orders by number of constants with conditional gain >= 0.05 bits:", dict(best))


def part2(trajectories, worlds, seed):
    rng = random.Random(seed)
    acc = [0.0] * 6
    for _ in range(worlds):
        ks = [tuple(rng.randrange(6) for _ in range(5)) for _ in range(trajectories)]
        for j in range(6):
            mult = Counter(k[:j] for k in ks)
            acc[j] += math.log2(trajectories) - sum(c / trajectories * math.log2(c) for c in mult.values())
    carried = [a / worlds for a in acc]
    print(f"identity among {trajectories} trajectories, H = {math.log2(trajectories):.4f} bits, mean over {worlds} worlds")
    print("bits carried by first j constants:", [round(c, 4) for c in carried])
    print("conditional gain of the j-th constant:", [round(carried[j] - carried[j - 1], 4) for j in range(1, 6)])


if __name__ == "__main__":
    part1()
    for t in (1200, 249, 262):
        part2(t, 200, 12345)
