#!/usr/bin/env bash
# Plants one fault at a time in the runtime gate, the Ward wrapper and the
# oracle audit, and expects the named tests to FAIL. A fault the tests do not
# notice is printed as SURVIVED. Files are restored by git. Builds (release: the
# 20,000-resample intervals make debug test runs take hours) into
# target-mut so no binary a run is using is ever replaced by a faulty one.
set -uo pipefail
G=crates/autosense-pipeline/src/runtime_gate.rs; O=crates/autosense/src/oracle.rs; W=crates/autosense-ward/src/lib.rs
run() { # file, sed expression, cargo test arguments...
  local f=$1 expr=$2; shift 2
  sed -i "$expr" "$f"
  if git diff --quiet -- "$f"; then echo "NOT_APPLIED  $f  $expr"; return; fi
  timeout 3600 cargo test -q --release --target-dir target-mut "$@" >/dev/null 2>&1; local rc=$?
  if [ $rc -eq 0 ]; then echo "SURVIVED     $f  $expr"; elif [ $rc -eq 124 ]; then echo "TIMEOUT      $f  $expr"; else echo "killed       $f  $expr"; fi
  git checkout -q -- "$f"
}
# Sanity: with no fault planted every suite must pass, or "killed" means nothing.
for t in "-p autosense-pipeline --test runtime_gate" "-p autosense --lib oracle" "-p autosense-ward" "-p autosense-pipeline --test gate_fresh_world"          "-p autosense-pipeline --test sandbox" "-p autosense-assay --test identity_fit" "-p autosense-pipeline --test phase3_units" "-p autosense-kernel"; do
  cargo test -q --release --target-dir target-mut $t >/dev/null 2>&1 && echo "clean pass   $t" || { echo "CLEAN RUN FAILS: $t"; exit 1; }
done
T=(-p autosense-pipeline --test runtime_gate)
# Not planted: dropping the text length prefix in content_address. The table and graph are fixed-size arrays and the text is last,
# so that prefix is redundant and no test can tell the difference (it survived when tried, 2026-12-10).
run $G 's/\*\*v > TABLE_RANGE.1/false/' "${T[@]}"
run $G 's/find(|(_, v)| \*\*v > GRAPH_MAX)/find(|(_, _v)| false)/' "${T[@]}"
run $G 's/if atom.text.trim().is_empty() {/if false {/' "${T[@]}"
run $G 's/Some(l) if l < self.classes => {}/Some(l) if l <= self.classes => {}/' "${T[@]}"
run $G 's/Some(want) if \*want != content_address(atom) =>/Some(_want) if false =>/' "${T[@]}"
run $G 's/None => return Err(FormalRefusal::NotInCorpus(atom.id.clone())),/None => {}/' "${T[@]}"
run $G 's/(hits\[a\]\[b\] as f64) < OVERLAP_MAX/(hits[a][b] as f64) >= OVERLAP_MAX/' "${T[@]}"
run $G 's/pub const SEPARABLE_COS: f64 = 0.99;/pub const SEPARABLE_COS: f64 = -1.0;/' "${T[@]}"
run $G 's/pub const SEPARABLE_COS: f64 = 0.99;/pub const SEPARABLE_COS: f64 = 1.5;/' "${T[@]}"
run $G 's/model.separable\[a\]\[b\] = a != b \&\& counts/model.separable[a][b] = counts/' "${T[@]}"
run $G 's/a != b \&\& !slots.iter().any(/a != b \&\& slots.iter().any(/' "${T[@]}"
run $G 's/and_then(|e| e.iter().max_by(/and_then(|e| e.iter().min_by(/' "${T[@]}"
T=(-p autosense --lib oracle)
run $O 's/runs.len() >= repeats \&\& sigs.len() == 1 \&\&/runs.len() >= repeats \&\&/' "${T[@]}"
run $O 's/} else if mutation_check \&\& caught != Some(true) {/} else if false {/' "${T[@]}"
run $O 's/} else if mine.len() < repeats || /} else if /' "${T[@]}"
run $O 's/} else if sig_counts.len() != 1 {/} else if false {/' "${T[@]}"
run $O 's/    if image_id.is_empty() {/    if false {/' "${T[@]}"
run $O 's/let reason = if !base_valid {/let reason = if false {/' "${T[@]}"
run $O 's/Some(0) | Some(5)/Some(0)/' "${T[@]}"
T=(-p autosense-ward)
run $W 's/.unwrap_or(0.0).clamp(-1.0, 1.0)/.unwrap_or(0.0)/' "${T[@]}"
run $W 's/pub const TARGET_FAR: f32 = 0.03;/pub const TARGET_FAR: f32 = 0.9;/' "${T[@]}"
run $W 's/    if scores.is_empty() {/    if false {/' "${T[@]}"
run $W 's/guard(profile, \&map(produced), \&map(matched), true)/guard(profile, \&map(matched.clone()), \&map(matched), true)/' "${T[@]}"
# Gate labels, reading pins and fit convergence (added 2026-12-10).
A=crates/autosense-pipeline/src/gate.rs; C=crates/autosense-pipeline/src/candidates.rs; I=crates/autosense-assay/src/identity.rs
run $A 's/return (false, Verdict::ControlFailed, why);/return (false, Verdict::Underpowered, why);/' -p autosense-pipeline --test gate_fresh_world
run $C 's/if ids_sha256.as_ref().is_some_and(|h| hex::encode(Sha256::digest(ids.as_bytes())) != \*h) {/if false {/' -p autosense-pipeline --test sandbox
run $I 's/    (w, last <= CONVERGED_DECREMENT)/    (w, true)/' -p autosense-assay --test identity_fit
run $I 's/        last = f64::INFINITY;/        last = 0.0;/' -p autosense-assay --test identity_fit
S=crates/autosense-pipeline/src/sleep.rs
run $S 's/            ScreenOrder::WeakestFirst => score < b,/            ScreenOrder::WeakestFirst => score > b,/' -p autosense-pipeline --test phase3_units
run $S 's/        if score >= DELTA_BITS \&\& best.is_none_or(|b| better(b.1)) {/        if best.is_none_or(|b| better(b.1)) {/' -p autosense-pipeline --test phase3_units
# Redundancy interval over lineage groups (added 2026-12-11): treating each sampled row as its own group must be caught.
R=crates/autosense-pipeline/src/redundancy.rs
run $R 's/            pick.iter().map(|i| (group\[\*i\], None)).collect(),/            pick.iter().map(|i| (*i, None)).collect(),/' -p autosense-pipeline --test gate_fresh_world
# Kernel refinement queries must exclude their own lineage group (added 2026-12-11).
K=crates/autosense-kernel/src/lib.rs
run $K 's/(0..vecs.len()).filter(|j| group\[\*j\] != group\[i\])/(0..vecs.len()).filter(|j| *j != i)/' -p autosense-kernel
# Routed search must stop at its examination budget (added 2026-12-11).
run $K 's/                if extra == beam {/                if false {/' -p autosense-kernel
# A claim with an unseparable alternative must be reported as uncovered (added 2026-12-11).
run $G 's/(0..classes).filter(|a| \*a != claimed \&\& !slots.iter().any(|s| s.separable\[\*a\]\[claimed\])).collect()/Vec::new()/' -p autosense-pipeline --test runtime_gate
