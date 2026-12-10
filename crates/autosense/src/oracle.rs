//! Oracle validity: no anchor produced by a test suite is trusted until the
//! suite has been shown repeatable and able to notice a broken function.
//!
//! The raw record comes from `code/oracle.py` (container runs, nothing
//! judged). This module judges it:
//! * `ORACLE_BASE_INVALID`  the untouched suite of the package did not give
//!   the same outcome on every repeat, or was not run that often;
//! * `ORACLE_AMBIGUOUS_GROUP` the group names more than one function (a
//!   property getter and its setter share a qualified name), so ids collide
//!   and a run cannot be tied to one patch;
//! * `ORACLE_WEAK_TEST`     the suite still passes with the function's body
//!   replaced by a raise, so it does not exercise the function at all;
//! * `ORACLE_FLAKY`         the patch's repeats disagree with each other;
//! * `ORACLE_INCOMPLETE`    fewer repeats than required, or a harness error.
//! An atom is `oracle_valid` only if none applies.

use crate::error::{Code, Refusal, Result};
use crate::store::{Cf, Store};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Audit {
    pub id: String,
    pub group: String,
    pub image_id: String,
    pub repeats_required: usize,
    pub exit_codes: Vec<i64>,
    /// Share of repeats that gave the most common outcome signature.
    pub oracle_self_consistency: f64,
    /// `None` when the mutation check was not requested.
    pub sentinel_caught: Option<bool>,
    pub base_valid: bool,
    pub oracle_valid: bool,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AuditSummary {
    pub image_id: String,
    pub repeats_required: usize,
    pub mutation_check: bool,
    pub packages_base_valid: Vec<String>,
    pub packages_base_invalid: Vec<String>,
    pub atoms: usize,
    pub valid: usize,
    pub by_reason: BTreeMap<String, usize>,
}

fn lines(path: &Path) -> Result<Vec<Value>> {
    let text = std::fs::read_to_string(path).map_err(|e| Refusal::new(Code::ErrIo, format!("{}: {e}", path.display()), "run code/oracle.py first"))?;
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).map_err(|e| Refusal::new(Code::ErrValidation, format!("{}: {e}", path.display()), "the raw oracle record is damaged; rerun it")))
        .collect()
}

fn package_of(group: &str) -> &str {
    group.split("::").next().unwrap_or(group)
}

