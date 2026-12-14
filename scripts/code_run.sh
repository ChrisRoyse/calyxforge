#!/usr/bin/env bash
# ME-JEPA-Code.v2, stage by stage. Usage: scripts/code_run.sh <stage> [args]
#   cohort    audit the raw oracle record, build the cohort from valid atoms, seal it
#   truth     planted-control truths (label prior from Design-Train; identity alternatives from Eval-Certify item counts)
#   senses    compute the baseline sensors and the static and execution senses
#   baseline  frozen-panel verdict (Arm 2) and collision mining
#   sleep A   assay the instruments in run/senses_A into panel arm3a
#   tracka    learned encoders over the existing readings, into run/senses_t (then: sleep t)
#   trackc G  G generations of the local-model proposer into panel arm3b
#   trackh    learned encoders with an HSIC independence penalty, no ruler seated, into run/senses_h (then: sleep h
#             with PANEL=run/panel_c/arm3c.json; D27)
#   trace     the unpatched suite's trace and both replays, then their readings into run/senses_a (ruling D19),
#             and run/senses_n: the same candidates without any reading that runs patched code
set -euo pipefail
# Environment: DS (dataset name), RAWDIR (raw oracle record), PKG_ARGS (e.g. "--only a b" or "--exclude a b"),
# IMAGE, MODEL, MODEL_SHA, LLM_MIB, LLM_CTX (proposer), PANEL and REPORT (sleep: where the panel and its report go).
# v4 knobs (each defaults to the v3 behaviour): SEAL_SEED, MAX_PER_FUNCTION, FORK_REPLAY=1, MAX_SHOTS (per sleep),
# KB (kernel+ward binary), KERNEL_GRAPHS, ARM1_PARALLEL, SELECTIVE (arms with a D22 calibration).
# v6 knobs: COHORT_ARGS (extra build_cohort.py arguments), HELD_OUT (comma-separated packages sealed whole).
D=${DS:-mejepa-code.v2}; DATA=var/data/$D; RAW=${RAWDIR:-$DATA/raw}; STORE=var/store/$D; RUN=var/run/$D; IMAGE=${IMAGE:-autosense-code-oracle:v2}
BIN=${BIN:-target/release}; STORE=${STORE_DIR:-$STORE}; C=(--store "$STORE" --data "$DATA" --dataset "$D")
MODEL=${MODEL:-var/models/qwen2.5-coder-7b-instruct-q4_k_m.gguf}; MODEL_SHA=${MODEL_SHA:-509287f78cb4d4cf6b3843734733b914b2c158e43e22a7f4bf5e963800894d3c}
SERVER=${SERVER:-$HOME/astrolabe-dlm/qwen4/build/bin/llama-server}  # llama.cpp server binary; override with SERVER=
export HF_HOME=$PWD/var/hf HF_HUB_OFFLINE=1
mkdir -p "$RUN"
case "$1" in
cohort)
  $BIN/autosense audit-oracle --store "$STORE" --dataset "$D" --runs "$RAW" --docker-repeats 3 --mutation-check --out "$RUN/oracle_audits.jsonl" | tee "$RUN/oracle_audit.json"; echo
  python3 code/build_cohort.py --raw "$RAW" --audits "$RUN/oracle_audits.jsonl" --out "$DATA" --dataset "$D" ${PKG_ARGS:-} ${MAX_PER_FUNCTION:+--max-per-function $MAX_PER_FUNCTION} ${COHORT_ARGS:-}; echo
  $BIN/autosense seal-splits --store "$STORE" --dataset "$D" --atoms "$DATA/atoms.jsonl" --seed "${SEAL_SEED:-$D-seal-20261210}" ${HELD_OUT:+--held-out $HELD_OUT} | cut -c1-900; echo
  ;;
truth)
  python3 - "$STORE" "$DATA" "$D" "$BIN" > "$RUN/planted_truth.json" <<'PY'
import collections, json, subprocess, sys
store, data, ds, bindir = sys.argv[1:5]
ids = lambda role, split: set(json.loads(subprocess.check_output([bindir + "/autosense", "read-split", "--store", store, "--dataset", ds, "--role", role, "--split", split]))["ids"])
train, ev = ids("proposer", "design-train"), ids("certifier", "eval-certify")
group = {a["id"]: a["group"] for a in map(json.loads, open(data + "/atoms.jsonl"))}
prior, items = collections.Counter(), collections.Counter()
for a in map(json.loads, open(data + "/anchors.jsonl")):
    if a["id"] in train:
        prior[a["y"]] += 1
    if a["id"] in ev:
        items[(group[a["id"]], a["item"])] += 1
