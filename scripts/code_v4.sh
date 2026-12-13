#!/usr/bin/env bash
# ME-JEPA-Code.v4, phase by phase (plan #10, rulings D22-D24 in #3, predeclaration docs/predeclare_v4.md).
# Each phase is a fixed list of code_run.sh stages; nothing here decides anything. Usage: scripts/code_v4.sh <phase>
#   build     audit + cohort (at most 8 rows per function) + seal (SEAL_SEED from the drand round named in the
#             predeclaration), planted truths, every reading (syntax, static, exec, trace with reveal and fork replay),
#             baseline, collisions
#   arm3a     assay the deterministic candidates into panel arm3a              (at most 18 Eval-Certify shots; 14 spent)
#   arm3a-d26 the same candidates again under D26 (#3), after arm3a admitted one (at most 13 shots)
#   tracka    learned encoders and cross-fitted readers, assayed into arm3a    (at most 5 shots; 10 before D26)
#   trackc    two generations of the local 14B proposer into panel arm3b       (at most 4 shots per generation, 8 in all;
#             three and 12 before D26)
#   measure   kernel (concatenated, as predeclared; rank-fused beside it), Ward probe
#   selective the D22 calibration of arm3a on Eval-Certify                     (exactly 10 shots)
#   rehearse  dry run of every arm with the tier on Eval-Certify; Arm 1 on 40 Design-Train queries under the sealed settings
# The sealed split is opened by hand, once, after the rehearsal is posted:  CONFIRM=open-the-seal-once scripts/code_v4.sh sealed
set -euo pipefail
export DS=mejepa-code.v4 IMAGE=autosense-code-oracle:v4 PKG_ARGS="--exclude flakyfix weakfix" ORDER=weakest-first WORKERS=${WORKERS:-16}
export MODEL=var/models/qwen2.5-coder-14b-instruct-q4_k_m.gguf MODEL_SHA=c1e659736d89ac1065fb495330fb824d94001974a4bfa78e7270e43476a8d940 LLM_MIB=10500 LLM_CTX=16384
export BIN=target-v4/release KB=target-v4/release/autosense-run MAX_PER_FUNCTION=8 FORK_REPLAY=1 KERNEL_GRAPHS=rank-fused ARM1_PARALLEL=2 SELECTIVE=arm3a
export CEIL=${CEIL:-0.05}
RUN=var/run/$DS
S=scripts/code_run.sh
case "$1" in
build)
  [ -n "${SEAL_SEED:-}" ] || { echo "set SEAL_SEED to the value the predeclaration's drand rule gives"; exit 2; }
  $S cohort; $S truth; $S senses; $S trace; $S baseline ;;
build-from-trace)   # the rest of build, after a trace stage that stopped (2026-12-12: fork replay broke ten suites; see #3)
  # tqdm: with fork replay its suite times out; without, 2 of 159 tests fail under the tracer and the cap (1%) allows 1.
  # The cap stays. tqdm's 498 rows read as functions the tracer did not find (#3, D25).
  export NO_TRACE_OK=tqdm
  # sqlitedict: its suite passed under fork replay in the full run and failed in the determinism probe's repeat
  # (test_cancel_iterate; the package runs a background thread). Same rule as the other four: traced without fork replay.
  export NO_FORK=sqlitedict
  # senses again: the static and exec readings went with senses_a when it was cleared for a re-trace (2026-12-12, D25).
  $S senses; $S trace; $S baseline ;;
arm3a)
  MAX_SHOTS=18 $S sleep a ;;
arm3a-d26)
  # D26 (#3, 2026-12-13). arm3a spent 14 shots and admitted doctest alone; the 13 others were refused on a redundancy
  # interval of [0, 1] against it. Its report stays as written (sleep_arm3a_a.json); this one goes beside it.
  # Shots after D26, by the owner's choice: 14 spent + 13 here + 5 Track A + 8 Arm 3b + 10 calibration = 50.
  [ -f "$RUN/sleep_arm3a_a.json" ] && [ ! -e "$RUN/sleep_arm3a_a_d26.json" ] || { echo "needs arm3a's report, and no D26 report yet"; exit 2; }
  MAX_SHOTS=13 REPORT=$RUN/sleep_arm3a_a_d26.json $S sleep a ;;
tracka)
  $S tracka
  MAX_SHOTS=5 $S sleep t ;;
trackc)
  MAX_SHOTS=4 $S trackc 2 ;;
measure)
  $S kernel; $S gate ;;
selective)
  $S selective ;;
rehearse)
  $S dryrun; $S arm1try 40 ;;
sealed)
  $S sealed ;;
*) sed -n '2,13p' "$0"; exit 2 ;;
esac
