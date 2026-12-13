"""Arm 3c (D27 on #3): learned encoders only, made independent of each other while they are trained.

Track A trained each encoder on its own, then assayed it behind a panel of hand-written rulers that already
carried most of what it learned (v4: 12 of 14 pruned on Design-Select with negative lower bounds). Arm 3c
seats no ruler. It trains one encoder per input VIEW, in a fixed order, and each encoder's loss is

    cross-entropy on the Design-Train diagnostic label  +  BETA * sum over earlier encoders of HSIC(z, z_earlier)

so an encoder is charged for carrying what an earlier one already carries (HSIC: Gretton et al. 2005, the
biased estimator with Gaussian kernels, bandwidth by the median heuristic, on each mini-batch; the earlier
encoders are frozen). The admission gate then decides, exactly as for every other arm.

Views (inputs are readings that already exist, computed without labels), trained in this order:
    replay  replay_kind, replay_breadth, entry_kind, entry_breadth
    trace   fn_reach, site_reach, call_profile, test_set
    fork    fork_replay
    reveal  reveal, reveal_x_entry
    static  site_kind, site_context, dataflow, api_surface
    exec    exec_diff, doctest
    syntax  diff_size, token_hist_delta, ast_hist_delta
    text    bge_small__diff
Network, split rules, early stopping and determinism checks are Track A's (code/track_a_code.py). Every
setting below was fixed before any run; there is no search over them. Labels are read for Design-Train only.

  python code/track_hsic.py --store S --data D --dataset NAME --run RUN --out DIR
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
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "py"))
from common import PROBE_ROWS, digest, sha256_file, split_ids, write_reading
from track_a_code import BATCH, DECAY, EPOCHS, LR, PATIENCE, SEED, VIEWS, TRACE_VIEWS, REVEAL, Encoder, encode, load

BETA = 1.5
ORDER = ["replay", "trace", "fork", "reveal", "static", "exec", "syntax", "text"]
HVIEWS = {
    "replay": TRACE_VIEWS["replay"],
    "trace": TRACE_VIEWS["trace"],
    "fork": [("senses_a", "fork_replay")],
    "reveal": REVEAL,
    "static": VIEWS["static"],
    "exec": VIEWS["exec"],
    "syntax": VIEWS["syntax"],
    "text": VIEWS["text"],
}


def gram(z):
    d = torch.cdist(z, z).pow(2)
    off = d[~torch.eye(len(z), dtype=torch.bool)]
    sigma2 = off.median().clamp_min(1e-6).detach()
    return torch.exp(-d / sigma2)


def hsic(k, l):
    """Biased HSIC estimate from two n x n Gram matrices: tr(K H L H) / (n - 1)^2."""
    n = k.shape[0]
    h = torch.eye(n) - 1.0 / n
    return torch.trace(k @ h @ l @ h) / (n - 1) ** 2


def train(x, y, fit, held, classes, earlier):
    """`earlier`: the frozen embeddings (n x 8 tensors) of the encoders trained before this one."""
    torch.manual_seed(SEED)
    model = Encoder(x.shape[1], classes)
    opt = torch.optim.AdamW(model.parameters(), lr=LR, weight_decay=DECAY)
    ce = nn.CrossEntropyLoss()
    X, Y = torch.tensor(x), torch.tensor(y)
    fit_t, held_t = torch.tensor(fit), torch.tensor(held)
    gen = torch.Generator().manual_seed(SEED)

    def objective(b, train_mode):
        z, logits = model(X[b])
        c = ce(logits, Y[b])
        if not earlier:
            return c, c, torch.tensor(0.0)
        kz = gram(z)
        pen = sum(hsic(kz, gram(e[b])) for e in earlier)
        return c + BETA * pen, c, pen

    best, best_state, since, epoch = float("inf"), None, 0, 0
    for epoch in range(EPOCHS):
        model.train()
        order = fit_t[torch.randperm(len(fit_t), generator=gen)]
        for i in range(0, len(order), BATCH):
            b = order[i:i + BATCH]
            if len(b) < 2:
                continue
            opt.zero_grad()
            objective(b, True)[0].backward()
            opt.step()
        model.eval()
        with torch.no_grad():
            parts = [objective(held_t[i:i + BATCH], False) for i in range(0, len(held_t), BATCH) if len(held_t[i:i + BATCH]) >= 2]
            h = float(np.mean([float(p[0]) for p in parts]))
        if h < best - 1e-4:
            best, best_state, since = h, {k: v.clone() for k, v in model.state_dict().items()}, 0
            best_parts = (float(np.mean([float(p[1]) for p in parts])), float(np.mean([float(p[2]) for p in parts])))
        else:
            since += 1
            if since >= PATIENCE:
                break
    model.load_state_dict(best_state)
    model.eval()
    return model, best, best_parts, epoch + 1


def linear_cka(a, b):
    a, b = a - a.mean(0), b - b.mean(0)
    return float(np.linalg.norm(a.T @ b) ** 2 / (np.linalg.norm(a.T @ a) * np.linalg.norm(b.T @ b) + 1e-12))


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
    held_group = lambda g: int(hashlib.sha256(f"{SEED}:{g}".encode()).hexdigest()[:8], 16) % 5 == 0
    fit = np.array([i for i in rows if not held_group(group[ids[i]])])
    held = np.array([i for i in rows if held_group(group[ids[i]])])
    with open(os.path.join(args.out, "ids.txt"), "w") as f:
        f.write("\n".join(ids) + "\n")
    earlier, zs, report = [], {}, []
    for view in ORDER:
        parts = HVIEWS[view]
        raw = np.concatenate([load(args.run, ids, w, n) for w, n in parts], axis=1)
        mean, std = raw[fit].mean(axis=0), raw[fit].std(axis=0)
        x = ((raw - mean) / np.where(std > 1e-9, std, 1.0)).astype(np.float32)
        model, held_obj, (held_ce, held_pen), epochs = train(x, y, fit, held, classes, earlier)
        name = f"hsic_{view}"
        weights = os.path.join(args.out, name + ".pt")
        torch.save({"state": model.state_dict(), "mean": mean, "std": std, "inputs": parts, "beta": BETA, "order": ORDER}, weights)
        z = encode(model, x)
        again = encode(model, x[:PROBE_ROWS])
        cka = {k: round(linear_cka(z[held], v[held]), 4) for k, v in zs.items()}
        write_reading(args.out, name, z, arm="arm3c", track="track-h", signal_kind="learned_encoder", model_sha256=sha256_file(weights), determinism=(digest(z), digest(again)),
                      extra={"view": view, "inputs": [n for _, n in parts], "objective": "cross-entropy + BETA * sum HSIC(z, earlier)", "beta": BETA, "earlier": list(zs),
                             "held_out_ce_nats": held_ce, "held_out_hsic": held_pen, "held_out_linear_cka_vs_earlier": cka, "epochs": epochs})
        report.append({"name": name, "inputs": raw.shape[1], "epochs": epochs, "held_out_ce_nats": round(held_ce, 4), "held_out_hsic": round(held_pen, 5), "max_cka_vs_earlier": max(cka.values()) if cka else None})
        earlier.append(torch.tensor(z))
        zs[name] = z
    prior = np.bincount(y[fit], minlength=classes) + 1.0
    print(json.dumps({"status": "track-h-code", "beta": BETA, "order": ORDER, "design_train_rows": len(rows), "fit_rows": len(fit), "held_out_rows": len(held),
                      "label_prior_loss_nats": round(float(-np.mean(np.log((prior / prior.sum())[y[held]]))), 4), "encoders": report}))


if __name__ == "__main__":
    main()
