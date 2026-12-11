#!/usr/bin/env bash
# ME-JEPA-Code.v3, phase by phase. Each phase is a fixed list of code_run.sh stages;
# nothing here decides anything. Usage: scripts/code_v3.sh <phase>
#   build    audit + cohort + seal, planted truths, every reading (syntax, static, exec, trace, replay), baseline, collisions
#   arm3a    assay all deterministic candidates into panel arm3a
#   tracka   learned encoders, assayed into arm3a
#   trackc   three generations of the local 14B proposer into panel arm3b
#   noreplay the same candidates without any replay input, into panel arm3a_noreplay (last: it spends what eval shots remain)
#   measure  kernel, Ward probe, dry run of every arm
# The sealed split is opened by hand, once, after the dry run is posted:  CONFIRM=open-the-seal-once scripts/code_run.sh sealed
set -euo pipefail
export DS=mejepa-code.v3 IMAGE=autosense-code-oracle:v3 PKG_ARGS="--exclude flakyfix weakfix" ORDER=weakest-first WORKERS=${WORKERS:-20}
export MODEL=var/models/qwen2.5-coder-14b-instruct-q4_k_m.gguf MODEL_SHA=c1e659736d89ac1065fb495330fb824d94001974a4bfa78e7270e43476a8d940 LLM_MIB=10500 LLM_CTX=16384
export CEIL=${CEIL:-0.05}
RUN=var/run/$DS
S=scripts/code_run.sh
case "$1" in
build)
  $S cohort; $S truth; $S senses; $S trace; $S baseline ;;
arm3a)
  $S sleep a ;;
tracka)
  $S tracka
  $S sleep t ;;
trackc)
  $S trackc 3 ;;
noreplay)
  PANEL=$RUN/panel_n/arm3a_noreplay.json REPORT=$RUN/sleep_arm3a_noreplay_n.json $S sleep n
  PANEL=$RUN/panel_n/arm3a_noreplay.json REPORT=$RUN/sleep_arm3a_noreplay_tn.json $S sleep tn ;;
measure)
  $S kernel; $S gate; $S dryrun ;;
*) sed -n '2,9p' "$0"; exit 2 ;;
esac
