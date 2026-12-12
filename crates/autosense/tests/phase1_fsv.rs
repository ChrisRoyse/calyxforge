//! Phase 1 edge cases against a real RocksDB store. Each refusal is checked
//! for its typed code and for leaving persisted state unchanged.

use autosense::contract::M_MAX;
use autosense::error::Code;
use autosense::ledger::{EntryKind, Ledger};
use autosense::sealed::{is_consumed, open_sealed, persist_seal, read_split, spent_sealed_ids};
use autosense::split::{AtomRef, Split, assign, seal};
use autosense::train_gate::{GateInput, fano_error_floor, hellman_raviv_ceiling, train_gate};
use autosense::{Cf, Role, Store};
use std::collections::{BTreeMap, BTreeSet};
use std::process::Command;

fn atoms(groups: usize, per_group: usize) -> Vec<AtomRef> {
    (0..groups)
        .flat_map(|g| {
            (0..per_group).map(move |i| AtomRef { id: format!("a{g:05}-{i:02}"), group: format!("traj-{g:05}") })
        })
        .collect()
}

fn sealed_store(dir: &std::path::Path) -> (Store, Vec<AtomRef>) {
    let atoms = atoms(1200, 10);
    let (manifest, assignment) = seal("shadowbox.test", "seed-1", &atoms).unwrap();
    let store = Store::open_rw(dir).unwrap();
    persist_seal(&store, &manifest, &assignment).unwrap();
    (store, atoms)
}

#[test]
fn seal_is_deterministic_grouped_and_near_40_20_20_20() {
    let atoms = atoms(1200, 10);
    let (m1, a1) = seal("d", "seed-1", &atoms).unwrap();
    let mut shuffled = atoms.clone();
    shuffled.reverse();
    let (m2, _) = seal("d", "seed-1", &shuffled).unwrap();
    assert_eq!(m1, m2, "seal must not depend on atom order");
    let (m3, _) = seal("d", "seed-2", &atoms).unwrap();
    assert_ne!(m1.manifest_sha256, m3.manifest_sha256);

    let mut split_of_group: BTreeMap<&str, Split> = BTreeMap::new();
    for a in &atoms {
        let s = a1[&a.id];
        assert_eq!(s, assign("seed-1", &a.group));
        assert_eq!(*split_of_group.entry(&a.group).or_insert(s), s, "group straddles splits");
    }
    let frac = |s: Split| m1.splits[s.as_str()].n_groups as f64 / 1200.0;
    assert!((frac(Split::DesignTrain) - 0.40).abs() < 0.06, "{}", frac(Split::DesignTrain));
    for s in [Split::DesignSelect, Split::EvalCertify, Split::SealedFinal] {
        assert!((frac(s) - 0.20).abs() < 0.05, "{} {}", s.as_str(), frac(s));
    }
    let total: u64 = m1.splits.values().map(|s| s.n_atoms).sum();
    assert_eq!(total, 12_000);
}

#[test]
fn seal_refuses_duplicates_blank_groups_and_thin_splits() {
    let mut a = atoms(1200, 10);
    a.push(a[0].clone());
    assert_eq!(seal("d", "s", &a).unwrap_err().code, Code::ErrValidation);
    let mut b = atoms(1200, 10);
    b[3].group = " ".into();
    assert_eq!(seal("d", "s", &b).unwrap_err().code, Code::ErrValidation);
    assert_eq!(seal("d", "s", &atoms(4, 10)).unwrap_err().code, Code::ErrValidation);
}

#[test]
fn proposer_cannot_read_eval_or_sealed_and_nothing_is_written() {
    let dir = tempfile::tempdir().unwrap();
    let (store, _) = sealed_store(dir.path());
    let before = Ledger::new(&store).head().unwrap();
    for split in [Split::DesignSelect, Split::EvalCertify, Split::SealedFinal] {
        let err = read_split(&store, "shadowbox.test", Role::Proposer, split).unwrap_err();
        assert_eq!(err.code, Code::ErrSplitIsolationViolation, "{}", split.as_str());
    }
    for role in [Role::Selector, Role::Certifier, Role::SealedExecutor] {
        let err = read_split(&store, "shadowbox.test", role, Split::SealedFinal).unwrap_err();
        assert_eq!(err.code, Code::ErrSplitIsolationViolation);
    }
    assert_eq!(read_split(&store, "shadowbox.test", Role::Selector, Split::EvalCertify).unwrap_err().code, Code::ErrSplitIsolationViolation);
    assert!(!read_split(&store, "shadowbox.test", Role::Proposer, Split::DesignTrain).unwrap().is_empty());
    assert_eq!(Ledger::new(&store).head().unwrap(), before);
}