/// Judges the raw record in `dir`. Pure: reads files, writes nothing.
pub fn audit(dir: &Path, repeats: usize, mutation_check: bool) -> Result<(Vec<Audit>, AuditSummary)> {
    if repeats < 2 {
        return Err(Refusal::new(Code::ErrValidation, "repeatability needs at least 2 runs", "use --docker-repeats 3"));
    }
    let image: Value = serde_json::from_slice(&std::fs::read(dir.join("image.json")).map_err(|e| Refusal::new(Code::ErrIo, format!("image.json: {e}"), "run code/oracle.py first"))?)
        .map_err(|e| Refusal::new(Code::ErrValidation, format!("image.json: {e}"), "rerun the oracle"))?;
    let image_id = image["image_id"].as_str().unwrap_or_default().to_owned();
    if image_id.is_empty() {
        return Err(Refusal::new(Code::ErrOracleInvalid, "the raw record names no image digest", "an oracle without a pinned image is not an oracle"));
    }
    // Base suites.
    let mut base: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    for r in lines(&dir.join("base_runs.jsonl"))? {
        base.entry(r["package"].as_str().unwrap_or_default().to_owned()).or_default().push(r);
    }
    let base_ok = |runs: &[Value]| {
        let sigs: BTreeSet<String> = runs.iter().map(|r| r["signature"].to_string()).collect();
        runs.len() >= repeats && sigs.len() == 1 && runs.iter().all(|r| r["result"]["harness_error"].is_null() && !r["result"]["suite_timeout"].as_bool().unwrap_or(false))
    };
    let (ok_pkgs, bad_pkgs): (Vec<String>, Vec<String>) = base.keys().cloned().partition(|p| base_ok(&base[p]));
    // Patch runs.
    let mut runs: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    let mut sentinel: BTreeMap<String, bool> = BTreeMap::new();
    for r in lines(&dir.join("oracle_runs.jsonl"))? {
        if r["kind"] == "sentinel" {
            let caught = r["harness_error"].is_null() && (r["suite_timeout"].as_bool().unwrap_or(false) || !matches!(r["exit"].as_i64(), Some(0) | Some(5)));
            sentinel.insert(r["group"].as_str().unwrap_or_default().to_owned(), caught);
        } else {
            runs.entry(r["id"].as_str().unwrap_or_default().to_owned()).or_default().push(r);
        }
    }
    let mut audits = Vec::new();
    let mut by_reason: BTreeMap<String, usize> = BTreeMap::new();
    // A group with two sentinels, or any id listed twice, names more than one function.
    let list = lines(&dir.join("mutants.jsonl"))?;
    let (mut sentinels, mut id_count): (BTreeMap<String, usize>, BTreeMap<String, usize>) = Default::default();
    for m in &list {
        *id_count.entry(m["id"].as_str().unwrap_or_default().to_owned()).or_default() += 1;
        if m["kind"] == "sentinel" {
            *sentinels.entry(m["group"].as_str().unwrap_or_default().to_owned()).or_default() += 1;
        }
    }
    let ambiguous: BTreeSet<String> = list.iter().filter(|m| id_count[m["id"].as_str().unwrap_or_default()] > 1).map(|m| m["group"].as_str().unwrap_or_default().to_owned()).chain(sentinels.iter().filter(|(_, n)| **n > 1).map(|(g, _)| g.clone())).collect();
    let mut audited: BTreeSet<String> = BTreeSet::new();
    for m in list {
        if m["kind"] != "mutant" || !audited.insert(m["id"].as_str().unwrap_or_default().to_owned()) {
            continue;
        }
        let (id, group) = (m["id"].as_str().unwrap_or_default().to_owned(), m["group"].as_str().unwrap_or_default().to_owned());
        let mine = runs.get(&id).map(Vec::as_slice).unwrap_or(&[]);
        let mut sig_counts: BTreeMap<String, usize> = BTreeMap::new();
        mine.iter().for_each(|r| *sig_counts.entry(r["signature"].to_string()).or_default() += 1);
        let consistency = if mine.is_empty() { 0.0 } else { *sig_counts.values().max().unwrap_or(&0) as f64 / mine.len() as f64 };
        let base_valid = ok_pkgs.iter().any(|p| p == package_of(&group));
        let caught = sentinel.get(&group).copied();
        let reason = if !base_valid {
            Some("ORACLE_BASE_INVALID")
        } else if ambiguous.contains(&group) {
            Some("ORACLE_AMBIGUOUS_GROUP")
        } else if mutation_check && caught != Some(true) {
            Some("ORACLE_WEAK_TEST")
        } else if mine.len() < repeats || mine.iter().any(|r| !r["harness_error"].is_null()) {
            Some("ORACLE_INCOMPLETE")
        } else if sig_counts.len() != 1 {
            Some("ORACLE_FLAKY")
        } else {
            None
        };
        *by_reason.entry(reason.unwrap_or("VALID").to_owned()).or_default() += 1;
        audits.push(Audit {
            id,
            group,
            image_id: image_id.clone(),
            repeats_required: repeats,
            exit_codes: mine.iter().map(|r| r["exit"].as_i64().unwrap_or(-1)).collect(),
            oracle_self_consistency: consistency,
            sentinel_caught: mutation_check.then(|| caught.unwrap_or(false)),
            base_valid,
            oracle_valid: reason.is_none(),
            reason: reason.map(str::to_owned),
        });
    }
    let summary = AuditSummary {
        image_id,
        repeats_required: repeats,
        mutation_check,
        packages_base_valid: ok_pkgs,
        packages_base_invalid: bad_pkgs,
        atoms: audits.len(),
        valid: audits.iter().filter(|a| a.oracle_valid).count(),
        by_reason,
    };
    Ok((audits, summary))
}

fn key(dataset: &str, id: &str) -> Vec<u8> {
    format!("{dataset}\x1f{id}").into_bytes()
}

pub fn persist(store: &Store, dataset: &str, audits: &[Audit]) -> Result<()> {
    let mut batch = store.batch();
    for a in audits {
        batch.put(Cf::OracleAudits, &key(dataset, &a.id), &serde_json::to_vec(a).map_err(|e| Refusal::new(Code::ErrIo, e.to_string(), "retry"))?)?;
    }
    batch.commit()
}

