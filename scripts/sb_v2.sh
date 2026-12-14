#!/usr/bin/env bash
# ShadowBox.v2 (docs/predeclare_sb2.md): a fresh world whose generator seed and split seal come from one drand
# round, a learned-only arm (Track A, py/track_a.py, unchanged since ShadowBox.v1) seated weakest-first, the frozen
# panel as Arm 2, the decoy refusal, then one sealed opening.
#   SEAL_SEED=... scripts/sb_v2.sh world|arm2|learned|measure|decoy|rehearse
#   CONFIRM=open-the-seal-once SEAL_SEED=... scripts/sb_v2.sh sealed
set -euo pipefail
cd "$(dirname "$0")/.."
: "${SEAL_SEED:?SEAL_SEED is set from the drand round of predeclare_sb2.md section 2}"
DS=shadowbox.v2
DATA=var/data/$DS
STORE=var/store/$DS
DSTORE=var/store/$DS.decoy
RUN=var/run/$DS
PY=.venv/bin/python
BIN=target-opt/release
export HF_HOME=$PWD/var/hf HF_HUB_OFFLINE=1
C="--store $STORE --data $DATA --dataset $DS"
# The generator seed: the first 16 hex digits of the drand randomness, read as an unsigned 64-bit integer.
GEN_SEED=$(python3 -c "import sys; print(int(sys.argv[1].split('|')[3][:16], 16))" "$SEAL_SEED")
mkdir -p "$RUN"
case "${1:-}" in
world)
  [ -e "$DATA" ] && { echo "refusing: $DATA exists"; exit 2; }
  target/release/shadowbox-gen --out "$DATA" --seed "$GEN_SEED"
  target/release/autosense seal-splits --store "$STORE" --dataset $DS --atoms $DATA/atoms.jsonl --seed "$SEAL_SEED" > $RUN/seal.json
  target/release/autosense seal-splits --store "$DSTORE" --dataset $DS.decoy --atoms $DATA/decoy/atoms.jsonl --seed "$SEAL_SEED|decoy" > $RUN/seal_decoy.json
  python3 scripts/shadowbox_check.py "$DATA" > $RUN/shadowbox_check.json
  n=$($BIN/autosense-verify verify-seal --store $STORE --dataset $DS --atoms $DATA/atoms.jsonl | python3 -c 'import json,sys; print(json.load(sys.stdin)["splits"]["eval-certify"]["n_groups"])')
  python3 - "$n" > $RUN/planted_truth.json <<'PY'
import json, subprocess, sys
run = lambda *a: json.loads(subprocess.check_output(["python3", "scripts/planted_truth.py", *a]))
print(json.dumps({"outcome": run("6", "200000"), "identity": run(sys.argv[1], "20000")}))
PY
  cat $RUN/seal.json; echo; cat $RUN/shadowbox_check.json ;;
arm2)
  $PY py/frozen_panel.py --data $DATA --out $RUN/frozen
  $BIN/autosense-run baseline-verdict $C --proposals $RUN/frozen --report $RUN/baseline_report.json ;;
learned)
  $PY py/track_a.py --data $DATA --store $STORE --dataset $DS --out $RUN/tracka
  $BIN/autosense-run assay-sleep $C --proposals $RUN/tracka --panel $RUN/panel_learned.json --planted-truth $RUN/planted_truth.json --report $RUN/sleep_learned.json --order weakest-first
  # verify-fsv reads panels from run/panel*/ with their reading files beside them (fixed after the v2 run; see report_sb2 §3).
  mkdir -p $RUN/panel && cp $RUN/panel_learned.json $RUN/panel/learned.json && cp $RUN/tracka/ids.txt $RUN/tracka/*.f32 $RUN/panel/ ;;
measure)
  $BIN/autosense-run measure-kernel $C --panel $RUN/panel_learned.json --report $RUN/kernel_learned.json
  $BIN/autosense-run measure-kernel $C --panel $RUN/frozen --report $RUN/kernel_frozen.json
  $BIN/autosense-run gate-probe $C --arm learned=$RUN/panel_learned.json --report $RUN/gate_learned.json ;;
decoy)
  $PY py/apply_frozen.py --encoders $RUN/tracka --panel $RUN/panel_learned.json --data $DATA/decoy --out $RUN/decoy_learned
  $BIN/autosense-run baseline-verdict --store $DSTORE --data $DATA/decoy --dataset $DS.decoy --proposals $RUN/decoy_learned --report $RUN/decoy_report.json ;;
rehearse)
  $BIN/autosense-run dry-run-arms $C --arms learned=$RUN/panel_learned.json,arm2=$RUN/frozen:unadmitted --accept-error-ceiling 0.01 --report $RUN/dry_run.json ;;
sealed)
  [ "${CONFIRM:-}" = open-the-seal-once ] || { echo "set CONFIRM=open-the-seal-once"; exit 2; }
  $BIN/autosense-run open-sealed-test $C --arms learned=$RUN/panel_learned.json,arm2=$RUN/frozen:unadmitted --accept-error-ceiling 0.01 --out $RUN/sealed --confirm-single-use ;;
*) sed -n '2,6p' "$0"; exit 2 ;;
esac
