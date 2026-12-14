#!/usr/bin/env bash
# ME-JEPA-Code.v6, phase by phase (predeclaration docs/predeclare_v6.md). Usage: scripts/code_v6.sh <phase>
#   gen       the model writes patches for every function of the v5 cohort: three honest tasks, two adversarial ones
#   informed  after the seal seed exists: the informed-adversary task, for functions the seal sends to Sealed-Final only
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
  seeded; source .venv/bin/activate
  $GEN --groups $PLAN/sealed_groups.txt --tasks a_informed ;;
oracle)
  seeded; mkdir -p $RAW
  [ -f $RAW/mutants.jsonl ] || {
    python3 code/model_patches.py build --raw $SRC/raw --gen $PLAN/gen.jsonl --out $RAW --image $IMAGE --seed $DS | tee $PLAN/build.json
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
readout)
  seeded
  python3 scripts/v6_readout.py --run $RUN --raw $RAW --held-out "$HELD_OUT" --out $RUN/readout.json ;;
*) sed -n '2,12p' "$0"; exit 2 ;;
esac