/// Refuses unless every id has a stored audit that says `oracle_valid`, with
/// the full repeatability (`oracle_self_consistency == 1.0`).
pub fn require_valid(store: &Store, dataset: &str, ids: &[String]) -> Result<()> {
    let mut bad: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for id in ids {
        let reason = match store.get(Cf::OracleAudits, &key(dataset, id))? {
            None => "NOT_AUDITED".to_owned(),
            Some(bytes) => match serde_json::from_slice::<Audit>(&bytes) {
                Ok(a) if a.oracle_valid && a.oracle_self_consistency == 1.0 => continue,
                Ok(a) => a.reason.unwrap_or_else(|| "ORACLE_FLAKY".into()),
                Err(_) => "AUDIT_UNREADABLE".to_owned(),
            },
        };
        bad.entry(reason).or_default().push(id);
    }
    if bad.is_empty() {
        return Ok(());
    }
    let detail: Vec<String> = bad.iter().map(|(r, v)| format!("{r}: {} atoms (e.g. {})", v.len(), v[0])).collect();
    Err(Refusal::new(
        Code::ErrOracleInvalid,
        format!("{} of {} atoms have no valid oracle audit in dataset '{dataset}': {}", bad.values().map(Vec::len).sum::<usize>(), ids.len(), detail.join("; ")),
        "run audit-oracle and seal only the atoms it calls valid; bits measured against a bad anchor are not bits",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn write(dir: &Path, name: &str, rows: &[Value]) {
        std::fs::write(dir.join(name), rows.iter().map(|r| r.to_string() + "\n").collect::<String>()).unwrap();
    }

    fn run(id: &str, group: &str, kind: &str, repeat: usize, exit: i64, fails: &[&str]) -> Value {
        let failures: Vec<Value> = fails.iter().map(|f| json!([f, "AssertionError", "call"])).collect();
        json!({"id": id, "group": group, "kind": kind, "repeat": repeat, "exit": exit, "suite_timeout": false, "harness_error": null, "failures": failures,
               "signature": [exit, false, failures, []]})
    }

    fn fixture(dir: &Path) {
        std::fs::write(dir.join("image.json"), json!({"image_id": "sha256:abc"}).to_string()).unwrap();
        let base = |p: &str, k: usize, sig: Value| json!({"package": p, "repeat": k, "signature": sig, "result": {"harness_error": null, "suite_timeout": false}});
        write(dir, "base_runs.jsonl", &[
            base("good", 0, json!([0])), base("good", 1, json!([0])), base("good", 2, json!([0])),
            base("flaky", 0, json!([0])), base("flaky", 1, json!([1])), base("flaky", 2, json!([0])),
        ]);
        let m = |id: &str, group: &str, kind: &str| json!({"id": id, "group": group, "kind": kind});
        write(dir, "mutants.jsonl", &[
            m("s1", "good::m.py::f", "sentinel"), m("ok", "good::m.py::f", "mutant"), m("flk", "good::m.py::f", "mutant"), m("two", "good::m.py::f", "mutant"),
            m("s2", "good::m.py::g", "sentinel"), m("weak", "good::m.py::g", "mutant"),
            m("s3", "flaky::m.py::h", "sentinel"), m("basebad", "flaky::m.py::h", "mutant"),
        ]);
        let mut rows = vec![run("s1", "good::m.py::f", "sentinel", 0, 1, &["t"]), run("s2", "good::m.py::g", "sentinel", 0, 0, &[]), run("s3", "flaky::m.py::h", "sentinel", 0, 1, &["t"])];
        for k in 0..3 {
            rows.push(run("ok", "good::m.py::f", "mutant", k, 1, &["t1"]));
            rows.push(run("flk", "good::m.py::f", "mutant", k, 1, if k == 1 { &["t1", "t2"] } else { &["t1"] }));
            rows.push(run("weak", "good::m.py::g", "mutant", k, 0, &[]));
            rows.push(run("basebad", "flaky::m.py::h", "mutant", k, 1, &["t"]));
        }
        rows.push(run("two", "good::m.py::f", "mutant", 0, 1, &["t1"]));
        rows.push(run("two", "good::m.py::f", "mutant", 1, 1, &["t1"]));
        write(dir, "oracle_runs.jsonl", &rows);
    }

    #[test]
    fn each_kind_of_bad_oracle_gets_its_own_reason_and_only_the_clean_atom_is_valid() {
        let dir = tempfile::tempdir().unwrap();
        fixture(dir.path());
        let (audits, summary) = audit(dir.path(), 3, true).unwrap();
        let reason = |id: &str| audits.iter().find(|a| a.id == id).unwrap().reason.clone();
        assert_eq!(reason("ok"), None);
        assert_eq!(reason("flk").as_deref(), Some("ORACLE_FLAKY"));
        assert_eq!(reason("two").as_deref(), Some("ORACLE_INCOMPLETE"));
        assert_eq!(reason("weak").as_deref(), Some("ORACLE_WEAK_TEST"));
        assert_eq!(reason("basebad").as_deref(), Some("ORACLE_BASE_INVALID"));
        assert_eq!((summary.atoms, summary.valid), (5, 1));
        assert_eq!(summary.packages_base_invalid, vec!["flaky".to_string()]);
        let flk = audits.iter().find(|a| a.id == "flk").unwrap();
        assert!((flk.oracle_self_consistency - 2.0 / 3.0).abs() < 1e-12);
        // Without the mutation check the untested function is not flagged; that is why the check is not optional in practice.
        let (audits, _) = audit(dir.path(), 3, false).unwrap();
        assert!(audits.iter().find(|a| a.id == "weak").unwrap().oracle_valid);
    }

    #[test]
    fn sealing_gate_refuses_flaky_weak_and_unaudited_atoms_with_err_oracle_invalid() {
        let dir = tempfile::tempdir().unwrap();
        fixture(dir.path());
        let (audits, _) = audit(dir.path(), 3, true).unwrap();
        let store = Store::open_rw(&dir.path().join("store")).unwrap();
        persist(&store, "d", &audits).unwrap();
        assert!(require_valid(&store, "d", &["ok".into()]).is_ok());
        for id in ["flk", "weak", "basebad", "two", "never-audited"] {
            let e = require_valid(&store, "d", &["ok".into(), id.into()]).unwrap_err();
            assert_eq!(e.code, Code::ErrOracleInvalid, "{id}");
        }
        // An audit under another dataset name does not count.
        assert_eq!(require_valid(&store, "other", &["ok".into()]).unwrap_err().code, Code::ErrOracleInvalid);
    }

    #[test]
    fn a_sentinel_run_that_collected_no_tests_does_not_count_as_caught() {
        let dir = tempfile::tempdir().unwrap();
        fixture(dir.path());
        // pytest exits 5 when it collects nothing: the suite never ran, so it noticed nothing.
        let rows: Vec<Value> = lines(&dir.path().join("oracle_runs.jsonl")).unwrap().into_iter().map(|r| if r["id"] == "s1" { run("s1", "good::m.py::f", "sentinel", 0, 5, &[]) } else { r }).collect();
        write(dir.path(), "oracle_runs.jsonl", &rows);
        let (audits, _) = audit(dir.path(), 3, true).unwrap();
        assert_eq!(audits.iter().find(|a| a.id == "ok").unwrap().reason.as_deref(), Some("ORACLE_WEAK_TEST"));
    }

    #[test]
    fn a_group_that_names_two_functions_is_invalid_and_each_id_is_audited_once() {
        // A property getter and its setter share a qualified name, so they share a group and their ids collide.
        let dir = tempfile::tempdir().unwrap();
        fixture(dir.path());
        let mut list = lines(&dir.path().join("mutants.jsonl")).unwrap();
        list.push(json!({"id": "s1", "group": "good::m.py::f", "kind": "sentinel"}));
        list.push(json!({"id": "ok", "group": "good::m.py::f", "kind": "mutant"}));
        write(dir.path(), "mutants.jsonl", &list);
        let (audits, summary) = audit(dir.path(), 3, true).unwrap();
        assert_eq!(audits.iter().filter(|a| a.id == "ok").count(), 1);
        assert_eq!(audits.iter().find(|a| a.id == "ok").unwrap().reason.as_deref(), Some("ORACLE_AMBIGUOUS_GROUP"));
        assert_eq!((summary.atoms, summary.valid), (5, 0));
        // The other group of the same package is untouched.
        assert_eq!(audits.iter().find(|a| a.id == "weak").unwrap().reason.as_deref(), Some("ORACLE_WEAK_TEST"));
    }

    #[test]
    fn a_record_without_an_image_digest_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        fixture(dir.path());
        std::fs::write(dir.path().join("image.json"), "{}").unwrap();
        assert_eq!(audit(dir.path(), 3, true).unwrap_err().code, Code::ErrOracleInvalid);
        assert_eq!(audit(dir.path(), 1, true).unwrap_err().code, Code::ErrValidation);
    }
}
