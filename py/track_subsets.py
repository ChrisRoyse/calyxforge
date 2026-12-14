"""Track S: learned encoders only, invented one after another over subsets of the shadows, each charged for what the
earlier ones already carry, then one encoder that reads the earlier readings together.

This is Arm 3c's method (code/track_hsic.py) carried to ShadowBox, with no knowledge of the generator built in. No
field, pair of fields, modulus or formula is named anywhere.

Stage 1, the senses. The world hands over three shadows: `table`, `graph` and `text`. Every non-empty subset of
them is a view (7), smallest first, then in the fixed order table < graph < text, and the 7 are visited in
PASSES passes. Each visit trains one encoder:
- a small set-transformer: every table column, every graph count and every word present is a token (a learned
  embedding of the field and its value, or of the word); two self-attention layers; mean pooling; a ZDIM reading;
- its loss on Design-Train is a supervised contrastive loss with the trajectory as the class (the atoms of one
  trajectory are different shadows of one hidden state), plus BETA * sum over earlier encoders of HSIC(z, z_earlier).
  So an encoder must find something shared within a trajectory that no earlier encoder carries.
An encoder that finds nothing is still emitted; the admission gate refuses it on Design-Select.

Stage 2, reading the senses together. One encoder reads the stage-1 readings, standardised and side by side, and
is trained by cross-entropy on the outcome. The senses each see part of the hidden state; what they mean together
is a function of all of them at once, and that is this encoder's job.

A fifth of the Design-Train trajectories is held out for early stopping. Every setting below is fixed in this file
with no search over it; the dev-world history that fixed them is in docs/predeclare_sb2.md. Only Design-Train labels
and groups are read, through the role-checked CLI. Weights are frozen and hashed. Readings are computed on CPU, one
atom at a time, and probed twice.

  python py/track_subsets.py --data D --store S --dataset NAME --out DIR [--bin-dir target/release]
"""
import argparse
import itertools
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

SEED = 20261214
VIEWS = ["table", "graph", "text"]
PASSES = 2
BETA = float(os.environ.get("TRACK_S_BETA", 0.0))  # CKA penalty weight; off when collisions do the conditioning
COLLISIONS = os.environ.get("TRACK_S_COLLISIONS", "1") == "1"
DIM, HEADS, LAYERS = int(os.environ.get("TRACK_S_DIM", 64)), 4, int(os.environ.get("TRACK_S_LAYERS", 2))
ZDIM = int(os.environ.get("TRACK_S_ZDIM", 8))
LEVELS = 8
LR, DECAY = float(os.environ.get("TRACK_S_LR", 1e-3)), 1e-4
GROUPS_PER_BATCH, PER_GROUP = 48, 10
MAX_STEPS, EVAL_EVERY, PATIENCE = 30000, 100, int(os.environ.get("TRACK_S_PATIENCE", 20))
DROPOUT = float(os.environ.get("TRACK_S_DROPOUT", 0.1))
RESTARTS = int(os.environ.get("TRACK_S_RESTARTS", 4))  # independent starts per encoder; the lowest held-out objective is kept
WARMUP = 2000 if BETA > 0 else 0  # steps over which the HSIC weight rises from 0 to BETA; without it a new encoder collapses to a constant
MAX_DF = float(os.environ.get("TRACK_S_MAXDF", 1.0))  # words in more than this share of Design-Train atoms are dropped
TEMPERATURE = float(os.environ.get("TRACK_S_TEMP", 0.1))
STACK_EPOCHS, STACK_PATIENCE = 400, 40
ONLY = os.environ.get("TRACK_S_ONLY")  # dev runs only: restrict the views
PASSES = int(os.environ.get("TRACK_S_PASSES", PASSES))


def words(text):
    return [w for w in re.split(r"[^a-z0-9]+", text.lower()) if w]


