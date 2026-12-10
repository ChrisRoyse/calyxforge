"""Track A: zero-LLM learned encoders, trained on Design-Train only.

Every shadow field is a categorical token: a rounded table column, a graph
count, or the set of words present. A candidate encoder is one learned
embedding table over the values of a PAIR of fields (the second-order
interaction a set-transformer's attention computes), trained by InfoNCE with
atoms of the same lineage group as positives. A table over 64 value pairs
cannot memorise thousands of atoms, so what it learns either transfers or is
nothing. Two earlier versions of this file did memorise: an MLP, and a sum of
all pair tables trained jointly; on a rehearsal cohort both fitted their
training trajectories and read nothing on Design-Select.

A fifth of the Design-Train lineage groups is held out. A pair table is kept
only if its loss on those groups beats chance, ln(n - 1), by a margin; each kept table is emitted as its own candidate instrument. A residual
head (a small MLP on the kept tables' embeddings, trained by cross-entropy on
the outcome, early-stopped on the same held-out groups) is one more candidate.

Design-Train ids come from the role-checked CLI as the proposer; no other
split's labels or groups are read. Weights are frozen and hashed, and the
encoders are applied on CPU, one atom at a time, to every atom's shadows.

  python py/track_a.py --data D --store S --dataset NAME --out DIR
"""
import argparse
import json
import os
import re
import subprocess
import sys

import numpy as np
import torch
import torch.nn as nn
import torch.nn.functional as F

sys.path.insert(0, os.path.dirname(__file__))
from common import PROBE_ROWS, digest, read_shadows, sha256_file, split_ids, write_reading

DIM = 8
LEVELS = 8
FIELDS = [f"table{j}" for j in range(8)] + [f"graph{j}" for j in range(4)]
MARGIN_NATS = 0.1
TEMPERATURE = 0.1


def tokens(text):
    return [w for w in re.split(r"[^a-z0-9]+", text.lower()) if w]


def featurise(rows, vocab):
    """Categorical index of each rounded table column and graph count, and a
    multi-hot of the words present."""
    n = len(rows)
    cat = np.zeros((n, 12), dtype=np.int64)
    txt = np.zeros((n, len(vocab)), dtype=np.float32)
    for i, r in enumerate(rows):
        for j, v in enumerate(r["table"]):
            cat[i, j] = int(min(max(round(v), 0), LEVELS - 1))
        for j, v in enumerate(r["graph"]):
            cat[i, 8 + j] = int(min(max(v, 0), LEVELS - 1))
        for w in set(tokens(r["text"])):
            if w in vocab:
                txt[i, vocab[w]] = 1.0
    return cat, txt


class PairTable(nn.Module):
    """Embedding of the value pair of two fields. `a` is a categorical field
    index, or -1 for the words of the text (then the embedding is summed over
    the words present)."""

    def __init__(self, a, b, n_words):
        super().__init__()
        self.a, self.b = a, b
        cells = (n_words if a < 0 else LEVELS) * LEVELS
        self.table = nn.Parameter(torch.randn(cells, DIM) * 0.05)

    def forward(self, cat, txt):
        if self.a >= 0:
            return self.table[cat[:, self.a] * LEVELS + cat[:, self.b]]
        per_word = self.table.view(-1, LEVELS, DIM)[:, cat[:, self.b], :]  # (words, rows, dim)
        return torch.einsum("nv,vnk->nk", txt, per_word)


class Residual(nn.Module):
    def __init__(self, tables, classes):
        super().__init__()
        self.tables = nn.ModuleList(tables)
        self.mlp = nn.Sequential(nn.Linear(DIM * len(tables), 64), nn.ReLU(), nn.Linear(64, 24))
        self.head = nn.Linear(24, classes)

    def forward(self, cat, txt):
        with torch.no_grad():
            z = torch.cat([F.normalize(t(cat, txt), dim=1) for t in self.tables], dim=1)
        return self.mlp(z)


