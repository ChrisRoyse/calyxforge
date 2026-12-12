"""Track A on the code cohort: learned encoders, trained on Design-Train only.

Every candidate so far on this cohort is a deterministic function of the
patch. Under the papers' rule those are rulers; a sense is learned and frozen.
This file trains the learned kind. Each encoder is a small network over one
VIEW of readings that already exist (computed without labels):

    exec    exec_diff, doctest                         what running the code shows
    static  site_kind, site_context, dataflow, api_surface
    syntax  diff_size, token_hist_delta, ast_hist_delta
    text    bge_small__diff
    all     the four views side by side
  and, when the trace readings exist:
    trace      fn_reach, site_reach, call_profile, test_set   how the unpatched suite uses the code
    replay     replay_kind, replay_breadth, entry_kind, entry_breadth
    noreplay   trace + static            (nothing in it ran patched code)
    behaviour  trace + replay + static   (+ reveal and reveal_x_entry when the D23 readings exist)

and, over the behaviour view, two cross-fitted READERS (Route 4 of #10): gradient-boosted
trees on Y_bin (one log-odds) and on Y_diag (class log-probabilities). A reader's reading on a
Design-Train row comes from the trees fitted on the other four fifths of Design-Train function
groups; on every other row, from the trees fitted on all of Design-Train. A reader is admitted
through the same assay and controls as any sense; a stronger reader also fits noise better, which
is what those controls are for.

input -> standardise (Design-Train mean/std) -> 64 tanh -> 8 tanh -> 12 logits,
trained by cross-entropy on the diagnostic label of Design-Train patches. The
8 numbers before the logits are the sense. A fifth of the Design-Train
function groups is held out for early stopping; nothing from any other split
is read (ids come from the role-checked CLI as the proposer). Everything
below is fixed in advance: there is no search over these settings.

  python code/track_a_code.py --store S --data D --dataset NAME --run RUN --out DIR
"""
import argparse
import hashlib
import json
import os
import sys

import numpy as np
import torch
import torch.nn as nn

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "py"))
from common import PROBE_ROWS, digest, sha256_file, split_ids, write_reading

VIEWS = {
    "exec": [("senses_a", "exec_diff"), ("senses_a", "doctest")],
    "static": [("senses_a", "site_kind"), ("senses_a", "site_context"), ("senses_a", "dataflow"), ("senses_a", "api_surface")],
    "syntax": [("syntax", "diff_size"), ("syntax", "token_hist_delta"), ("syntax", "ast_hist_delta")],
    "text": [("syntax", "bge_small__diff")],
}
VIEWS["all"] = [p for v in ("exec", "static", "syntax", "text") for p in VIEWS[v]]
# Views over the pre-patch trace and the replays (ruling D19), used only when those readings exist.
TRACE_VIEWS = {
    "trace": [("senses_a", n) for n in ("fn_reach", "site_reach", "call_profile", "test_set")],
    "replay": [("senses_a", n) for n in ("replay_kind", "replay_breadth", "entry_kind", "entry_breadth")],
}
TRACE_VIEWS["noreplay"] = TRACE_VIEWS["trace"] + VIEWS["static"]
TRACE_VIEWS["behaviour"] = TRACE_VIEWS["trace"] + TRACE_VIEWS["replay"] + VIEWS["static"]
REVEAL = [("senses_a", "reveal"), ("senses_a", "reveal_x_entry")]
READER_FOLDS = 5
GB = dict(max_iter=300, learning_rate=0.06, max_leaf_nodes=31, l2_regularization=1.0, early_stopping=True, validation_fraction=0.15, random_state=SEED % (2 ** 31))
HIDDEN, DIM, EPOCHS, PATIENCE, BATCH, LR, DECAY, DROPOUT, SEED = 64, 8, 300, 20, 256, 1e-3, 1e-2, 0.2, 20261210
# Collision-contrastive encoders: temperature, anchors per batch, frozen-panel
# neighbours per anchor. Fixed before any run; trained on the trace views only.
TAU, ANCHORS, NEIGHBOURS = 0.1, 64, 3
PHI = VIEWS["syntax"] + VIEWS["text"]          # the frozen Arm 2 panel
CONTRASTIVE_VIEWS = ("behaviour", "noreplay")


