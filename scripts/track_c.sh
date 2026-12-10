#!/usr/bin/env bash
# Track C wake/sleep loop: G generations of (local-model wake -> assay sleep),
# each generation shown what the measurement said about the earlier ones.
# Usage: scripts/track_c.sh <store> <data> <dataset> <run-dir> <generations> [first-generation]
set -euo pipefail
STORE=$1; DATA=$2; DATASET=$3; RUN=$4; GENS=$5; FIRST=${6:-0}
MODEL=${MODEL:-var/models/qwen2.5-coder-7b-instruct-q4_k_m.gguf}
MODEL_SHA=${MODEL_SHA:-509287f78cb4d4cf6b3843734733b914b2c158e43e22a7f4bf5e963800894d3c}
SERVER=${SERVER:-/home/croyse/astrolabe-dlm/qwen4/build/bin/llama-server}
C=(--store "$STORE" --data "$DATA" --dataset "$DATASET")
for g in $(seq "$FIRST" $((GENS - 1))); do
  prior=(); props=()
  for p in $(seq 0 $((g - 1))); do prior+=("$RUN/sleep_arm3b_g$p.json"); props+=("$RUN/llm/gen_$p/proposals"); done
  extra=()
  if [ ${#prior[@]} -gt 0 ]; then extra=(--prior "${prior[@]}" --prior-proposals "${props[@]}"); fi
  python py/wake_llm.py "${C[@]}" --model "$MODEL" --model-sha256 "$MODEL_SHA" --server "$SERVER" \
    --collisions "$RUN/collisions.json" --generation "$g" --out "$RUN/llm/gen_$g" "${extra[@]}" > "$RUN/wake_arm3b_g$g.json"
  target/release/autosense-run assay-sleep "${C[@]}" --proposals "$RUN/llm/gen_$g/proposals" --panel "$RUN/panel/arm3b.json" \
    --planted-truth "$RUN/planted_truth.json" --report "$RUN/sleep_arm3b_g$g.json" > "$RUN/sleep_arm3b_g$g.summary.json"
  python3 - "$RUN" "$g" <<'PY'
import json, sys
run, g = sys.argv[1], sys.argv[2]
w = json.load(open(f"{run}/wake_arm3b_g{g}.json")); s = json.load(open(f"{run}/sleep_arm3b_g{g}.summary.json"))
print(json.dumps({"generation": int(g), "raw_lines": w["raw_lines"], "accepted": w["accepted"], "rejected": w["rejected"], "duplicates": w["duplicates"],
                  "proposer_gpu_mib_after_unload": w["proposer_gpu_mib_after_unload"], "admitted": s["admitted"], "panel": s["counts"],
                  "certified_bits_after": s["certified_bits_after"], "eval_shots_used": s["eval_shots_used"]}))
PY
done