k = max(prior) + 1
n_items = sum(1 for v in items.values() if v >= 2)
run = lambda *a: json.loads(subprocess.check_output(["python3", "scripts/planted_truth.py", *a]))
out = {"outcome": run("--prior", ",".join(str(prior[c] + 1) for c in range(k)), "200000"), "identity": run(str(n_items), "20000")}
out["outcome"]["note"] = "label prior taken from Design-Train counts (add-one)"
print(json.dumps(out))
PY
  cut -c1-600 "$RUN/planted_truth.json"; echo
  ;;
senses)
  source .venv/bin/activate
  python code/make_senses.py --data "$DATA" --image $IMAGE --out "$RUN/syntax" --family syntax
  python code/make_senses.py --data "$DATA" --image $IMAGE --out "$RUN/senses_a" --family static
  python code/make_senses.py --data "$DATA" --raw "$RAW" --image $IMAGE --out "$RUN/senses_a" --family exec --workers 20
  ;;
baseline)
  $BIN/autosense-run baseline-verdict "${C[@]}" --proposals "$RUN/syntax" --report "$RUN/baseline_report.json" | cut -c1-1500; echo
  $BIN/autosense-run mine-collisions "${C[@]}" --panel "$RUN/syntax" --out "$RUN/collisions.json" | cut -c1-400; echo
  ;;
sleep)
  $BIN/autosense-run assay-sleep "${C[@]}" --proposals "$RUN/senses_$2" --panel "${PANEL:-$RUN/panel/arm3a.json}" --planted-truth "$RUN/planted_truth.json" --report "${REPORT:-$RUN/sleep_arm3a_$2.json}" ${ORDER:+--order $ORDER} ${MAX_SHOTS:+--max-shots $MAX_SHOTS}; echo
  ;;