def load(run, ids, where, name):
    d = os.path.join(run, where)
    spec = json.load(open(os.path.join(d, name + ".json")))["source"]
    path = os.path.join(d, spec["file"])
    if sha256_file(path) != spec["sha256"]:
        raise SystemExit(f"{name}: reading file does not match its pinned hash")
    own = [l.strip() for l in open(os.path.join(d, spec["ids_file"])) if l.strip()]
    if own != ids:
        raise SystemExit(f"{name}: ids differ from the cohort's")
    return np.fromfile(path, dtype="<f4").reshape(len(ids), spec["cols"]).astype(np.float64)


class Encoder(nn.Module):
    def __init__(self, d, classes):
        super().__init__()
        self.body = nn.Sequential(nn.Linear(d, HIDDEN), nn.Tanh(), nn.Dropout(DROPOUT), nn.Linear(HIDDEN, DIM), nn.Tanh())
        self.head = nn.Linear(DIM, classes)

    def forward(self, x):
        z = self.body(x)
        return z, self.head(z)


def train(x, y, fit, held, classes):
    torch.manual_seed(SEED)
    model = Encoder(x.shape[1], classes)
    opt = torch.optim.AdamW(model.parameters(), lr=LR, weight_decay=DECAY)
    loss = nn.CrossEntropyLoss()
    xf, yf, xh, yh = (torch.tensor(a) for a in (x[fit], y[fit], x[held], y[held]))
    gen = torch.Generator().manual_seed(SEED)
    best, best_state, since = float("inf"), None, 0
    for epoch in range(EPOCHS):
        model.train()
        order = torch.randperm(len(xf), generator=gen)
        for i in range(0, len(order), BATCH):
            b = order[i:i + BATCH]
            opt.zero_grad()
            loss(model(xf[b])[1], yf[b]).backward()
            opt.step()
        model.eval()
        with torch.no_grad():
            h = float(loss(model(xh)[1], yh))
        if h < best - 1e-4:
            best, best_state, since = h, {k: v.clone() for k, v in model.state_dict().items()}, 0
        else:
            since += 1
            if since >= PATIENCE:
                break
    model.load_state_dict(best_state)
    model.eval()
    return model, best, epoch + 1


def phi_neighbours(phi, rows, groups, k):
    """For each row in `rows`, its k nearest rows in frozen-panel space (cosine on
    standardised readings), never from its own function group."""
    p = phi[rows] / np.maximum(np.linalg.norm(phi[rows], axis=1, keepdims=True), 1e-9)
    g = np.array([groups[i] for i in rows])
    out = np.zeros((len(rows), k), dtype=np.int64)
    for s in range(0, len(rows), 1024):
        sim = p[s:s + 1024] @ p.T
        sim[g[s:s + 1024, None] == g[None, :]] = -np.inf
        out[s:s + 1024] = np.argsort(-sim, axis=1, kind="stable")[:, :k]
    return rows[out]


def supcon(z, y, g):
    """Supervised InfoNCE: same label, other function group = positive; every other row = negative."""
    z = nn.functional.normalize(z, dim=1)
    logits = z @ z.T / TAU
    eye = torch.eye(len(z), dtype=torch.bool)
    logits = logits.masked_fill(eye, float("-inf"))
    pos = (y[:, None] == y[None, :]) & (g[:, None] != g[None, :])
    logp = logits - torch.logsumexp(logits, dim=1, keepdim=True)
    has = pos.any(dim=1)
    return -(logp.masked_fill(~pos, 0).sum(1)[has] / pos.sum(1)[has]).mean()


def train_contrastive(x, y, g, fit, held, nbr_fit, nbr_held, classes):
    """Collision-contrastive encoder (PRD Module 2, Track A). Each batch is anchors
    plus their nearest frozen-panel neighbours, so rows the panel cannot tell
    apart but whose labels differ are pushed apart, and same-label neighbours
    pulled together. Inputs are raw readings only."""
    torch.manual_seed(SEED)
    model = Encoder(x.shape[1], classes)
    opt = torch.optim.AdamW(model.parameters(), lr=LR, weight_decay=DECAY)
    X, Y, G = torch.tensor(x), torch.tensor(y), torch.tensor(g)
    gen = torch.Generator().manual_seed(SEED)

    def batches(rows, nbr, shuffle):
        order = torch.randperm(len(rows), generator=gen) if shuffle else torch.arange(len(rows))
        for i in range(0, len(order), ANCHORS):
            b = order[i:i + ANCHORS].numpy()
            yield torch.tensor(np.unique(np.concatenate([rows[b], nbr[b].ravel()])))

    best, best_state, since = float("inf"), None, 0
    for epoch in range(EPOCHS):
        model.train()
        for b in batches(fit, nbr_fit, True):
            opt.zero_grad()
            supcon(model(X[b])[0], Y[b], G[b]).backward()
            opt.step()
        model.eval()
        with torch.no_grad():
            h = float(np.mean([float(supcon(model(X[b])[0], Y[b], G[b])) for b in batches(held, nbr_held, False)]))
        if h < best - 1e-4:
            best, best_state, since = h, {k: v.clone() for k, v in model.state_dict().items()}, 0
        else:
            since += 1
            if since >= PATIENCE:
                break
    model.load_state_dict(best_state)
    model.eval()
    return model, best, epoch + 1


