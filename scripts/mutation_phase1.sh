#!/usr/bin/env bash
# Disables one guard at a time in a throwaway worktree and reports whether the
# Phase 1 tests notice. A SURVIVED line means a guard no test is watching.
set -u
root="$(git rev-parse --show-toplevel)"
wt="$root/var/mutation"
rm -rf "$wt"; git -C "$root" worktree prune
git -C "$root" worktree add -q --detach "$wt" HEAD
cd "$wt" || exit 1
export CARGO_TARGET_DIR="$root/target-mut"
S=crates/autosense/src
run() {
  local name="$1" file="$2" expr="$3" want="$4" out failed
  git checkout -q -- .
  sed -i "$expr" "$file"
  if git diff --quiet; then echo "MUTANT $name: NOT APPLIED"; return; fi
  out=$(cargo test -j "${JOBS:-12}" --test phase1_fsv 2>&1)
  failed=$(echo "$out" | grep -E '^test .* \.\.\. FAILED' | sed 's/^test //; s/ \.\.\. FAILED//' | tr '\n' ' ')
  if echo "$out" | grep -q -E 'could not compile|^error\[E'; then echo "MUTANT $name: COMPILE ERROR"
  elif echo "$failed" | grep -q "$want"; then echo "MUTANT $name: KILLED by [$failed]"
  else echo "MUTANT $name: SURVIVED (failed=[$failed])"; fi
}
run consumed-check $S/sealed.rs 's/if is_consumed(store, dataset)? {/if false {/' sealed_final_opens_exactly_once
run seal-mismatch  $S/sealed.rs 's/if recomputed.manifest_sha256 != manifest.manifest_sha256 {/if false {/' sealed_final_opens_exactly_once
run confirm-flag   $S/sealed.rs 's/if !confirm_single_use {/if false {/' sealed_final_opens_exactly_once
run reseal         $S/sealed.rs 's/if store.get(Cf::SplitSeals, manifest.dataset.as_bytes())?.is_some() {/if false {/' resealing_a_dataset_is_refused
run budget         $S/ledger.rs 's/if used >= M_MAX {/if false {/' eval_budget_refuses_shot_fifty_one
run chain-hash     $S/ledger.rs 's/ || e.hash != expect {/ {/' ledger_detects_an_altered_entry
run proposer-iso   $S/access.rs 's/(Role::Proposer, _) => false,/(Role::Proposer, _) => true,/' proposer_cannot_read
run sealed-iso     $S/access.rs 's/(_, Split::SealedFinal) => false,/(Role::Proposer, Split::SealedFinal) => false,/' proposer_cannot_read
run selector-iso   $S/access.rs 's/(Role::Selector, _) => false,/(Role::Selector, _) => true,/' proposer_cannot_read
run ro-no-create   $S/store.rs 's/if !path.join("CURRENT").is_file() {/if false {/' verifier_never_creates
run ro-write       $S/store.rs 's/if self.store.read_only {/if false {/' read_only_store_rejects_writes
run sense-floor    $S/train_gate.rs 's/if input.admitted_senses < MIN_SENSES {/if false {/' train_gate_refuses
run grounded       $S/train_gate.rs 's/if !input.anchor_grounded {/if false {/' train_gate_refuses
run sufficiency    $S/train_gate.rs 's/if deficit > 0.0 {/if false {/' train_gate_refuses
run dup-ids        $S/split.rs 's/if assignment.insert(a.id.clone(), s).is_some() {/if { assignment.insert(a.id.clone(), s); false } {/' seal_refuses
run thin-split     $S/split.rs 's/if split_ids.len() < MIN_SAMPLES {/if false {/' seal_refuses
run group-hash     $S/split.rs 's/h.update(group.as_bytes());/h.update(group.as_bytes()); h.update(seed.len().to_be_bytes());/' split_assignment_matches
run gpu-floor      $S/gpu.rs 's/if snap.free_mib() >= MIN_FREE_VRAM_MIB {/if true {/' gpu_preflight_refuses
git checkout -q -- .
cd "$root" && git worktree remove --force "$wt"
