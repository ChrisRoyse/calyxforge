"""Independent check of a ShadowBox.v1 cohort. Standard library only.

Reads shadows and truth separately. Recomputes k1..k5 and y from the shadows
with its own decoder, compares with the truth file, and measures plug-in
mutual information (bits) between every single observable and y, and between
every single observable and each k. A healthy cohort decodes exactly and shows
single-observable information near the plug-in null bias.
"""
import json
import math
import sys
from collections import Counter

WORDS_A = [["valve", "gate", "shutter"], ["rotor", "spindle", "impeller"], ["sensor", "probe", "gauge"],
           ["relay", "switch", "breaker"], ["pump", "compressor", "blower"], ["filter", "screen", "strainer"]]
WORDS_B = [["amber", "ochre", "saffron"], ["cobalt", "azure", "indigo"], ["crimson", "scarlet", "vermilion"],
           ["emerald", "jade", "viridian"], ["ivory", "pearl", "alabaster"], ["slate", "graphite", "charcoal"]]
GA = {w: g for g, ws in enumerate(WORDS_A) for w in ws}
GB = {w: g for g, ws in enumerate(WORDS_B) for w in ws}


def group_of(text, table):
    hits = [g for w, g in table.items() if w in text.replace(".", " ").replace(";", " ").replace(",", " ").split()]
    assert len(hits) == 1, (text, hits)
    return hits[0]


def mi_bits(xs, ys):
    n = len(xs)
    cx, cy, cxy = Counter(xs), Counter(ys), Counter(zip(xs, ys))
    return sum(c / n * math.log2(c * n / (cx[x] * cy[y])) for (x, y), c in cxy.items())


def main(root):
    shadows = [json.loads(l) for l in open(f"{root}/shadows.jsonl")]
    truth = {t["id"]: t for t in (json.loads(l) for l in open(f"{root}/truth/truth.jsonl"))}
    bad = 0
    obs = {name: [] for name in ["a0", "a1", "a2", "a3", "a4", "n5", "n6", "n7", "deg", "cyc", "tri", "gn", "wordA", "wordB"]}
    ys, ks = [], [[] for _ in range(5)]
    for s in shadows:
        a = [round(v) % 6 for v in s["table"]]
        deg, cyc, tri, gn = s["graph"]
        ga, gb = group_of(s["text"], GA), group_of(s["text"], GB)
        k = [(a[0] + deg) % 2, (a[1] + cyc) % 3, (ga + a[2]) % 2, (gb + tri) % 3, (a[3] - a[4]) % 6]
        y = 3 * ((k[0] + k[2]) % 2) + ((k[1] + k[3]) % 3)
        t = truth[s["id"]]
        bad += (k != t["k"]) or (y != t["y"])
        for name, v in zip(obs, a + [deg, cyc, tri, gn, ga, gb]):
            obs[name].append(v)
        ys.append(t["y"])
        for j in range(5):
            ks[j].append(t["k"][j])
    n = len(shadows)
    null_bias = 25 / (2 * n * math.log(2))
    worst_y = max((mi_bits(v, ys), name) for name, v in obs.items())
    worst_k = max((mi_bits(v, ks[j]), f"{name}->k{j + 1}") for name, v in obs.items() for j in range(5))
    h_y = -sum(c / n * math.log2(c / n) for c in Counter(ys).values())
    combos = Counter(tuple(t["k"]) for t in truth.values())
    groups = {t["group"]: tuple(t["k"]) for t in truth.values()}
    per_combo = Counter(groups.values())
    ident_bits = math.log2(len(groups)) - sum(c / len(groups) * math.log2(c) for c in per_combo.values())
    print(json.dumps({
        "atoms": n, "decode_mismatches": bad, "h_y_bits": round(h_y, 4),
        "max_single_observable_mi_with_y": [round(worst_y[0], 5), worst_y[1]],
        "max_single_observable_mi_with_any_k": [round(worst_k[0], 5), worst_k[1]],
        "plugin_null_bias_bits": round(null_bias, 5),
        "trajectories": len(groups), "identity_entropy_bits": round(math.log2(len(groups)), 4),
        "identity_bits_carried_by_k1_to_k5": round(ident_bits, 4),
        "distinct_k_tuples": len(per_combo), "k_tuple_values_seen": len(combos),
    }))
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
