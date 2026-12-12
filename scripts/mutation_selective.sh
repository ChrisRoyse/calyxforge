#!/usr/bin/env bash
# Planted faults in the D22 tier: each must make a named test FAIL. A fault no test notices prints SURVIVED.
# Files are restored by git. Release builds into target-mut (the 20,000-resample intervals are slow in debug).
set -uo pipefail
S=crates/autosense/src/selective.rs; G=crates/autosense/src/train_gate.rs; T=crates/autosense-pipeline/src/selective_tier.rs
run() { # file, sed expression, cargo test arguments...
  local f=$1 expr=$2; shift 2
  sed -i "$expr" "$f"
  if git diff --quiet -- "$f"; then echo "NOT_APPLIED  $f  $expr"; return; fi
  timeout 3600 cargo test -q --release --target-dir target-mut "$@" >/dev/null 2>&1; local rc=$?
  if [ $rc -eq 0 ]; then echo "SURVIVED     $f  $expr"; elif [ $rc -eq 124 ]; then echo "TIMEOUT      $f  $expr"; else echo "killed       $f  $expr"; fi
  git checkout -q -- "$f"
}
for t in "-p autosense --lib selective" "-p autosense --lib train_gate" "-p autosense-pipeline --test selective_tier"; do
  cargo test -q --release --target-dir target-mut $t >/dev/null 2>&1 && echo "clean pass   $t" || { echo "CLEAN RUN FAILS: $t"; exit 1; }
done
L=(-p autosense --lib selective)
run $S 's|Ok((1.0 / best).min(1.0))|Ok((0.2 / best).min(1.0))|' "${L[@]}"
run $S 's|(g.wrong_served - r \* g.served + r \* m) / ((1.0 + r) \* m)|(g.wrong_served - r * g.served + 0.5 * r * m) / ((1.0 + r) * m)|' "${L[@]}"
run $S 's|if \*p > alpha {|if *p > 1.0 {|' "${L[@]}"
run $S 's|let lam_max = 0.9 / (1.0 - mu0);|let lam_max = 0.9 / mu0;|' "${L[@]}"
run $G 's|    if c.coverage < MIN_COVERAGE {|    if c.coverage < 0.0 {|' -p autosense --lib train_gate
run $G 's|c.p_value <= c.alpha)|c.p_value <= 1.0)|' -p autosense --lib train_gate
run $G 's|    if admitted_senses < MIN_SENSES {|    if admitted_senses < 1 {|' -p autosense --lib train_gate
P=(-p autosense-pipeline --test selective_tier)
run $T 's|let verified = coverage >= MIN_COVERAGE \&\& risk.upper <= SERVED_RISK;|let verified = coverage >= MIN_COVERAGE \&\& risk.mean <= SERVED_RISK;|' "${P[@]}"
run $T 's|(conf\[\*i\] >= cert.threshold).then(|| usize::from(p\[i\] >= 0.5)))|true.then(|| usize::from(p[i] >= 0.5)))|' "${P[@]}"
run $T 's|let cert = fixed_sequence(&pv, alpha)|let cert = fixed_sequence(\&pv, 1.0)|' "${P[@]}"
