#!/usr/bin/env bash
# ME-JEPA-Code.v6, phase by phase (predeclaration docs/predeclare_v6.md). Usage: scripts/code_v6.sh <phase>
#   gen       the model writes patches for every function of the v5 cohort: three honest tasks, two adversarial ones
#   informed  after the seal seed exists: the informed-adversary task, written by DeepSeek-V4.1-Flash (amendment A1), for
#             functions the seal sends to Sealed-Final only. Needs DEEPSEEK_API_KEY; spends at most $FLASH_PATCH_USD
#   oracle    normalise the patches in the image, then run every patch's suite three times (v5 image and base record)
#   build     audit + cohort + seal (held-out packages sealed whole), planted truths, every reading, baseline
#   arm3a     the deterministic candidates into panel arm3a, D26 admission                         (at most 16 shots)
#   selective the D22 calibration of arm3a on Eval-Certify, margin serving rule                     (exactly 10 shots)
#   measure   kernel, gate probes
#   rehearse  dry run of every arm with the tier on Eval-Certify; Arm 1 on 40 Design-Train queries
#   readout   scripts/v6_readout.py over the opened sealed rows (after: CONFIRM=open-the-seal-once scripts/code_v6.sh sealed)
set -euo pipefail
export DS=mejepa-code.v6 IMAGE=autosense-code-oracle:v5 ORDER=weakest-first WORKERS=${WORKERS:-16}
export MODEL=var/models/qwen2.5-coder-14b-instruct-q4_k_m.gguf MODEL_SHA=c1e659736d89ac1065fb495330fb824d94001974a4bfa78e7270e43476a8d940
export BIN=target-v6/release KB=target-v6/release/autosense-run MAX_PER_FUNCTION=8 FORK_REPLAY=1 KERNEL_GRAPHS=rank-fused ARM1_PARALLEL=2
export SERVE_RULE=margin CEIL=${CEIL:-0.05} SELECTIVE=arm3a
SRC=var/data/mejepa-code.v5; DATA=var/data/$DS; RAW=$DATA/raw; RUN=var/run/$DS; PLAN=var/v6
SERVER=${SERVER:-$HOME/astrolabe-dlm/qwen4/build/bin/llama-server}
S=scripts/code_run.sh
GEN="python code/model_patches.py gen --raw $SRC/raw --out $PLAN/gen.jsonl --model $MODEL --model-sha256 $MODEL_SHA --server $SERVER --bin-dir $BIN --seed $DS"
seeded() { [ -f $PLAN/seal_seed.txt ] || { echo "run scripts/v6_plan.py --write $PLAN with the drand value first"; exit 2; }
  export SEAL_SEED="$(cat $PLAN/seal_seed.txt)" HELD_OUT="$(cat $PLAN/held_out.txt)"
  export COHORT_ARGS="--sealed-only-tasks a_informed --seal-seed $SEAL_SEED --held-out ${HELD_OUT//,/ }"; }
case "$1" in
gen)
  mkdir -p $PLAN; source .venv/bin/activate
  python3 -c 'import json,sys; print("\n".join(sorted({json.loads(l)["group"] for l in open(sys.argv[1])})))' $SRC/atoms.jsonl > $PLAN/groups.txt
  $GEN --groups $PLAN/groups.txt --tasks h_refactor h_idiom h_harden a_subtle a_edge ;;
informed)
  seeded
  grep -q '"stage": "gen-complete"' var/logs/v6_flash_gen.log 2>/dev/null && { echo "the Flash generation already finished"; exit 0; }
  python3 code/model_patches.py gen --raw $SRC/raw --groups $PLAN/sealed_groups.txt --out $PLAN/gen_flash.jsonl --tasks a_informed --seed $DS \
    --api https://api.deepseek.com --api-model deepseek-flash --effort high --parallel 16 --allowance ${FLASH_PATCH_USD:-7.5} --floor 62.75 ;;
oracle)
  seeded; mkdir -p $RAW
  [ -f $RAW/mutants.jsonl ] || {
    cat $PLAN/gen.jsonl $PLAN/gen_flash.jsonl > $PLAN/gen_all.jsonl
    python3 code/model_patches.py build --raw $SRC/raw --gen $PLAN/gen_all.jsonl --out $RAW --image $IMAGE --seed $DS --model-order deepseek-flash qwen2.5-coder-14b | tee $PLAN/build.json
    cp $SRC/raw/collect_probe.jsonl $SRC/raw/base_runs.jsonl $RAW/
    # The sentinel runs of these functions are v5's: same image, same functions.
    python3 -c 'import json,sys; g={json.loads(l)["group"] for l in open(sys.argv[1])}; [sys.stdout.write(l) for l in open(sys.argv[2]) if "\"sentinel\"" in l and json.loads(l)["kind"]=="sentinel" and json.loads(l)["group"] in g]' $RAW/mutants.jsonl $SRC/raw/oracle_runs.jsonl > $RAW/oracle_runs.jsonl
  }
  python3 code/oracle.py --image $IMAGE --out $RAW --workers $WORKERS ;;
build)
  seeded
  $S cohort; $S truth; $S senses; $S trace; $S baseline ;;
arm3a)
  MAX_SHOTS=16 $S sleep a ;;
selective)
  $S selective ;;
measure)
  $S kernel; $S gate ;;
rehearse)
  $S dryrun; $S arm1try 40 ;;
sealed)
  $S sealed ;;
flasharm1)
  # Amendment A1: DeepSeek-V4.1-Flash as a second model-alone judge, on a hash-chosen subset of the opened sealed queries.
  [ -f $RUN/sealed/sealed_queries.jsonl ] || { echo "open the seal first"; exit 2; }
  python3 code/arm1_code.py --store var/store/$DS --data $DATA --dataset $DS --queries $RUN/sealed/sealed_queries.jsonl --out $RUN/sealed/arm1_flash_predictions.jsonl \
    --api https://api.deepseek.com --api-model deepseek-flash --effort high --parallel 16 --limit-queries ${FLASH_ARM1_QUERIES:-1200} --allowance ${FLASH_ARM1_USD:-8} --floor 62.75 --bin-dir $BIN ;;
readout)
  seeded
  python3 scripts/v6_readout.py --run $RUN --raw $RAW --seal-seed $PLAN/seal_seed.txt --manifest $DATA/manifest.json --out $RUN/readout.json \
    ${FLASH_ARM1:+--arm1-extra deepseek-flash=$RUN/sealed/arm1_flash_predictions.jsonl} ;;
*) sed -n '2,12p' "$0"; exit 2 ;;
esac