def featurise(rows, vocab, views):
    """Token ids, padded with 0: table and graph tokens are field * LEVELS + rounded value (clipped to 0..7), so
    every field has its own embeddings; word tokens follow."""
    seqs = []
    for r in rows:
        s = []
        if "table" in views:
            s += [1 + j * LEVELS + int(min(max(round(v), 0), LEVELS - 1)) for j, v in enumerate(r["table"])]
        if "graph" in views:
            s += [1 + (8 + j) * LEVELS + int(min(max(v, 0), LEVELS - 1)) for j, v in enumerate(r["graph"])]
        if "text" in views:
            s += [1 + 12 * LEVELS + vocab[w] for w in sorted(set(words(r["text"]))) if w in vocab]
        seqs.append(s or [0])
    ids = np.zeros((len(rows), max(len(s) for s in seqs)), dtype=np.int64)
    for i, s in enumerate(seqs):
        ids[i, :len(s)] = s
    return ids


class Encoder(nn.Module):
    def __init__(self, n_tokens, zdim):
        super().__init__()
        self.emb = nn.Embedding(n_tokens, DIM, padding_idx=0)
        layer = nn.TransformerEncoderLayer(DIM, HEADS, dim_feedforward=2 * DIM, dropout=DROPOUT, batch_first=True)
        self.body = nn.TransformerEncoder(layer, LAYERS, enable_nested_tensor=False)
        self.out = nn.Sequential(nn.Linear(DIM, DIM), nn.ReLU(), nn.Linear(DIM, zdim))

    def forward(self, ids):
        pad = ids == 0
        h = self.body(self.emb(ids), src_key_padding_mask=pad)
        keep = (~pad).unsqueeze(-1).float()
        return self.out((h * keep).sum(1) / keep.sum(1).clamp_min(1.0))


class Stack(nn.Module):
    def __init__(self, inputs, classes):
        super().__init__()
        self.out = nn.Sequential(nn.Linear(inputs, 64), nn.ReLU(), nn.Linear(64, 64), nn.ReLU(), nn.Linear(64, 8))
        self.head = nn.Linear(8, classes)

    def forward(self, x):
        return self.out(x)


def supcon(z, lab):
    z = F.normalize(z, dim=1)
    sim = z @ z.T / TEMPERATURE
    eye = torch.eye(len(z), dtype=torch.bool, device=z.device)
    sim = sim.masked_fill(eye, -1e9)
    pos = (lab[:, None] == lab[None, :]) & ~eye
    keep = pos.sum(1) > 0
    return -((torch.log_softmax(sim, dim=1) * pos).sum(1)[keep] / pos.sum(1)[keep]).mean()


def gram(z):
    d = torch.cdist(z, z).pow(2)
    off = d[~torch.eye(len(z), dtype=torch.bool, device=z.device)]
    return torch.exp(-d / off.median().clamp_min(1e-6).detach())


def hsic(k, l):
    n = k.shape[0]
    h = torch.eye(n, device=k.device) - 1.0 / n
    return torch.trace(k @ h @ l @ h) / (n - 1) ** 2


def hsic_u(k, l):
    """Unbiased HSIC (Song et al. 2012): about 0 for independent readings at any batch size."""
    n = k.shape[0]
    off = 1.0 - torch.eye(n, device=k.device)
    k, l = k * off, l * off
    one = torch.ones(n, 1, device=k.device)
    t = torch.trace(k @ l) + (one.T @ k @ one) * (one.T @ l @ one) / ((n - 1) * (n - 2)) - 2.0 / (n - 2) * (one.T @ k @ l @ one)
    return (t / (n * (n - 3))).squeeze()


def cka(k, l):
    """Normalised unbiased HSIC (kernel CKA, Kornblith et al. 2019), floored at 0: about 0 for independent
    readings, 1 for the same one. On the dev world the raw biased HSIC was about 0.01, far below what a re-learned
    constant gains in the contrastive loss, and the biased CKA was well above 0 for independent readings."""
    return torch.relu(hsic_u(k, l) / torch.sqrt(torch.relu(hsic_u(k, k) * hsic_u(l, l)) + 1e-12))


