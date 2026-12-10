#!/usr/bin/env bash
# The PRD's ten edge cases (section 8.2), each expected to end in a named typed
# refusal, run against a finished bundle WITHOUT changing it.
#
# Usage: scripts/verify_fsv.sh <store> <data> <dataset> <run-dir> [code-raw-dir]
#
# How "without changing it" is kept: commands that open a store for writing are
# pointed at a throw-away copy; the real bundle is only read. A listing of
# every file (path, size, mtime, sha256) is taken before and after and must be
# identical. Cases 5-7 are properties of the assay itself and are shown by the
# named tests, which build their own worlds.
set -uo pipefail
STORE=$1; DATA=$2; DS=$3; RUN=$4; RAW=${5:-}
BIN=target/release
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
listing() { find "$STORE" "$DATA" "$RUN" -type f -print0 | sort -z | xargs -0 sha256sum; find "$STORE" "$DATA" "$RUN" -type f -printf '%p %s %T@\n' | sort; }
listing > "$T/before"
cp -r "$STORE" "$T/store"
pass=0; fail=0
expect() { # case, wanted substring, actual output
  if printf '%s' "$3" | grep -q -- "$2"; then pass=$((pass+1)); printf 'ok    %-58s %s\n' "$1" "$2"
  else fail=$((fail+1)); printf 'FAIL  %-58s wanted %s, got: %s\n' "$1" "$2" "$(printf '%s' "$3" | tail -c 300)"; fi
}
C=(--data "$DATA" --dataset "$DS")

out=$($BIN/autosense-run propose-wake --store "$T/store" "${C[@]}" --arm symbolic --budget 4 --out "$T/p1" --split eval-certify 2>&1)
expect "1  propose-wake on Eval-Certify" ERR_SPLIT_ISOLATION_VIOLATION "$out"
out=$($BIN/autosense-run propose-wake --store "$T/store" "${C[@]}" --arm symbolic --budget 4 --out "$T/p1" --split sealed-final 2>&1)
expect "1b propose-wake on Sealed-Final" ERR_SPLIT_ISOLATION_VIOLATION "$out"

if $BIN/autosense-verify verify-seal --store "$STORE" --dataset "$DS" --atoms "$DATA/atoms.jsonl" | grep -q '"sealed_consumed":true'; then
  out=$($BIN/autosense open-sealed-test --store "$T/store" --dataset "$DS" --atoms "$DATA/atoms.jsonl" --confirm-single-use 2>&1)
  expect "2  open-sealed-test a second time" ERR_SEALED_ALREADY_CONSUMED "$out"
else
  $BIN/autosense open-sealed-test --store "$T/store" --dataset "$DS" --atoms "$DATA/atoms.jsonl" --confirm-single-use >/dev/null 2>&1
  out=$($BIN/autosense open-sealed-test --store "$T/store" --dataset "$DS" --atoms "$DATA/atoms.jsonl" --confirm-single-use 2>&1)
  expect "2  open-sealed-test a second time (on the copy)" ERR_SEALED_ALREADY_CONSUMED "$out"
fi

if [ -n "$RAW" ] && [ -f "$RAW/mutants.jsonl" ]; then
  $BIN/autosense audit-oracle --store "$T/ostore" --dataset probe --runs "$RAW" --docker-repeats 3 --mutation-check --out "$T/audits.jsonl" >/dev/null 2>&1
  for fx in flakyfix weakfix; do
    python3 - "$RAW/mutants.jsonl" "$fx" > "$T/$fx.atoms" <<'PY'
import json, sys
for l in open(sys.argv[1]):
    m = json.loads(l)
    if m["kind"] == "mutant" and m["package"] == sys.argv[2]:
        print(json.dumps({"id": m["id"], "group": m["group"], "oracle": "docker"}))
PY
    out=$($BIN/autosense seal-splits --store "$T/ostore" --dataset probe --atoms "$T/$fx.atoms" --seed probe 2>&1)
    expect "3  seal atoms of the $fx fixture" ERR_ORACLE_INVALID "$out"
  done
else
  fail=$((fail+1)); echo "FAIL  3  no raw oracle record given; the flaky-fixture case was not run"
fi