#[test]
fn sealed_final_opens_exactly_once() {
    let dir = tempfile::tempdir().unwrap();
    let (store, atoms) = sealed_store(dir.path());
    assert_eq!(open_sealed(&store, "shadowbox.test", &atoms, false).unwrap_err().code, Code::ErrValidation);
    assert!(!is_consumed(&store, "shadowbox.test").unwrap());

    let mut tampered = atoms.clone();
    tampered.pop();
    assert_eq!(open_sealed(&store, "shadowbox.test", &tampered, true).unwrap_err().code, Code::ErrSealMismatch);
    assert!(!is_consumed(&store, "shadowbox.test").unwrap(), "a refused open must not consume");

    let ids: BTreeSet<String> = open_sealed(&store, "shadowbox.test", &atoms, true).unwrap().into_iter().collect();
    let expect: BTreeSet<String> = atoms.iter().filter(|a| assign("seed-1", &a.group) == Split::SealedFinal).map(|a| a.id.clone()).collect();
    assert_eq!(ids, expect);
    assert!(is_consumed(&store, "shadowbox.test").unwrap());

    let head = Ledger::new(&store).head().unwrap();
    assert_eq!(open_sealed(&store, "shadowbox.test", &atoms, true).unwrap_err().code, Code::ErrSealedAlreadyConsumed);
    assert_eq!(Ledger::new(&store).head().unwrap(), head, "a refused re-open must not write");
}

#[test]
fn a_spent_seal_can_be_reread_but_a_closed_one_cannot() {
    let dir = tempfile::tempdir().unwrap();
    let (store, atoms) = sealed_store(dir.path());
    assert_eq!(spent_sealed_ids(&store, "shadowbox.test").unwrap_err().code, Code::ErrValidation);
    assert!(!is_consumed(&store, "shadowbox.test").unwrap(), "reading a closed seal must not open it");
    let opened: BTreeSet<String> = open_sealed(&store, "shadowbox.test", &atoms, true).unwrap().into_iter().collect();
    let again: BTreeSet<String> = spent_sealed_ids(&store, "shadowbox.test").unwrap().into_iter().collect();
    assert_eq!(opened, again);
}

#[test]
fn resealing_a_dataset_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let (store, atoms) = sealed_store(dir.path());
    let (m, a) = seal("shadowbox.test", "seed-9", &atoms).unwrap();
    assert_eq!(persist_seal(&store, &m, &a).unwrap_err().code, Code::ErrValidation);
    assert_eq!(store.count(Cf::SplitSeals).unwrap(), 1);
}

#[test]
fn eval_budget_refuses_shot_fifty_one() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open_rw(dir.path()).unwrap();
    let ledger = Ledger::new(&store);
    for i in 0..M_MAX {
        ledger.reserve_eval_shot(&format!("cand-{i}")).unwrap();
    }
    let head = ledger.head().unwrap();
    assert_eq!(ledger.reserve_eval_shot("cand-extra").unwrap_err().code, Code::ErrMultiplicityBudgetExhausted);
    assert_eq!(ledger.eval_shots_used().unwrap(), M_MAX);
    assert_eq!(ledger.head().unwrap(), head);
    assert_eq!(ledger.verify_chain().unwrap(), M_MAX);
}

#[test]
fn ledger_detects_an_altered_entry() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open_rw(dir.path()).unwrap();
    let ledger = Ledger::new(&store);
    for i in 0..3 {
        ledger.append(EntryKind::Note, "n", serde_json::json!({ "i": i })).unwrap();
    }
    assert_eq!(ledger.verify_chain().unwrap(), 3);
    let mut entries = ledger.entries().unwrap();
    entries[1].payload = serde_json::json!({ "i": 99 });
    let mut batch = store.batch();
    batch.put(Cf::AssayLedger, &1u64.to_be_bytes(), &serde_json::to_vec(&entries[1]).unwrap()).unwrap();
    batch.commit().unwrap();
    assert_eq!(ledger.verify_chain().unwrap_err().code, Code::ErrLedgerChainBroken);
}

#[test]
fn read_only_store_rejects_writes() {
    let dir = tempfile::tempdir().unwrap();
    drop(sealed_store(dir.path()));
    let ro = Store::open_ro(dir.path()).unwrap();
    assert_eq!(Ledger::new(&ro).append(EntryKind::Note, "x", serde_json::json!({})).unwrap_err().code, Code::ErrValidation);
}

#[test]
fn train_gate_refuses_in_order_and_matches_published_bounds() {
    let base = GateInput { anchor_grounded: true, admitted_senses: 5, certified_bits_lower: 2.6, anchor_entropy_bits: 2.585, n_classes: 6 };
    assert!(train_gate(base).is_ok());
    assert_eq!(train_gate(GateInput { admitted_senses: 4, ..base }).unwrap_err().code, Code::ErrSensoryGap);
    assert_eq!(train_gate(GateInput { anchor_grounded: false, ..base }).unwrap_err().code, Code::ErrProvisionalAnchor);
    assert_eq!(train_gate(GateInput { certified_bits_lower: 2.20, ..base }).unwrap_err().code, Code::ErrInsufficientBits);
    assert_eq!(train_gate(GateInput { certified_bits_lower: f64::NAN, ..base }).unwrap_err().code, Code::ErrValidation);

    // Bits of Grounded Information, section 12.2: H = 1.585, panel 0.303,
    // deficit 1.282 bits over three classes gives P_e >= 0.349 and <= 0.641.
    assert!((fano_error_floor(1.282, 3) - 0.349).abs() < 1e-3, "{}", fano_error_floor(1.282, 3));
    assert!((hellman_raviv_ceiling(1.282, 3) - 0.641).abs() < 1e-3);
    // Same paper, section 2.7: 0.05 bits on a balanced binary outcome supports accuracy 0.63.
    assert!((1.0 - fano_error_floor(0.95, 2) - 0.63).abs() < 5e-3, "{}", 1.0 - fano_error_floor(0.95, 2));
    assert_eq!(fano_error_floor(0.0, 3), 0.0);
}