def readers(x, y, rows, group_of_row, y_bin_positive, classes):
    """Cross-fitted gradient-boosted readers: Y_bin log-odds and Y_diag log-probabilities for every row."""
    from sklearn.ensemble import HistGradientBoostingClassifier
    rows = np.asarray(rows)
    fold = np.array([int(hashlib.sha256(f"{SEED}:reader:{group_of_row[i]}".encode()).hexdigest()[:8], 16) % READER_FOLDS for i in rows])
    out = {}
    for name, target, k in (("reader_ybin", (y == y_bin_positive).astype(np.int64), 2), ("reader_ydiag", y, classes)):
        def fit(idx):
            return HistGradientBoostingClassifier(**GB).fit(x[idx], target[idx])
        def logp(m, idx):
            p = np.full((len(idx), k), 1e-6)
            p[:, m.classes_] = m.predict_proba(x[idx])
            p /= p.sum(1, keepdims=True)
            return np.log(p)
        z = np.zeros((len(x), k))
        whole = fit(rows)
        z[:] = logp(whole, np.arange(len(x)))
        for f in range(READER_FOLDS):
            m = fit(rows[fold != f])
            z[rows[fold == f]] = logp(m, rows[fold == f])
        out[name] = (z[:, 1:2] - z[:, 0:1] if k == 2 else z).astype(np.float32)
    return out


def encode(model, x):
    with torch.no_grad():
        return model(torch.tensor(x))[0].numpy().astype(np.float32)