def batches(by, keys, rng, cent=None):
    """A batch of trajectories. With `cent` (each trajectory's mean earlier readings, standardised), the batch is a
    random trajectory and the trajectories the earlier senses read most like it: the panel's collisions. Among
    them what the earlier senses carry cannot tell positives from negatives, so only something new lowers the loss."""
    if cent is None:
        gs = rng.choice(len(keys), size=min(GROUPS_PER_BATCH, len(keys)), replace=False)
    else:
        a = rng.integers(len(keys))
        d = ((cent - cent[a]) ** 2).sum(1) + rng.random(len(keys)) * 1e-6
        gs = np.argsort(d)[:min(GROUPS_PER_BATCH, len(keys))]
    idx, lab = [], []
    for k, g in enumerate(gs):
        m = by[keys[g]]
        idx += list(rng.choice(m, size=PER_GROUP, replace=len(m) < PER_GROUP))
        lab += [k] * PER_GROUP
    return np.array(idx), np.array(lab)


def train_sense(ids, group, fit, held, earlier, n_tokens, seed, device):
    torch.manual_seed(seed)
    rng = np.random.default_rng(seed)
    model = Encoder(n_tokens, ZDIM).to(device)
    opt = torch.optim.AdamW(model.parameters(), lr=LR, weight_decay=DECAY)
    X = torch.tensor(ids, device=device)
    E = [torch.tensor(e, device=device) for e in earlier]
    by_fit, by_held = {}, {}
    for i in fit:
        by_fit.setdefault(group[i], []).append(i)
    for i in held:
        by_held.setdefault(group[i], []).append(i)
    kf, kh = sorted(by_fit), sorted(by_held)
    cf = ch = None
    if earlier and COLLISIONS:
        e = np.concatenate(earlier, axis=1)
        mu, sd = e[fit].mean(0), e[fit].std(0)
        e = (e - mu) / np.where(sd > 1e-9, sd, 1.0)
        cf = np.stack([e[by_fit[k]].mean(0) for k in kf])
        ch = np.stack([e[by_held[k]].mean(0) for k in kh])
    held_batches = [batches(by_held, kh, np.random.default_rng(seed + 1 + j), ch) for j in range(8)]

    def objective(idx, lab, beta=BETA):
        b = torch.tensor(idx, device=device)
        z = model(X[b])
        sc = supcon(z, torch.tensor(lab, device=device))
        kz = gram(z)
        pen = sum(cka(kz, gram(e[b])) for e in E) if E else torch.tensor(0.0, device=device)
        return sc + beta * pen, sc, pen

    best, best_state, since, step, best_parts = float("inf"), None, 0, 0, None
    for step in range(1, MAX_STEPS + 1):
        model.train()
        idx, lab = batches(by_fit, kf, rng, cf)
        loss = objective(idx, lab, BETA * min(1.0, step / max(WARMUP, 1)))[0]
        opt.zero_grad()
        loss.backward()
        opt.step()
        if step % EVAL_EVERY or step < WARMUP:
            continue
        model.eval()
        with torch.no_grad():
            parts = np.array([[float(t) for t in objective(i, l)] for i, l in held_batches]).mean(0)
        if parts[0] < best - 1e-4:
            best, since = parts[0], 0
            best_state = {k: v.detach().cpu().clone() for k, v in model.state_dict().items()}
            best_parts = {"objective": round(parts[0], 4), "supcon": round(parts[1], 4), "hsic": round(parts[2], 5), "step": step,
                          "chance_supcon": round(float(np.log(GROUPS_PER_BATCH * PER_GROUP - 1)), 4)}
        else:
            since += 1
            if since >= PATIENCE:
                break
    model = model.cpu()
    model.load_state_dict(best_state)
    return model.eval(), best_parts, step


