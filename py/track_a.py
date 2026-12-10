"""Track A: zero-LLM learned encoders, trained on Design-Train only.

Two kinds of candidate, each an MLP from raw shadow features to R^24:

* residual head: trained by cross-entropy on the outcome through a linear
  head (the frozen panel's baseline posterior is the class prior here, so the
  conditional log-loss gain over it is the plain log-loss gain);
* collision-contrastive encoder: InfoNCE with atoms of the same lineage group
  as positives and every other atom in the batch as a negative, one encoder
  per view of the shadows.

Design-Train ids come from the role-checked CLI as the proposer; labels and
groups of no other split are read. After training the weights are frozen and
hashed, and the encoder is applied on CPU to every atom's shadows.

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
    """One-hot of each rounded table column and graph count, then bag of words."""
    n = len(rows)
    tab = np.zeros((n, 8, LEVELS), dtype=np.float32)
    gra = np.zeros((n, 4, LEVELS), dtype=np.float32)
    txt = np.zeros((n, len(vocab)), dtype=np.float32)
    for i, r in enumerate(rows):
        for j, v in enumerate(r["table"]):
            tab[i, j, int(min(max(round(v), 0), LEVELS - 1))] = 1.0
        for j, v in enumerate(r["graph"]):
            gra[i, j, int(min(max(v, 0), LEVELS - 1))] = 1.0
        for w in set(tokens(r["text"])):
            if w in vocab:
                txt[i, vocab[w]] = 1.0
    return {"table": tab.reshape(n, -1), "graph": gra.reshape(n, -1), "text": txt}


VIEWS = {
    "all": ("table", "graph", "text"),
    "table_graph": ("table", "graph"),
    "text_table": ("text", "table"),
    "text_graph": ("text", "graph"),
    "table": ("table",),
}


def view_matrix(feats, view):
    return np.concatenate([feats[p] for p in VIEWS[view]], axis=1)


class Encoder(nn.Module):
    def __init__(self, d_in, classes=0):
        super().__init__()
        self.body = nn.Sequential(nn.Linear(d_in, 512), nn.ReLU(), nn.Linear(512, 512), nn.ReLU(), nn.Linear(512, DIM))
        self.head = nn.Linear(DIM, classes) if classes else None

    def forward(self, x):
        return self.body(x)


def train_contrastive(x, group, seed, steps=3000, groups_per_batch=96, per_group=4, temperature=0.1, device="cuda"):
    torch.manual_seed(seed)
    rng = np.random.default_rng(seed)
    model = Encoder(x.shape[1]).to(device)
    opt = torch.optim.AdamW(model.parameters(), lr=1e-3, weight_decay=1e-4)
    by = {}
    for i, g in enumerate(group):
        by.setdefault(g, []).append(i)
    keys = sorted(by)
    xt = torch.tensor(x, device=device)
    last = 0.0
    for step in range(steps):
        gs = rng.choice(len(keys), size=min(groups_per_batch, len(keys)), replace=False)
        idx, lab = [], []
        for b, g in enumerate(gs):
            members = by[keys[g]]
            idx += list(rng.choice(members, size=per_group, replace=len(members) < per_group))
            lab += [b] * per_group
        z = F.normalize(model(xt[idx]), dim=1)
        lab = torch.tensor(lab, device=device)
        sim = z @ z.T / temperature
        eye = torch.eye(len(idx), dtype=torch.bool, device=device)
        sim = sim.masked_fill(eye, -1e9)
        pos = (lab[:, None] == lab[None, :]) & ~eye
        loss = -(torch.log_softmax(sim, dim=1) * pos).sum(1).div(pos.sum(1)).mean()
        opt.zero_grad()
        loss.backward()
        opt.step()
        last = float(loss)
    return model.cpu().eval(), last


def train_residual(x, y, classes, seed, epochs=200, device="cuda"):
    torch.manual_seed(seed)
    model = Encoder(x.shape[1], classes).to(device)
    opt = torch.optim.AdamW(model.parameters(), lr=1e-3, weight_decay=1e-4)
    xt, yt = torch.tensor(x, device=device), torch.tensor(y, device=device)
    last = 0.0
    for _ in range(epochs):
        perm = torch.randperm(len(xt), device=device)
        for i in range(0, len(xt), 256):
            b = perm[i:i + 256]
            loss = F.cross_entropy(model.head(model(xt[b])), yt[b])
            opt.zero_grad()
            loss.backward()
            opt.step()
            last = float(loss)
    return model.cpu().eval(), last


def embed(weights_path, rows):
    blob = torch.load(weights_path, map_location="cpu", weights_only=False)
    feats = featurise(rows, blob["vocab"])
    x = view_matrix(feats, blob["view"])
    model = Encoder(x.shape[1], blob["classes"])
    model.load_state_dict(blob["state"])
    model.eval()
    torch.set_num_threads(1)
    with torch.no_grad():
        return np.concatenate([model(torch.tensor(x[i:i + 64])).numpy() for i in range(0, len(x), 64)]).astype(np.float32)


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
    feats = featurise([rows[i] for i in train], vocab)
    os.makedirs(args.out, exist_ok=True)
    with open(os.path.join(args.out, "ids.txt"), "w") as f:
        f.write("\n".join(r["id"] for r in rows) + "\n")
    jobs = [(f"contrastive__{v}", v, "contrastive") for v in VIEWS] + [("residual__all", "all", "residual")]
    for name, view, kind in jobs:
        x = view_matrix(feats, view)
        if kind == "contrastive":
            model, loss = train_contrastive(x, g_train, args.seed)
        else:
            model, loss = train_residual(x, y_train, classes, args.seed)
        path = os.path.join(args.out, f"{name}.pt")
        torch.save({"state": model.state_dict(), "vocab": vocab, "view": view, "classes": classes if kind == "residual" else 0}, path)
        arr = embed(path, rows)
        probe = subprocess.run([sys.executable, __file__, "--data", args.data, "--out", args.out, "--probe", name],
                               capture_output=True, text=True, check=True).stdout.strip()
        write_reading(args.out, name, arr, arm="residual", track="residual", signal_kind="learned_encoder",
                      model_sha256=sha256_file(path), determinism=(digest(arr), probe),
                      extra={"view": view, "kind": kind, "final_train_loss": loss, "seed": args.seed, "trained_on": "design-train"})
        print(name, arr.shape, f"loss {loss:.4f}", "deterministic" if digest(arr) == probe else "NONDETERMINISTIC", flush=True)


if __name__ == "__main__":
    main()
