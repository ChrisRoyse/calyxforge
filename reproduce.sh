#!/usr/bin/env bash
# One-command re-derivation of what this repository claims.
#
#   ./reproduce.sh verify-autosense            verify every finished bundle under var/
#   ./reproduce.sh verify-autosense --build    rebuild the binaries and rerun the test suite first
#
# What it does, in order, and stops at the first failure:
#   1. (--build) cargo build + cargo test from the pinned Cargo.lock
#   2. the ShadowBox cohort is regenerated from its seed and compared, file by file, with the sealed one
#   3. the local model file is hashed and compared with the pin, if the file is present
#   4. for every bundle: autosense-run verify-fsv (hashes, seal, ledger chain, shots, panels, sealed Merkle root)
#   5. for every bundle: scripts/verify_fsv.sh (the ten typed-refusal edge cases; the bundle must not change)
#   6. the sealed tables are printed from the verified verdict files
# It never opens a store for writing and never opens a sealed split.
set -euo pipefail
cd "$(dirname "$0")"
MODE=${1:-}; BUILD=${2:-}
[ "$MODE" = "verify-autosense" ] || { sed -n '2,14p' "$0"; exit 2; }
BIN=target/release
MODEL=var/models/qwen2.5-coder-7b-instruct-q4_k_m.gguf
MODEL_SHA=509287f78cb4d4cf6b3843734733b914b2c158e43e22a7f4bf5e963800894d3c
step() { printf '\n== %s\n' "$*"; }

if [ "$BUILD" = "--build" ]; then
  step "build and test from the pinned lockfile"
  cargo build --release --locked --workspace --exclude autosense-kernel --exclude autosense-ward
  cargo test --release --locked --workspace --exclude autosense-kernel --exclude autosense-ward 2>&1 | grep -E "^test result|FAILED|panicked" | sort | uniq -c
fi

if [ -f var/data/shadowbox.v1/manifest.json ]; then
  step "regenerate ShadowBox.v1 from its seed and compare with the sealed cohort"
  T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
  python3 - "$T/gen" <<'PY'
import json, subprocess, sys
m = json.load(open("var/data/shadowbox.v1/manifest.json"))
subprocess.check_call(["target/release/shadowbox-gen", "--out", sys.argv[1], "--seed", str(m["seed"]), "--trajectories", str(m["trajectories"]), "--decoy-trajectories", str(m["decoy_trajectories"])], stdout=subprocess.DEVNULL)
new = json.load(open(sys.argv[1] + "/manifest.json"))["sha256"]
bad = [f for f in m["sha256"] if new.get(f) != m["sha256"][f]]
print(json.dumps({"files": len(m["sha256"]), "differ": bad}))
sys.exit(1 if bad else 0)
PY
fi

if [ -f "$MODEL" ]; then
  step "local model against its pin"
  got=$(sha256sum "$MODEL" | cut -d' ' -f1)
  [ "$got" = "$MODEL_SHA" ] && echo "model sha256 matches $MODEL_SHA" || { echo "MODEL HASH MISMATCH: $got"; exit 1; }
else
  step "local model file not present; its pin is $MODEL_SHA (needed only to rerun the LLM arms, not to verify)"
fi

for store in var/store/*/; do
  ds=$(basename "$store"); data=var/data/$ds; run=var/run/$ds
  [ -f "$data/manifest.json" ] && [ -d "$run/panel" ] || continue
  step "$ds: read-only verification"
  $BIN/autosense-run verify-fsv --store "$store" --data "$data" --dataset "$ds" --run "$run" | python3 -c '
import json, sys
v = json.load(sys.stdin)
print(v["status"], "-", v["checks"], "checks,", v["failed"], "failed; sealed consumed:", v["sealed_consumed"])
for c in v["results"]:
    print("  ok  " if c["ok"] else "  FAIL", c["check"])'
  step "$ds: edge cases (typed refusals; bundle must be unchanged)"
  raw=""; [ -d "$data/raw" ] && raw="$data/raw"; [ -z "$raw" ] && [ -d var/data/mejepa-code.v2/raw ] && raw=var/data/mejepa-code.v2/raw
  bash scripts/verify_fsv.sh "$store" "$data" "$ds" "$run" $raw
  if [ -f "$run/sealed/sealed_verdict.json" ]; then
    step "$ds: sealed table (from the verified verdict file)"
    python3 - "$run/sealed/sealed_verdict.json" <<'PY'
import json, sys
v = json.load(open(sys.argv[1]))
print(f"rows {v['rows']}  merkle root {v['merkle_root']}")
print(f"{'arm':7} {'senses':>6} {'accuracy':>9} {'interval':>19} {'ECE':>7} {'bits':>8}  gate")
for a in v["arms"]:
    acc, s = a["accuracy"], a.get("sufficiency")
    gate = "no gate" if a["arm"] == "arm1" else (a["gate"].get("regime") or a["gate"].get("code"))
    print(f"{a['arm']:7} {a['admitted_senses']:>6} {acc['mean']:>9.4f} {'[%.4f, %.4f]' % (acc['lower'], acc['upper']):>19} {a['ece']:>7.4f} {(('%.4f' % s['certified_bits']) if s else 'n/a'):>8}  {gate}")
PY
  fi
done
step "all checks passed"