def main():
    ap = argparse.ArgumentParser()
    for a in ("--store", "--data", "--dataset", "--run", "--out"):
        ap.add_argument(a, required=True)
    ap.add_argument("--bin-dir", default="target/release")
    args = ap.parse_args()
    torch.set_num_threads(1)
    torch.use_deterministic_algorithms(True)
    os.makedirs(args.out, exist_ok=True)
    atoms = [json.loads(l) for l in open(os.path.join(args.data, "atoms.jsonl"))]
    ids = [json.loads(l)["id"] for l in open(os.path.join(args.data, "code_atoms.jsonl"))]
    group = {a["id"]: a["group"] for a in atoms}
    train_ids = set(split_ids(args.store, args.dataset, "proposer", "design-train", args.bin_dir))
    # Labels are read for Design-Train ids only.
    label = {}
    for line in open(os.path.join(args.data, "anchors.jsonl")):
        a = json.loads(line)
        if a["id"] in train_ids:
            label[a["id"]] = a["y"]
    classes = len(json.load(open(os.path.join(args.data, "manifest.json")))["classes"])
    rows = [i for i, a in enumerate(ids) if a in label]
    y = np.zeros(len(ids), dtype=np.int64)
    for i in rows:
        y[i] = label[ids[i]]
    # A fifth of the Design-Train function groups, chosen by hash, is held out for early stopping.
    held_group = lambda g: int(hashlib.sha256(f"{SEED}:{g}".encode()).hexdigest()[:8], 16) % 5 == 0
    fit = np.array([i for i in rows if not held_group(group[ids[i]])])
    held = np.array([i for i in rows if held_group(group[ids[i]])])
    prior = np.bincount(y[fit], minlength=classes) + 1.0
    prior_loss = float(-np.mean(np.log((prior / prior.sum())[y[held]])))
    with open(os.path.join(args.out, "ids.txt"), "w") as f:
        f.write("\n".join(ids) + "\n")
    report = []
    gid = np.array([int(hashlib.sha256(str(group[i]).encode()).hexdigest()[:12], 16) for i in ids], dtype=np.int64)
    nbr = None
    views = dict(VIEWS)
    if os.path.exists(os.path.join(args.run, "senses_a", "site_reach.json")):
        views.update(TRACE_VIEWS)
        if os.path.exists(os.path.join(args.run, "senses_a", "reveal.json")):
            views["behaviour"] = views["behaviour"] + REVEAL
            views["reveal"] = REVEAL
    for view, parts in views.items():
        raw = np.concatenate([load(args.run, ids, w, n) for w, n in parts], axis=1)
        mean, std = raw[fit].mean(axis=0), raw[fit].std(axis=0)
        x = ((raw - mean) / np.where(std > 1e-9, std, 1.0)).astype(np.float32)
        model, held_loss, epochs = train(x, y, fit, held, classes)
        name = f"learned_{view}"
        weights = os.path.join(args.out, name + ".pt")
        torch.save({"state": model.state_dict(), "mean": mean, "std": std, "inputs": parts}, weights)
        z = encode(model, x)
        again = encode(model, x[:PROBE_ROWS])
        write_reading(args.out, name, z, arm="arm3a", track="track-a", signal_kind="learned_encoder", model_sha256=sha256_file(weights), determinism=(digest(z), digest(again)),
                      extra={"view": view, "inputs": [n for _, n in parts], "held_out_loss_nats": held_loss, "label_prior_loss_nats": prior_loss, "epochs": epochs})
        report.append({"name": name, "inputs": raw.shape[1], "epochs": epochs, "held_out_loss_nats": round(held_loss, 4), "label_prior_loss_nats": round(prior_loss, 4)})
        if view in CONTRASTIVE_VIEWS:
            if nbr is None:
                phi = np.concatenate([load(args.run, ids, w, n) for w, n in PHI], axis=1)
                phi = (phi - phi[fit].mean(axis=0)) / np.where(phi[fit].std(axis=0) > 1e-9, phi[fit].std(axis=0), 1.0)
                nbr = (phi_neighbours(phi, fit, gid, NEIGHBOURS), phi_neighbours(phi, held, gid, NEIGHBOURS))
                collide = float(np.mean(y[nbr[0]] != y[fit, None]))
            model, held_loss, epochs = train_contrastive(x, y, gid, fit, held, nbr[0], nbr[1], classes)
            name = f"contrastive_{view}"
            weights = os.path.join(args.out, name + ".pt")
            torch.save({"state": model.state_dict(), "mean": mean, "std": std, "inputs": parts}, weights)
            z = encode(model, x)
            again = encode(model, x[:PROBE_ROWS])
            write_reading(args.out, name, z, arm="arm3a", track="track-a", signal_kind="learned_encoder", model_sha256=sha256_file(weights), determinism=(digest(z), digest(again)),
                          extra={"view": view, "inputs": [n for _, n in parts], "objective": "collision-contrastive InfoNCE", "phi": [n for _, n in PHI],
                                 "neighbours": NEIGHBOURS, "neighbour_label_differs": collide, "held_out_supcon_nats": held_loss, "epochs": epochs})
            report.append({"name": name, "inputs": raw.shape[1], "epochs": epochs, "held_out_supcon_nats": round(held_loss, 4), "phi_neighbour_label_differs": round(collide, 4)})
    if "behaviour" in views:
        parts = views["behaviour"]
        raw = np.concatenate([load(args.run, ids, w, n) for w, n in parts], axis=1)
        manifest = json.load(open(os.path.join(args.data, "manifest.json")))
        grow = [group[i] for i in ids]
        got = readers(raw, y, rows, grow, manifest.get("y_bin_positive_class", 0), classes)
        again = readers(raw, y, rows, grow, manifest.get("y_bin_positive_class", 0), classes)
        for name, z in got.items():
            write_reading(args.out, name, z, arm="arm3a", track="track-a", signal_kind="learned_reader", model_sha256=hashlib.sha256(json.dumps({"gb": GB, "folds": READER_FOLDS, "inputs": [n for _, n in parts]}, sort_keys=True).encode()).hexdigest(),
                          determinism=(digest(z), digest(again[name])), extra={"view": "behaviour", "inputs": [n for _, n in parts], "reader": "cross-fitted gradient boosting", "folds": READER_FOLDS})
            report.append({"name": name, "inputs": raw.shape[1], "cols": int(z.shape[1])})
    print(json.dumps({"status": "track-a-code", "design_train_rows": len(rows), "fit_rows": len(fit), "held_out_rows": len(held), "encoders": report}))


if __name__ == "__main__":
    main()