def train_stack(x, y, fit, held, classes, seed):
    torch.manual_seed(seed)
    model = Stack(x.shape[1], classes)
    opt = torch.optim.AdamW(model.parameters(), lr=1e-3, weight_decay=1e-2)
    X, Y = torch.tensor(x), torch.tensor(y)
    fit_t, held_t = torch.tensor(fit), torch.tensor(held)
    gen = torch.Generator().manual_seed(seed)
    best, best_state, since, epoch = float("inf"), None, 0, 0
    for epoch in range(1, STACK_EPOCHS + 1):
        model.train()
        perm = fit_t[torch.randperm(len(fit_t), generator=gen)]
        for i in range(0, len(perm), 256):
            b = perm[i:i + 256]
            loss = F.cross_entropy(model.head(model(X[b])), Y[b])
            opt.zero_grad()
            loss.backward()
            opt.step()
        model.eval()
        with torch.no_grad():
            v = float(F.cross_entropy(model.head(model(X[held_t])), Y[held_t]))
        if v < best - 1e-4:
            best, since, best_state, best_epoch = v, 0, {k: t.clone() for k, t in model.state_dict().items()}, epoch
        else:
            since += 1
            if since >= STACK_PATIENCE:
                break
    model.load_state_dict(best_state)
    return model.eval(), {"held_out_ce_nats": round(best, 4), "chance_nats": round(float(np.log(classes)), 4), "epoch": best_epoch}


def load_reading(out, name, n):
    meta = json.load(open(os.path.join(out, name + ".json")))
    return np.fromfile(os.path.join(out, name + ".f32"), dtype="<f4").reshape(n, meta["source"]["cols"])


