"""Arm 2: ten frozen instruments over the three shadows. No labels are read.

Each instrument is a frozen pretrained embedder applied to one serialisation of
the shadows, or the raw numeric shadow itself. Nothing is trained. Every atom
is embedded (a frozen transform of X); which rows an assay may use is decided
later by the role-checked loader, not here.

  python py/frozen_panel.py --data <cohort dir> --out <dir> [--probe NAME]
"""
import argparse
import os
import subprocess
import sys

os.environ.setdefault("HF_HUB_OFFLINE", "1")
os.environ.setdefault("TOKENIZERS_PARALLELISM", "false")

import numpy as np

sys.path.insert(0, os.path.dirname(__file__))
from common import PROBE_ROWS, digest, graph_text, read_shadows, sha256_tree, table_text, write_reading

# One atom per forward pass: a transform must be a pure function of its atom,
# and padding or length-sorted batching makes a reading depend on its batch.
BATCH = 1


def views(rows):
    text = [r["text"] for r in rows]
    table = [table_text(r) for r in rows]
    graph = [graph_text(r) for r in rows]
    return {"text": text, "table": table, "graph": graph, "all": [" | ".join(p) for p in zip(text, table, graph)]}


def snapshot(repo):
    """The one cached snapshot directory of `repo`; its name is the revision."""
    from huggingface_hub.constants import HF_HUB_CACHE
    root = os.path.join(HF_HUB_CACHE, "models--" + repo.replace("/", "--"), "snapshots")
    (rev,) = os.listdir(root)
    return os.path.join(root, rev)


def st_encoder(repo):
    from sentence_transformers import SentenceTransformer
    model = SentenceTransformer(repo, device="cuda")
    return lambda texts: model.encode(texts, batch_size=BATCH, convert_to_numpy=True, normalize_embeddings=True, show_progress_bar=False)


def static_encoder(repo):
    from model2vec import StaticModel
    model = StaticModel.from_pretrained(repo)
    return lambda texts: model.encode(texts)


def mean_pool_encoder(repo):
    import torch
    from transformers import AutoModel, AutoTokenizer
    tok = AutoTokenizer.from_pretrained(repo)
    model = AutoModel.from_pretrained(repo).eval().cuda()

    def encode(texts):
        out = []
        with torch.no_grad():
            for i in range(0, len(texts), BATCH):
                enc = tok(texts[i:i + BATCH], padding=True, truncation=True, max_length=128, return_tensors="pt").to("cuda")
                hidden = model(**enc).last_hidden_state
                mask = enc["attention_mask"].unsqueeze(-1).float()
                out.append(((hidden * mask).sum(1) / mask.sum(1)).float().cpu().numpy())
        return np.concatenate(out)
    return encode


# name -> (model repo or None, loader, view)
INSTRUMENTS = [
    ("raw_table", None, None, None),
    ("raw_graph", None, None, None),
    ("bge_small__text", "BAAI/bge-small-en-v1.5", st_encoder, "text"),
    ("bge_small__table", "BAAI/bge-small-en-v1.5", st_encoder, "table"),
    ("bge_small__graph", "BAAI/bge-small-en-v1.5", st_encoder, "graph"),
    ("bge_small__all", "BAAI/bge-small-en-v1.5", st_encoder, "all"),
    ("potion_32m__text", "minishlab/potion-base-32M", static_encoder, "text"),
    ("potion_32m__all", "minishlab/potion-base-32M", static_encoder, "all"),
    ("ettin_68m__all", "jhu-clsp/ettin-encoder-68m", mean_pool_encoder, "all"),
    ("modernbert_base__all", "answerdotai/ModernBERT-base", mean_pool_encoder, "all"),
]


def compute(name, rows):
    _, repo, loader, view = next(i for i in INSTRUMENTS if i[0] == name)
    if name == "raw_table":
        return np.array([r["table"] for r in rows], dtype=np.float32)
    if name == "raw_graph":
        return np.array([r["graph"] for r in rows], dtype=np.float32)
    return np.asarray(loader(repo)(views(rows)[view]), dtype=np.float32)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--data", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--probe")
    args = ap.parse_args()
    rows = read_shadows(args.data)
    if args.probe:
        # A fresh process recomputes the first rows; its digest must match.
        print(digest(compute(args.probe, rows[:PROBE_ROWS])))
        return
    os.makedirs(args.out, exist_ok=True)
    with open(os.path.join(args.out, "ids.txt"), "w") as f:
        f.write("\n".join(r["id"] for r in rows) + "\n")
    for name, repo, _, _ in INSTRUMENTS:
        arr = compute(name, rows)
        probe = subprocess.run([sys.executable, __file__, "--data", args.data, "--out", args.out, "--probe", name],
                               capture_output=True, text=True, check=True).stdout.strip()
        model_hash = sha256_tree(snapshot(repo)) if repo else "none:raw-shadow"
        body = write_reading(args.out, name, arr, arm="frozen-panel", track="frozen-panel", signal_kind="frozen_embedder",
                             model_sha256=model_hash, determinism=(digest(arr), probe), extra={"model": repo or "raw", "revision": os.path.basename(snapshot(repo)) if repo else None})
        print(name, arr.shape, "deterministic" if digest(arr) == probe else "NONDETERMINISTIC", body["source"]["sha256"][:12], flush=True)


if __name__ == "__main__":
    main()
