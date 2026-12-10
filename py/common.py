"""Shared helpers for the Python bridge: reading shadows, writing readings.

A reading file is little-endian float32 rows in the order of ids.txt. The
proposal JSON next to it is what `autosense-run assay-sleep` loads; it carries
the SHA-256 of the reading file, of the model weights, and the digests of two
separate inference runs over the first 64 atoms (the determinism probe).
"""
import hashlib
import json
import os
import subprocess
import sys

import numpy as np

PROBE_ROWS = 64


def read_shadows(data_dir):
    rows = [json.loads(l) for l in open(os.path.join(data_dir, "shadows.jsonl"))]
    return rows


def split_ids(store, dataset, role, split, bin_dir="target/release"):
    """Atom ids of one split, through the role-checked CLI. Refusals propagate."""
    out = subprocess.run([os.path.join(bin_dir, "autosense"), "read-split", "--store", store, "--dataset", dataset,
                          "--role", role, "--split", split], capture_output=True, text=True)
    if out.returncode != 0:
        sys.stderr.write(out.stderr)
        raise SystemExit(out.returncode)
    return json.loads(out.stdout)["ids"]


def table_text(r):
    return "table: " + " ".join(f"{v:.2f}" for v in r["table"])


def graph_text(r):
    d, c, t, o = r["graph"]
    return f"graph: degree {d}, cycles {c}, triangles {t}, other {o}"


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def sha256_tree(path):
    """SHA-256 over the sorted (relative path, file hash) pairs under `path`."""
    h = hashlib.sha256()
    for root, _, files in sorted(os.walk(path, followlinks=True)):
        for name in sorted(files):
            full = os.path.join(root, name)
            h.update(os.path.relpath(full, path).encode())
            h.update(sha256_file(full).encode())
    return h.hexdigest()


def digest(arr):
    return hashlib.sha256(np.ascontiguousarray(arr[:PROBE_ROWS], dtype="<f4").tobytes()).hexdigest()


def write_reading(out_dir, name, arr, *, arm, track, signal_kind, model_sha256, determinism, extra=None):
    arr = np.ascontiguousarray(arr, dtype="<f4")
    assert np.isfinite(arr).all(), f"{name}: non-finite reading"
    path = os.path.join(out_dir, f"{name}.f32")
    arr.tofile(path)
    body = {"arm": arm, "source": {
        "kind": "embedding", "name": name, "track": track, "signal_kind": signal_kind,
        "file": f"{name}.f32", "ids_file": "ids.txt", "cols": int(arr.shape[1]),
        "sha256": sha256_file(path), "model_sha256": model_sha256, "determinism": list(determinism)}}
    ids = os.path.join(out_dir, "ids.txt")
    if os.path.exists(ids):
        body["source"]["ids_sha256"] = sha256_file(ids)
    if extra:
        body.update(extra)
    with open(os.path.join(out_dir, f"{name}.json"), "w") as f:
        json.dump(body, f, indent=1)
    return body