mkdir -p "$T/nd"; head -c 64 /dev/zero > "$T/nd/x.f32"; echo "a" > "$T/nd/ids.txt"
cat > "$T/nd/x.json" <<JSON
{"arm":"probe","source":{"kind":"embedding","name":"wall_clock","track":"probe","signal_kind":"learned_encoder","file":"x.f32","ids_file":"ids.txt","cols":16,
 "sha256":"$(sha256sum "$T/nd/x.f32" | cut -d' ' -f1)","model_sha256":"none","determinism":["run-one","run-two"]}}
JSON
out=$($BIN/autosense-run probe --store "$T/store" "${C[@]}" --proposal "$T/nd/x.json" 2>&1)
expect "4  candidate whose two runs differ" ERR_NONDETERMINISTIC_TRANSFORM "$out"

t() { cargo test --release -q -p autosense-pipeline --test "$1" "$2" -- --exact 2>&1 | grep -E "test result" | head -1; }
expect "5  monotone twin (REDUNDANT_MONOTONE_TWIN)" "ok. 1 passed" "$(t gate_fresh_world redundancy_catches_a_monotone_twin_and_passes_independent_constants)"
expect "6  45-degree rotation under KNOWN_ZERO; 7 key lookup" "ok. 1 passed" "$(t gate_fresh_world outcome_gate_gives_the_known_answers)"
expect "7  index-derived fingerprint on the identity anchor" "ok. 1 passed" "$(t gate_fresh_world identity_gate_seats_five_constants_and_rejects_the_rest)"

out=$($BIN/autosense train-gated --admitted-senses 4 --certified-bits 9 --anchor-entropy 2.5 --classes 6 --anchor-source oracle --anchor-confidence 1 2>&1)
expect "8  train-gated with 4 admitted senses" ERR_SENSORY_GAP "$out"

mkdir -p "$T/data"; cp "$DATA/atoms.jsonl" "$DATA/shadows.jsonl" "$T/data/"
python3 - "$DATA/anchors.jsonl" > "$T/data/anchors.jsonl" <<'PY'
import json, sys
for l in open(sys.argv[1]):
    a = json.loads(l); a["source"] = ""; print(json.dumps(a))
PY
out=$($BIN/autosense-run describe-inputs --store "$T/store" --data "$T/data" --dataset "$DS" 2>&1)
expect "9  anchors with a blank source" ERR_PROVISIONAL_ANCHOR "$out"
out=$($BIN/autosense train-gated --admitted-senses 9 --certified-bits 9 --anchor-entropy 2.5 --classes 6 2>&1)
expect "9b train-gated on an ungrounded anchor" ERR_PROVISIONAL_ANCHOR "$out"

out=$($BIN/autosense-verify counts --store "$T/no/such/store" --allow-missing 2>&1)
expect "10 read-only look at a store that does not exist" '"db_exists":false' "$out"
if [ -e "$T/no" ]; then fail=$((fail+1)); echo "FAIL  10 the read-only look created a directory"; else pass=$((pass+1)); echo "ok    10b nothing was created on disk"; fi

# 11: a sense computed outside the binary is pinned by the hash of its reading file. Flip one byte in a copy.
f32=$(ls "$RUN"/panel*/*.f32 2>/dev/null | head -1)
if [ -n "$f32" ]; then
  d=$(basename "$(dirname "$f32")"); mkdir -p "$T/run"; cp -r "$RUN/$d" "$T/run/"; [ -d "$RUN/sealed" ] && cp -r "$RUN/sealed" "$T/run/"
  printf '' | dd of="$T/run/$d/$(basename "$f32")" bs=1 seek=100 conv=notrunc 2>/dev/null
  out=$($BIN/autosense-run verify-fsv --store "$STORE" "${C[@]}" --run "$T/run" 2>&1)
  expect "11 a reading file altered after its panel was frozen" "reading_files_mismatched[^]]*$(basename "$f32")" "$out"
fi

listing > "$T/after"
if cmp -s "$T/before" "$T/after"; then pass=$((pass+1)); echo "ok    bundle is byte-for-byte and mtime-for-mtime unchanged ($(wc -l < "$T/before") listing lines)"
else fail=$((fail+1)); echo "FAIL  the bundle changed:"; diff "$T/before" "$T/after" | head -5; fi
echo "{\"status\": \"$([ $fail -eq 0 ] && echo verified || echo FAILED)\", \"passed\": $pass, \"failed\": $fail}"
[ $fail -eq 0 ]
