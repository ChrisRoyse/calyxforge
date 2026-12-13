#!/usr/bin/env bash
# ME-JEPA-Code.v5, phase by phase (predeclaration docs/predeclare_v5.md). Each phase is a fixed list of code_run.sh
# stages; nothing here decides anything. Usage: scripts/code_v5.sh <phase>
#   oracle    the full oracle record on the v5 image (probe and base already run with --through base; resumable)
#   build     audit + cohort (at most 8 rows per function) + seal (SEAL_SEED from the drand round named in the
#             predeclaration), planted truths, every reading (syntax, static, exec, trace with reveal and fork replay),
#             baseline, collisions
#   arm3a     the deterministic candidates into panel arm3a, D26 admission rule from the start   (at most 16 shots)
#   tracka    learned encoders and cross-fitted readers, assayed into arm3a                       (at most 5 shots)
#   arm3c     HSIC-penalised learned encoders (beta 1.5), no ruler seated, into panel arm3c      (at most 10 shots)
#   choose    design-only probes of both arms; scripts/choose_arm_v5.py names the calibrated arm  (no shot)
#   selective the D22 calibration of the chosen arm on Eval-Certify, v5 serving rule              (exactly 10 shots)
#   measure   kernel (concatenated; rank-fused beside it), gate probes
#   rehearse  dry run of every arm with the tier on Eval-Certify; Arm 1 on 40 Design-Train queries
# The sealed split is opened once, after the rehearsal is posted:  CONFIRM=open-the-seal-once scripts/code_v5.sh sealed
set -euo pipefail
export DS=mejepa-code.v5 IMAGE=autosense-code-oracle:v5 PKG_ARGS="--exclude flakyfix weakfix" ORDER=weakest-first WORKERS=${WORKERS:-16}
export MODEL=var/models/qwen2.5-coder-14b-instruct-q4_k_m.gguf MODEL_SHA=c1e659736d89ac1065fb495330fb824d94001974a4bfa78e7270e43476a8d940 LLM_MIB=10500 LLM_CTX=16384
export BIN=target-opt/release KB=target-opt/release/autosense-run MAX_PER_FUNCTION=8 FORK_REPLAY=1 KERNEL_GRAPHS=rank-fused ARM1_PARALLEL=2
export SERVE_RULE=margin CEIL=${CEIL:-0.05}
RUN=var/run/$DS
S=scripts/code_run.sh
[ -f "$RUN/arm_choice.json" ] && export SELECTIVE=$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["chosen"])' "$RUN/arm_choice.json")
case "$1" in
oracle)
  python3 code/oracle.py --image $IMAGE --out var/data/$DS/raw --workers $WORKERS ;;
build)
  [ -n "${SEAL_SEED:-}" ] || { echo "set SEAL_SEED to the value the predeclaration's drand rule gives"; exit 2; }
  $S cohort; $S truth; $S senses; $S trace; $S baseline ;;
arm3a)
  MAX_SHOTS=16 $S sleep a ;;
tracka)
  $S tracka
  MAX_SHOTS=5 $S sleep t ;;
arm3c)
  $S trackh
  PANEL=$RUN/panel_c/arm3c.json REPORT=$RUN/sleep_arm3c_h.json MAX_SHOTS=10 $S sleep h ;;
choose)
  [ ! -f "$RUN/arm_choice.json" ] || { echo "the arm is already chosen: $(cat $RUN/arm_choice.json)"; exit 2; }
  $S selprobe
  python3 scripts/choose_arm_v5.py "$RUN"; cat "$RUN/arm_choice.json" ;;
selective)
  [ -n "${SELECTIVE:-}" ] || { echo "run the choose phase first"; exit 2; }
  $S selective ;;
measure)
  $S kernel; $S gate ;;
rehearse)
  $S dryrun; $S arm1try 40 ;;
sealed)
  $S sealed ;;
*) sed -n '2,15p' "$0"; exit 2 ;;
esac
