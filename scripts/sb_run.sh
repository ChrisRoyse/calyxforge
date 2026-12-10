#!/usr/bin/env bash
# One ShadowBox Arm-3a (symbolic) pass: wake on Design-Train, sleep on
# Design-Select and Eval-Certify. Usage: sb_run.sh <root> <dataset>
# <root> holds data/ (the cohort) and store/ (the sealed store).
set -euo pipefail
root=$1; dataset=$2
bin=target/release
n=$($bin/autosense-verify verify-seal --store "$root/store" --dataset "$dataset" --atoms "$root/data/atoms.jsonl" | python3 -c 'import json,sys; print(json.load(sys.stdin)["manifest"]["splits"]["eval-certify"]["n_groups"])')
mkdir -p "$root/run"
if [ ! -f "$root/run/planted_truth.json" ]; then
  python3 - "$n" > "$root/run/planted_truth.json" <<PY
import json, subprocess, sys
run = lambda *a: json.loads(subprocess.check_output(["python3", "scripts/planted_truth.py", *a]))
print(json.dumps({"outcome": run("6", "200000"), "identity": run(sys.argv[1], "20000")}))
PY
fi
cat "$root/run/planted_truth.json"; echo
$bin/autosense-run propose-wake --store "$root/store" --data "$root/data" --dataset "$dataset" --arm symbolic --budget 32 --out "$root/run/proposals/gen_0" | tee "$root/run/wake.json" | cut -c1-300; echo
$bin/autosense-run assay-sleep --store "$root/store" --data "$root/data" --dataset "$dataset" --proposals "$root/run/proposals/gen_0" --panel "$root/run/panel/symbolic.json" --planted-truth "$root/run/planted_truth.json" --report "$root/run/sleep_report.json"
$bin/autosense-verify verify-chain --store "$root/store"
$bin/autosense-verify counts --store "$root/store"