#[test]
fn verifier_never_creates_a_missing_store() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("no-such-store");
    let bin = env!("CARGO_BIN_EXE_autosense-verify");

    let out = Command::new(bin).args(["counts", "--store"]).arg(&missing).output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("ERR_STORE_MISSING"));
    assert!(!missing.exists(), "read-only inspection created the store");

    let out = Command::new(bin).args(["counts", "--allow-missing", "--store"]).arg(&missing).output().unwrap();
    assert!(out.status.success());
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["db_exists"], false);
    assert_eq!(v["counts"]["dj_assay_ledger"], 0);
    assert!(!missing.exists());

    let out = Command::new(bin).args(["verify-chain", "--store"]).arg(&missing).output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(!missing.exists());
}

/// Vectors computed with Python `hashlib`, not with this crate
/// (see `scripts/split_golden.py`).
#[test]
fn split_assignment_matches_an_independent_implementation() {
    let golden = [
        ("seed-1", "traj-00000", "sealed-final"),
        ("seed-1", "traj-00001", "eval-certify"),
        ("seed-1", "traj-00002", "sealed-final"),
        ("seed-1", "traj-00003", "design-train"),
        ("seed-2", "traj-00000", "eval-certify"),
        ("shadowbox.v1", "repo/issue-17", "design-train"),
        ("s", "g", "design-train"),
        ("seed-1", "traj-00007", "design-select"),
    ];
    for (seed, group, want) in golden {
        assert_eq!(assign(seed, group).as_str(), want, "({seed}, {group})");
    }
}

#[test]
fn gpu_preflight_refuses_when_the_declared_need_does_not_fit() {
    use autosense::gpu::{parse, require_free};
    // A real shared-GPU reading from the build host, 2026-12-09 (process paths shortened).
    let shared = parse(
        "32607, 20130
",
        "480682, VLLM::EngineCore, 11350
1721343, build/bin/llama-server, 7440
2892355, /srv/app/env/bin/python, 1320
",
    )
    .unwrap();
    assert_eq!(shared.free_mib(), 12_477);
    assert!(require_free(&shared, 12_477).is_ok());
    let err = require_free(&shared, 12_478).unwrap_err();
    assert_eq!(err.code, Code::ErrGpuNotExclusive);
    assert!(err.message.contains("pid 480682") && err.message.contains("llama-server"));

    assert_eq!(parse("", "").unwrap_err().code, Code::ErrGpuNotExclusive);
    assert_eq!(parse("32607, 1
32607, 1
", "").unwrap_err().code, Code::ErrGpuNotExclusive);
    assert_eq!(parse("32607, x
", "").unwrap_err().code, Code::ErrGpuNotExclusive);
}

#[test]
fn bounded_error_regime_is_explicit_and_never_relaxes_grounding_or_the_sense_floor() {
    use autosense::train_gate::train_gate_bounded;
    let near = GateInput { anchor_grounded: true, admitted_senses: 5, certified_bits_lower: 2.5723, anchor_entropy_bits: 2.5732, n_classes: 6 };
    // Strict by default: any deficit refuses.
    assert_eq!(train_gate_bounded(near, None).unwrap_err().code, Code::ErrInsufficientBits);
    // Declared tolerance above the Hellman-Raviv ceiling (deficit / 2): unlocks, and says on what terms.
    let ok = train_gate_bounded(near, Some(0.01)).unwrap();
    assert_eq!(ok.regime, "BOUNDED_ERROR");
    assert!((ok.hellman_raviv_error_ceiling - 0.00045).abs() < 1e-6 && ok.fano_error_floor <= ok.hellman_raviv_error_ceiling);
    // Tolerance below the ceiling, or nonsense: refuses.
    assert_eq!(train_gate_bounded(near, Some(0.0001)).unwrap_err().code, Code::ErrInsufficientBits);
    assert_eq!(train_gate_bounded(near, Some(1.5)).unwrap_err().code, Code::ErrInsufficientBits);
    assert_eq!(train_gate_bounded(GateInput { certified_bits_lower: 0.5, ..near }, Some(0.01)).unwrap_err().code, Code::ErrInsufficientBits);
    // The other conditions are not negotiable.
    assert_eq!(train_gate_bounded(GateInput { admitted_senses: 4, ..near }, Some(0.5)).unwrap_err().code, Code::ErrSensoryGap);
    assert_eq!(train_gate_bounded(GateInput { anchor_grounded: false, ..near }, Some(0.5)).unwrap_err().code, Code::ErrProvisionalAnchor);
    assert_eq!(train_gate_bounded(GateInput { certified_bits_lower: 2.6, ..near }, None).unwrap().regime, "SUFFICIENT");
}
