//! Module 3 refusals: a candidate is rejected before any estimator sees it.

use autosense::error::Code;
use autosense::split::Split;
use autosense_assay::mat::Mat;
use autosense_pipeline::candidates::{Source, degenerate};
use autosense_pipeline::cohort::{Atom, Cohort};
use sha2::{Digest, Sha256};

fn cohort() -> Cohort {
    let atoms = (0..3).map(|i| Atom { id: format!("a{i}"), table: [i as f64; 8], text: "x".into(), graph: [0; 4] }).collect();
    Cohort { atoms, y: vec![0, 1, 0], item: vec![0, 1, 2], group: vec![0, 1, 2], group_name: vec!["g0".into(), "g1".into(), "g2".into()], split: vec![Split::DesignTrain; 3] }
}

fn embedding(dir: &std::path::Path, values: &[f32], determinism: [&str; 2], lie_about_hash: bool) -> Source {
    let bytes: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
    std::fs::write(dir.join("r.f32"), &bytes).unwrap();
    std::fs::write(dir.join("ids.txt"), "a0\na1\na2\n").unwrap();
    let sha = if lie_about_hash { "00".repeat(32) } else { hex::encode(Sha256::digest(&bytes)) };
    Source::Embedding {
        name: "t".into(),
        track: "test".into(),
        signal_kind: "learned_encoder".into(),
        file: "r.f32".into(),
        ids_file: "ids.txt".into(),
        cols: 1,
        sha256: sha,
        model_sha256: "none".into(),
        determinism: [determinism[0].into(), determinism[1].into()],
        ids_sha256: None,
    }
}

#[test]
fn a_reading_whose_ids_file_changed_after_it_was_pinned_is_refused() {
    // The ids file gives the row order. Swapping two lines moves every reading to another atom without touching the reading file.
    let dir = tempfile::tempdir().unwrap();
    let unpinned = embedding(dir.path(), &[1.0, 2.0, 3.0], ["aa", "aa"], false);
    let text = serde_json::to_string(&unpinned).unwrap();
    assert!(!text.contains("ids_sha256"), "a record written before the pin existed must read back to the same bytes");
    let mut v: serde_json::Value = serde_json::from_str(&text).unwrap();
    v["ids_sha256"] = serde_json::json!(hex::encode(Sha256::digest(b"a0
a1
a2
")));
    let pinned: Source = serde_json::from_value(v).unwrap();
    assert_eq!(pinned.reading(&cohort(), dir.path()).unwrap().data, vec![1.0, 2.0, 3.0]);
    std::fs::write(dir.path().join("ids.txt"), "a1
a0
a2
").unwrap();
    assert_eq!(unpinned.reading(&cohort(), dir.path()).unwrap().data, vec![2.0, 1.0, 3.0], "unpinned: the swap goes unnoticed");
    assert_eq!(pinned.reading(&cohort(), dir.path()).unwrap_err().code, Code::ErrSealMismatch);
}

#[test]
fn a_transform_whose_two_runs_differ_is_refused() {
    // Edge case 4: e.g. a transform that reads the wall clock.
    let dir = tempfile::tempdir().unwrap();
    let s = embedding(dir.path(), &[1.0, 2.0, 3.0], ["aa", "bb"], false);
    let err = s.reading(&cohort(), dir.path()).unwrap_err();
    assert_eq!(err.code, Code::ErrNondeterministicTransform);
}

#[test]
fn a_reading_file_that_does_not_match_its_pin_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let s = embedding(dir.path(), &[1.0, 2.0, 3.0], ["aa", "aa"], true);
    assert_eq!(s.reading(&cohort(), dir.path()).unwrap_err().code, Code::ErrSealMismatch);
}

#[test]
fn constant_and_non_finite_readings_are_refused_and_a_good_one_loads() {
    let dir = tempfile::tempdir().unwrap();
    let constant = embedding(dir.path(), &[4.0, 4.0, 4.0], ["aa", "aa"], false);
    let err = constant.reading(&cohort(), dir.path()).unwrap_err();
    assert_eq!(err.code, Code::ErrSyntaxOrSandbox);
    assert!(err.message.starts_with("DEGENERATE_OUTPUT"));
    assert!(degenerate("n", &Mat::from_rows(&[vec![1.0], vec![f64::NAN]])).is_err());
    let good = embedding(dir.path(), &[1.0, 2.0, 3.0], ["aa", "aa"], false);
    assert_eq!(good.reading(&cohort(), dir.path()).unwrap().data, vec![1.0, 2.0, 3.0]);
}