trace)
  source .venv/bin/activate
  for st in trace replay entry; do python code/make_trace.py --data "$DATA" --raw "$RAW" --image $IMAGE --out "$DATA/trace" --stage $st --workers "${WORKERS:-14}" ${FORK_REPLAY:+--fork-replay} ${NO_TRACE_OK:+--no-trace-ok $NO_TRACE_OK} ${NO_FORK:+--no-fork $NO_FORK}; done
  python scripts/check_replay.py "$DATA/trace"
  python code/make_senses.py --data "$DATA" --raw "$RAW" --image $IMAGE --out "$RUN/senses_a" --family trace --trace "$DATA/trace" --workers "${WORKERS:-14}"
  # The no-replay candidate set: everything in senses_a except readings that run patched code.
  mkdir -p "$RUN/senses_n"; cp "$RUN/senses_a/ids.txt" "$RUN/senses_n/"
  for j in "$RUN"/senses_a/*.json; do
    python3 -c 'import json,sys; s=json.load(open(sys.argv[1]))["source"]; sys.exit(0 if s["track"] in ("differential-replay","sandboxed-execution") else 1)' "$j" && continue
    n=$(basename "$j" .json); cp "$j" "$RUN/senses_a/$n.f32" "$RUN/senses_n/"
  done
  ls "$RUN/senses_n" | xargs echo
  ;;
tracka)
  source .venv/bin/activate
  python code/track_a_code.py "${C[@]}" --run "$RUN" --out "$RUN/senses_t" --bin-dir "$BIN"; echo
  # For the no-replay panel: the encoders none of whose inputs ran patched code.
  if [ -d "$RUN/senses_n" ]; then
    mkdir -p "$RUN/senses_tn"; cp "$RUN/senses_t/ids.txt" "$RUN/senses_tn/"
    for j in "$RUN"/senses_t/learned_*.json "$RUN"/senses_t/contrastive_*.json; do
      [ -f "$j" ] || continue
      python3 -c 'import json,sys; b=json.load(open(sys.argv[1])); bad={"replay_kind","replay_breadth","entry_kind","entry_breadth","exec_diff","doctest"}; sys.exit(0 if bad & set(b["inputs"]) else 1)' "$j" && continue
      n=$(basename "$j" .json); cp "$j" "$RUN/senses_t/$n.f32" "$RUN/senses_tn/"
    done
    ls "$RUN/senses_tn" | xargs echo
  fi
  ;;
trackh)
  source .venv/bin/activate
  python code/track_hsic.py "${C[@]}" --run "$RUN" --out "$RUN/senses_h" --bin-dir "$BIN"; echo
  ;;
trackc)
  source .venv/bin/activate
  for g in $(seq "${3:-0}" $(($2 - 1))); do
    prior=(); props=()
    for p in $(seq 0 $((g - 1))); do prior+=("$RUN/sleep_arm3b_g$p.json"); props+=("$RUN/llm/gen_$p/proposals"); done
    extra=(); [ ${#prior[@]} -gt 0 ] && extra=(--prior "${prior[@]}" --prior-proposals "${props[@]}")
    [ -d "$DATA/trace" ] && extra+=(--trace "$DATA/trace" --collisions "$RUN/collisions.json" --calls 8 --per-call 4 --context "${LLM_CTX:-16384}" --need-mib "${LLM_MIB:-7000}")
    python code/wake_code.py "${C[@]}" --image $IMAGE --model $MODEL --model-sha256 $MODEL_SHA --server $SERVER --generation "$g" --out "$RUN/llm/gen_$g" --bin-dir "$BIN" "${extra[@]}" | tee "$RUN/wake_arm3b_g$g.json" | cut -c1-700; echo
    $BIN/autosense-run assay-sleep "${C[@]}" --proposals "$RUN/llm/gen_$g/proposals" --panel "$RUN/panel_b/arm3b.json" --planted-truth "$RUN/planted_truth.json" --report "$RUN/sleep_arm3b_g$g.json" ${ORDER:+--order $ORDER} ${MAX_SHOTS:+--max-shots $MAX_SHOTS} | cut -c1-500; echo
  done
  ;;
kernel|gate|dryrun|arm1try|sealed|selective|selprobe)
  # These need the binary built with the kernel and ward features.
  KB=${KB:-target-kernel/release/autosense-run}
  ARMS="arm2=$RUN/syntax:unadmitted"
  [ -f "$RUN/panel/arm3a.json" ] && ARMS="arm3a=$RUN/panel/arm3a.json,$ARMS"
  [ -f "$RUN/panel_b/arm3b.json" ] && ARMS="$ARMS,arm3b=$RUN/panel_b/arm3b.json"
  [ -f "$RUN/panel_n/arm3a_noreplay.json" ] && ARMS="$ARMS,arm3a_noreplay=$RUN/panel_n/arm3a_noreplay.json"
  [ -f "$RUN/panel_c/arm3c.json" ] && ARMS="$ARMS,arm3c=$RUN/panel_c/arm3c.json"
  ARM1=". .venv/bin/activate; python code/arm1_code.py --store $STORE --data $DATA --dataset $D --model $MODEL --model-sha256 $MODEL_SHA --server $SERVER --parallel ${ARM1_PARALLEL:-6} --bin-dir $BIN"
  case "$1" in
  # The PRD's test is "kernel fraction strictly decreases after admitting invented senses": the 9 form-only
  # baseline sensors (Arm 2's frozen panel, unadmitted) are the before; every admitted panel is an after.
  kernel) $KB measure-kernel "${C[@]}" --panel "$RUN/syntax" --report "$RUN/kernel_baseline.json" | cut -c1-600; echo
    for p in panel/arm3a panel_b/arm3b panel_n/arm3a_noreplay panel_c/arm3c; do [ ! -f "$RUN/$p.json" ] || { $KB measure-kernel "${C[@]}" --panel "$RUN/$p.json" --report "$RUN/kernel_$(basename $p).json" | cut -c1-600; echo; }; done
    # The rank-fused graph, reported beside the predeclared concatenated one.
    for g in ${KERNEL_GRAPHS:-}; do
      $KB measure-kernel "${C[@]}" --panel "$RUN/syntax" --graph $g --report "$RUN/kernel_baseline_$g.json" | cut -c1-300; echo
      for p in panel/arm3a panel_b/arm3b panel_c/arm3c; do [ ! -f "$RUN/$p.json" ] || { $KB measure-kernel "${C[@]}" --panel "$RUN/$p.json" --graph $g --report "$RUN/kernel_$(basename $p)_$g.json" | cut -c1-300; echo; }; done
    done
    # Module 5: the kernel after each admitted sense of Arm 3a, in admission order.
    # The prefixes are not frozen panels, so they live outside panel*/ (verify-fsv treats every file there
    # as one); the reading files are linked in, because a panel's readings resolve beside it.
    if [ -f "$RUN/panel/arm3a.json" ]; then
      PX=$RUN/kernel_prefix; mkdir -p "$PX"
      for f in "$RUN"/panel/*; do case "$f" in *.json) ;; *) ln -sfn "../panel/$(basename "$f")" "$PX/";; esac; done
      n=$(python3 -c 'import json,sys; p=json.load(open(sys.argv[1]))["panel"]; [json.dump({"panel": p[:i]}, open(f"{sys.argv[2]}/after_{i:02d}.json", "w")) for i in range(1, len(p))]; print(len(p) - 1)' "$RUN/panel/arm3a.json" "$PX")
      for i in $(seq 1 "$n"); do k=$(printf %02d "$i"); $KB measure-kernel "${C[@]}" --panel "$PX/after_$k.json" --report "$RUN/kernel_arm3a_after_$k.json" | cut -c1-300; echo; done
    fi ;;
  gate) for p in panel/arm3a panel_b/arm3b panel_n/arm3a_noreplay panel_c/arm3c; do [ ! -f "$RUN/$p.json" ] || { $KB gate-probe "${C[@]}" --arm "$(basename $p)=$RUN/$p.json" --report "$RUN/gate_$(basename $p).json" | cut -c1-900; echo; }; done ;;
  dryrun) $KB dry-run-arms "${C[@]}" --arms "$ARMS" ${CEIL:+--accept-error-ceiling $CEIL} ${SELECTIVE:+--selective $SELECTIVE} --report "$RUN/dry_run.json" | cut -c1-1500; echo ;;
  selprobe) # Design splits only (no shot): the D22 procedure with Design-Select standing in for Eval-Certify, per arm.
    for p in panel/arm3a panel_c/arm3c; do [ ! -f "$RUN/$p.json" ] || { $KB selective-probe "${C[@]}" --arm "$(basename $p)=$RUN/$p.json" --report "$RUN/selprobe_$(basename $p).json" | cut -c1-900; echo; }; done ;;
  selective) # D22 calibration, once per arm: CALIBRATION_SHOTS Eval-Certify shots each.
    for a in ${SELECTIVE//,/ }; do p=$(python3 -c 'import sys; print({"arm3a": "panel/arm3a", "arm3b": "panel_b/arm3b", "arm3c": "panel_c/arm3c"}[sys.argv[1]])' $a)
      $KB selective-calibrate "${C[@]}" --arm "$a=$RUN/$p.json" --report "$RUN/selective_$a.json" | cut -c1-900; echo; done ;;
  arm1try)
    $BIN/autosense read-split --store "$STORE" --dataset "$D" --role proposer --split design-train | python3 -c 'import json,sys; [print(json.dumps({"id": i})) for i in json.load(sys.stdin)["ids"][:int(sys.argv[1])]]' "${2:-12}" > "$RUN/arm1_try_queries.jsonl"
    bash -c "$ARM1 --queries $RUN/arm1_try_queries.jsonl --out $RUN/arm1_try.jsonl"; head -c 600 "$RUN/arm1_try.jsonl"; echo ;;
  sealed)
    [ "${CONFIRM:-}" = "open-the-seal-once" ] || { echo "set CONFIRM=open-the-seal-once; this is irreversible"; exit 2; }
    mkdir -p "$RUN/sealed"
    $KB open-sealed-test "${C[@]}" --arms "$ARMS" --arm1-cmd "$ARM1 --queries \$QUERIES --out \$OUT" ${CEIL:+--accept-error-ceiling $CEIL} ${SELECTIVE:+--selective $SELECTIVE} --out "$RUN/sealed" --confirm-single-use | cut -c1-3000; echo ;;
  esac
  ;;
*) sed -n '2,9p' "$0"; exit 2 ;;
esac