def split_groups(group, seed):
    keys = sorted(set(group))
    rng = np.random.default_rng(seed)
    held = {keys[i] for i in rng.choice(len(keys), size=max(1, len(keys) // 5), replace=False).tolist()}
    return [i for i, g in enumerate(group) if g not in held], [i for i, g in enumerate(group) if g in held]


def supcon(z, lab):
    z = F.normalize(z, dim=1)
    sim = z @ z.T / TEMPERATURE
    eye = torch.eye(len(z), dtype=torch.bool, device=z.device)
    sim = sim.masked_fill(eye, -1e9)
    pos = (lab[:, None] == lab[None, :]) & ~eye
    keep = pos.sum(1) > 0
    return -((torch.log_softmax(sim, dim=1) * pos).sum(1)[keep] / pos.sum(1)[keep]).mean()


def train_table(a, b, cat, txt, group, fit, val, seed, steps=400, groups_per_batch=96, per_group=4, device="cuda"):
    torch.manual_seed(seed)
    rng = np.random.default_rng(seed)
    model = PairTable(a, b, txt.shape[1]).to(device)
    ct, tt = torch.tensor(cat, device=device), torch.tensor(txt, device=device)
    val_lab = torch.tensor(np.unique([group[i] for i in val], return_inverse=True)[1], device=device)
    opt = torch.optim.SGD(model.parameters(), lr=0.5, momentum=0.9)
    by = {}
    for i in fit:
        by.setdefault(group[i], []).append(i)
    keys = sorted(by)
    for _ in range(steps):
        gs = rng.choice(len(keys), size=min(groups_per_batch, len(keys)), replace=False)
        idx, lab = [], []
        for k, g in enumerate(gs):
            members = by[keys[g]]
            idx += list(rng.choice(members, size=per_group, replace=len(members) < per_group))
            lab += [k] * per_group
        loss = supcon(model(ct[idx], tt[idx]), torch.tensor(lab, device=device))
        opt.zero_grad()
        loss.backward()
        opt.step()
    with torch.no_grad():
        held_out = float(supcon(model(ct[val], tt[val]), val_lab))
    return model.cpu().eval(), {"held_out_loss": held_out, "chance_loss": float(np.log(len(val) - 1)), "steps": steps}


def train_residual(tables, cat, txt, y, fit, val, classes, seed, epochs=200, device="cuda"):
    torch.manual_seed(seed)
    model = Residual([t.to(device) for t in tables], classes).to(device)
    opt = torch.optim.AdamW(list(model.mlp.parameters()) + list(model.head.parameters()), lr=1e-3, weight_decay=1e-2)
    ct, tt, yt = torch.tensor(cat, device=device), torch.tensor(txt, device=device), torch.tensor(y, device=device)
    fit_t, best = torch.tensor(fit, device=device), (float("inf"), None, 0)
    for epoch in range(1, epochs + 1):
        perm = fit_t[torch.randperm(len(fit_t), device=device)]
        for i in range(0, len(perm), 256):
            b = perm[i:i + 256]
            loss = F.cross_entropy(model.head(model(ct[b], tt[b])), yt[b])
            opt.zero_grad()
            loss.backward()
            opt.step()
        with torch.no_grad():
            v = float(F.cross_entropy(model.head(model(ct[val], tt[val])), yt[val]))
        if v < best[0]:
            best = (v, {k: t.detach().cpu().clone() for k, t in model.state_dict().items()}, epoch)
    model = model.cpu()
    model.load_state_dict(best[1])
    return model.eval(), {"held_out_loss": best[0], "stopped_at_epoch": best[2], "chance_loss": float(np.log(classes))}


def build(blob):
    n_words = len(blob["vocab"])
    if blob["kind"] == "pair":
        model = PairTable(blob["a"], blob["b"], n_words)
    else:
        model = Residual([PairTable(a, b, n_words) for a, b in blob["pairs"]], blob["classes"])
    model.load_state_dict(blob["state"])
    return model.eval()


def embed(weights_path, rows):
    blob = torch.load(weights_path, map_location="cpu", weights_only=False)
    cat, txt = featurise(rows, blob["vocab"])
    model = build(blob)
    torch.set_num_threads(1)
    with torch.no_grad():
        return np.concatenate([model(torch.tensor(cat[i:i + 1]), torch.tensor(txt[i:i + 1])).numpy() for i in range(len(rows))]).astype(np.float32)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--data", required=True)
    ap.add_argument("--store")
    ap.add_argument("--dataset")
    ap.add_argument("--out", required=True)
    ap.add_argument("--seed", type=int, default=20261210)
    ap.add_argument("--probe")
    args = ap.parse_args()
    rows = read_shadows(args.data)
    if args.probe:
        print(digest(embed(os.path.join(args.out, f"{args.probe}.pt"), rows[:PROBE_ROWS])))
        return
    train_ids = set(split_ids(args.store, args.dataset, "proposer", "design-train"))
    at = {r["id"]: i for i, r in enumerate(rows)}
    train = sorted(at[i] for i in train_ids)
    group, label = {}, {}
    for line in open(os.path.join(args.data, "atoms.jsonl")):
        a = json.loads(line)
        if a["id"] in train_ids:
            group[a["id"]] = a["group"]
    for line in open(os.path.join(args.data, "anchors.jsonl")):
        a = json.loads(line)
        if a["id"] in train_ids:
            label[a["id"]] = a["y"]
    g_train = [group[rows[i]["id"]] for i in train]
    y_train = [label[rows[i]["id"]] for i in train]
    classes = max(y_train) + 1
    vocab = {w: k for k, w in enumerate(sorted({w for i in train for w in tokens(rows[i]["text"])}))}
    cat, txt = featurise([rows[i] for i in train], vocab)
    fit, val = split_groups(g_train, args.seed)
    os.makedirs(args.out, exist_ok=True)
    with open(os.path.join(args.out, "ids.txt"), "w") as f:
        f.write("\n".join(r["id"] for r in rows) + "\n")

    def emit(name, blob, info):
        path = os.path.join(args.out, f"{name}.pt")
        torch.save(blob, path)
        arr = embed(path, rows)
        probe = subprocess.run([sys.executable, __file__, "--data", args.data, "--out", args.out, "--probe", name],
                               capture_output=True, text=True, check=True).stdout.strip()
        write_reading(args.out, name, arr, arm="residual", track="residual", signal_kind="learned_encoder",
                      model_sha256=sha256_file(path), determinism=(digest(arr), probe),
                      extra={"training": info, "seed": args.seed, "trained_on": "design-train (a fifth of its groups held out)"})
        print(name, arr.shape, info, "deterministic" if digest(arr) == probe else "NONDETERMINISTIC", flush=True)

    pairs = [(a, b) for a in range(12) for b in range(a + 1, 12)] + [(-1, b) for b in range(12)]
    kept, trained = [], 0
    for a, b in pairs:
        # A word table sums over every word of the text, so the one word that
        # matters is a small part of each embedding and it needs more steps.
        model, info = train_table(a, b, cat, txt, g_train, fit, val, args.seed, steps=4000 if a < 0 else 400)
        trained += 1
        if info["held_out_loss"] < info["chance_loss"] - MARGIN_NATS:
            name = f"pair__{'words' if a < 0 else FIELDS[a]}__{FIELDS[b]}"
            kept.append((a, b, model))
            emit(name, {"kind": "pair", "a": a, "b": b, "state": model.state_dict(), "vocab": vocab}, info)
    print(f"pair tables trained {trained}, kept {len(kept)}", flush=True)
    if kept:
        model, info = train_residual([m for _, _, m in kept], cat, txt, y_train, fit, val, classes, args.seed)
        emit("residual__kept_pairs", {"kind": "residual", "pairs": [(a, b) for a, b, _ in kept], "classes": classes,
                                      "state": model.state_dict(), "vocab": vocab}, info)


if __name__ == "__main__":
    main()