def embed(path, rows, out_dir):
    blob = torch.load(path, map_location="cpu", weights_only=False)
    torch.set_num_threads(1)
    with torch.no_grad():
        if blob["kind"] == "stack":
            model = Stack(blob["inputs"], blob["classes"])
            model.load_state_dict(blob["state"])
            model.eval()
            total = len(open(os.path.join(out_dir, "ids.txt")).read().split())
            x = np.concatenate([load_reading(out_dir, n, total)[:len(rows)] for n in blob["reads"]], axis=1)
            x = ((x - blob["mean"]) / blob["std"]).astype(np.float32)
            return np.concatenate([model(torch.tensor(x[i:i + 1])).numpy() for i in range(len(rows))]).astype(np.float32)
        model = Encoder(blob["n_tokens"], blob["zdim"])
        model.load_state_dict(blob["state"])
        model.eval()
        return np.concatenate([model(torch.tensor(featurise([r], blob["vocab"], blob["views"]))).numpy() for r in rows]).astype(np.float32)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--data", required=True)
    ap.add_argument("--store")
    ap.add_argument("--dataset")
    ap.add_argument("--out", required=True)
    ap.add_argument("--bin-dir", default="target/release")
    ap.add_argument("--probe")
    args = ap.parse_args()
    rows = read_shadows(args.data)
    if args.probe:
        print(digest(embed(os.path.join(args.out, f"{args.probe}.pt"), rows[:PROBE_ROWS], args.out)))
        return
    device = "cuda" if torch.cuda.is_available() else "cpu"
    train_ids = set(split_ids(args.store, args.dataset, "proposer", "design-train", args.bin_dir))
    at = {r["id"]: i for i, r in enumerate(rows)}
    tr = sorted(at[i] for i in train_ids)
    group, label = {}, {}
    for line in open(os.path.join(args.data, "atoms.jsonl")):
        a = json.loads(line)
        if a["id"] in train_ids:
            group[a["id"]] = a["group"]
    for line in open(os.path.join(args.data, "anchors.jsonl")):
        a = json.loads(line)
        if a["id"] in train_ids:
            label[a["id"]] = a["y"]
    trows = [rows[i] for i in tr]
    g = [group[r["id"]] for r in trows]
    y = np.array([label[r["id"]] for r in trows], dtype=np.int64)
    classes = int(y.max()) + 1
    df = {}
    for r in trows:
        for w in set(words(r["text"])):
            df[w] = df.get(w, 0) + 1
    vocab = {w: k for k, w in enumerate(sorted(w for w, c in df.items() if c <= MAX_DF * len(trows)))}
    n_tokens = 1 + 12 * LEVELS + len(vocab)
    keys = sorted(set(g))
    held_keys = set(np.random.default_rng(SEED).choice(keys, size=len(keys) // 5, replace=False).tolist())
    fit = [i for i, k in enumerate(g) if k not in held_keys]
    held = [i for i, k in enumerate(g) if k in held_keys]
    os.makedirs(args.out, exist_ok=True)
    with open(os.path.join(args.out, "ids.txt"), "w") as f:
        f.write("\n".join(r["id"] for r in rows) + "\n")
    subsets = [list(c) for n in (1, 2, 3) for c in itertools.combinations(VIEWS, n)]
    if ONLY:
        subsets = [v for v in subsets if "_".join(v) in ONLY.split(",")]
    earlier, report = [], []

    def emit(name, blob, extra):
        path = os.path.join(args.out, name + ".pt")
        torch.save(blob, path)
        z = embed(path, rows, args.out)
        probe = subprocess.run([sys.executable, __file__, "--data", args.data, "--out", args.out, "--probe", name], capture_output=True, text=True, check=True).stdout.strip()
        ref = digest(z)
        write_reading(args.out, name, z, arm="arm3s", track="track-s", signal_kind="learned_encoder", model_sha256=sha256_file(path), determinism=(ref, probe),
                      extra=dict(extra, trained_on="design-train (a fifth of its trajectories held out)"))
        report.append(dict(extra, name=name, deterministic=ref == probe))
        print(json.dumps(report[-1]), flush=True)
        return z

    for p in range(PASSES):
        for views in subsets:
            name = f"s{p + 1}__" + "_".join(views)
            ids = featurise(trows, vocab, views)
            tries = []
            for r in range(RESTARTS):
                seed = SEED + 1000 * p + 100 * len(report) + r
                tries.append((*train_sense(ids, g, fit, held, earlier, n_tokens, seed, device), seed))
            model, held_parts, steps, seed = min(tries, key=lambda t: t[1]["objective"])
            held_parts = dict(held_parts, restarts=[t[1]["objective"] for t in tries])
            z = emit(name, {"kind": "sense", "state": model.state_dict(), "n_tokens": n_tokens, "zdim": ZDIM, "vocab": vocab, "views": views, "seed": seed},
                     {"views": views, "pass": p + 1, "objective": "SupCon(trajectory) + BETA * sum CKA(z, earlier)", "beta": BETA, "zdim": ZDIM,
                      "earlier": [r["name"] for r in report], "held_out": held_parts, "steps": steps})
            earlier.append(z[tr])
    reads = [r["name"] for r in report]
    x = np.concatenate([load_reading(args.out, n, len(rows)) for n in reads], axis=1)
    mean, std = x[tr][fit].mean(0), x[tr][fit].std(0)
    std = np.where(std > 1e-9, std, 1.0)
    model, info = train_stack(((x[tr] - mean) / std).astype(np.float32), y, fit, held, classes, SEED)
    emit("stack__all", {"kind": "stack", "state": model.state_dict(), "inputs": x.shape[1], "classes": classes, "reads": reads, "mean": mean, "std": std},
         {"reads": reads, "objective": "CE(outcome) on the stage-1 readings, side by side", "held_out": info})
    print(json.dumps({"status": "track-s", "encoders": len(report), "passes": PASSES, "beta": BETA, "zdim": ZDIM, "fit_rows": len(fit), "held_rows": len(held)}))


if __name__ == "__main__":
    main()
