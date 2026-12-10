"""Track A: zero-LLM learned encoders, trained on Design-Train only.

The encoder is a pairwise field-interaction network: every shadow field is a
categorical token (a rounded table column, a graph count, a word), and the
embedding is a sum of learned vectors, one per pair of field values. That is
the second-order interaction a set-transformer's attention computes, without
the capacity to memorise individual atoms that a plain MLP has (the first
version of this file used an MLP; on a rehearsal cohort it fitted its training
trajectories and read nothing on Design-Select).

Two kinds of candidate, each mapping an atom's shadows to R^24:

* collision-contrastive encoder, one per view: InfoNCE with atoms of the same
  lineage group as positives and every other atom in the batch as a negative;
* residual head: the same interaction layer followed by a small MLP, trained
  by cross-entropy on the outcome (the frozen panel's baseline posterior is
  the class prior here, so the conditional log-loss gain over it is the plain
  log-loss gain).

A fifth of the Design-Train lineage groups is held out for early stopping;
no other split is read. Design-Train ids come from the role-checked CLI as the
proposer. After training the weights are frozen and hashed, and the encoder is
applied on CPU to every atom's shadows.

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

DIM = 24
LEVELS = 8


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


# view -> (categorical fields used, whether words are used)
TABLE, GRAPH = list(range(8)), list(range(8, 12))
VIEWS = {
    "all": (TABLE + GRAPH, True),
    "table_graph": (TABLE + GRAPH, False),
    "text_table": (TABLE, True),
    "text_graph": (GRAPH, True),
    "table": (TABLE, False),
}


class Encoder(nn.Module):
    def __init__(self, view, n_words, classes=0):
        super().__init__()
        self.fields, self.use_words = VIEWS[view]
        self.pairs = [(a, b) for i, a in enumerate(self.fields) for b in self.fields[i + 1:]]
        self.pair_tables = nn.Parameter(torch.zeros(max(len(self.pairs), 1), LEVELS * LEVELS, DIM))
        self.word_tables = nn.Parameter(torch.zeros(n_words, len(self.fields), LEVELS, DIM)) if self.use_words else None
        nn.init.normal_(self.pair_tables, std=0.05)
        if self.word_tables is not None:
            nn.init.normal_(self.word_tables, std=0.05)
        self.mlp = nn.Sequential(nn.Linear(DIM, 64), nn.ReLU(), nn.Linear(64, DIM)) if classes else None
        self.head = nn.Linear(DIM, classes) if classes else None

    def forward(self, cat, txt):
        z = torch.zeros(cat.shape[0], DIM, device=cat.device)
        for p, (a, b) in enumerate(self.pairs):
            z = z + self.pair_tables[p][cat[:, a] * LEVELS + cat[:, b]]
        if self.word_tables is not None:
            for f, a in enumerate(self.fields):
                # (words, rows, dim) weighted by which words each row contains
                z = z + torch.einsum("nv,vnk->nk", txt, self.word_tables[:, f, cat[:, a], :])
        return self.mlp(z) if self.mlp is not None else z


def split_groups(group, seed):
    keys = sorted(set(group))
    rng = np.random.default_rng(seed)
    held = set(rng.choice(len(keys), size=max(1, len(keys) // 5), replace=False).tolist())
    val_keys = {keys[i] for i in held}
    fit = [i for i, g in enumerate(group) if g not in val_keys]
    val = [i for i, g in enumerate(group) if g in val_keys]
    return fit, val


def supcon(z, lab, temperature):
    z = F.normalize(z, dim=1)
    sim = z @ z.T / temperature
    eye = torch.eye(len(z), dtype=torch.bool, device=z.device)
    sim = sim.masked_fill(eye, -1e9)
    pos = (lab[:, None] == lab[None, :]) & ~eye
    keep = pos.sum(1) > 0
    return -((torch.log_softmax(sim, dim=1) * pos).sum(1)[keep] / pos.sum(1)[keep]).mean()


def train_contrastive(view, cat, txt, group, seed, steps=4000, groups_per_batch=96, per_group=4, temperature=0.1, device="cuda"):
    torch.manual_seed(seed)
    rng = np.random.default_rng(seed)
    fit, val = split_groups(group, seed)
    model = Encoder(view, txt.shape[1]).to(device)
    opt = torch.optim.AdamW(model.parameters(), lr=3e-3, weight_decay=1e-2)
    by = {}
    for i in fit:
        by.setdefault(group[i], []).append(i)
    keys = sorted(by)
    ct, tt = torch.tensor(cat, device=device), torch.tensor(txt, device=device)
    val_lab = torch.tensor(np.unique([group[i] for i in val], return_inverse=True)[1], device=device)
    best = (float("inf"), None, 0)
    for step in range(1, steps + 1):
        gs = rng.choice(len(keys), size=min(groups_per_batch, len(keys)), replace=False)
        idx, lab = [], []
        for b, g in enumerate(gs):
            members = by[keys[g]]
            idx += list(rng.choice(members, size=per_group, replace=len(members) < per_group))
            lab += [b] * per_group
        loss = supcon(model(ct[idx], tt[idx]), torch.tensor(lab, device=device), temperature)
        opt.zero_grad()
        loss.backward()
        opt.step()
        if step % 100 == 0:
            with torch.no_grad():
                v = float(supcon(model(ct[val], tt[val]), val_lab, temperature))
            if v < best[0]:
                best = (v, {k: t.detach().cpu().clone() for k, t in model.state_dict().items()}, step)
    model.load_state_dict(best[1])
    return model.cpu().eval(), {"held_out_design_train_loss": best[0], "stopped_at_step": best[2], "chance_loss": float(np.log(len(val) - 1))}


def train_residual(view, cat, txt, y, group, classes, seed, epochs=300, device="cuda"):
    torch.manual_seed(seed)
    fit, val = split_groups(group, seed)
    model = Encoder(view, txt.shape[1], classes).to(device)
    opt = torch.optim.AdamW(model.parameters(), lr=3e-3, weight_decay=1e-2)
    ct, tt, yt = torch.tensor(cat, device=device), torch.tensor(txt, device=device), torch.tensor(y, device=device)
    fit_t = torch.tensor(fit, device=device)
    best = (float("inf"), None, 0)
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
    model.load_state_dict(best[1])
    return model.cpu().eval(), {"held_out_design_train_loss": best[0], "stopped_at_epoch": best[2], "chance_loss": float(np.log(classes))}


def embed(weights_path, rows):
    blob = torch.load(weights_path, map_location="cpu", weights_only=False)
    cat, txt = featurise(rows, blob["vocab"])
    model = Encoder(blob["view"], txt.shape[1], blob["classes"])
    model.load_state_dict(blob["state"])
    model.eval()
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
    os.makedirs(args.out, exist_ok=True)
    with open(os.path.join(args.out, "ids.txt"), "w") as f:
        f.write("\n".join(r["id"] for r in rows) + "\n")
    jobs = [(f"contrastive__{v}", v, "contrastive") for v in VIEWS] + [("residual__all", "all", "residual")]
    for name, view, kind in jobs:
        if kind == "contrastive":
            model, info = train_contrastive(view, cat, txt, g_train, args.seed)
        else:
            model, info = train_residual(view, cat, txt, y_train, g_train, classes, args.seed)
        path = os.path.join(args.out, f"{name}.pt")
        torch.save({"state": model.state_dict(), "vocab": vocab, "view": view, "classes": classes if kind == "residual" else 0}, path)
        arr = embed(path, rows)
        probe = subprocess.run([sys.executable, __file__, "--data", args.data, "--out", args.out, "--probe", name],
                               capture_output=True, text=True, check=True).stdout.strip()
        write_reading(args.out, name, arr, arm="residual", track="residual", signal_kind="learned_encoder",
                      model_sha256=sha256_file(path), determinism=(digest(arr), probe),
                      extra={"view": view, "kind": kind, "training": info, "seed": args.seed, "trained_on": "design-train"})
        print(name, arr.shape, info, "deterministic" if digest(arr) == probe else "NONDETERMINISTIC", flush=True)


if __name__ == "__main__":
    main()
