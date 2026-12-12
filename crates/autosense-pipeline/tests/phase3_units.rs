//! The Track C importer, the collision miner and the sealed-test scorers, on
//! fresh worlds whose hidden constants only the test reads.

use autosense::split::Split;
use autosense_pipeline::candidates::Source;
use autosense_pipeline::cohort::{Atom, Cohort};
use autosense_pipeline::collisions::mine;
use autosense_pipeline::dsl::{Expr, Spec};
use autosense_pipeline::llm_import::{Ctx, import};
use autosense_pipeline::search::word_fields;
use autosense_pipeline::sealed_test::{ArmResult, binary_readout, ece, merkle_root, merkle_root_values, score_predictions};
use autosense_pipeline::sleep::Cand;
use autosense_shadowbox::generate;
use serde_json::json;
use std::collections::BTreeMap;

fn world(seed: u64, trajectories: usize) -> (Cohort, Vec<[u64; 5]>) {
    let (shadows, truths) = generate(seed, "p3", trajectories);
    let atoms: Vec<Atom> = shadows.iter().map(|s| Atom { id: s.id.clone(), table: s.table, text: s.text.clone(), graph: s.graph }).collect();
    let mut gid: BTreeMap<String, usize> = BTreeMap::new();
    let group: Vec<usize> = truths.iter().map(|t| { let n = gid.len(); *gid.entry(t.group.clone()).or_insert(n) }).collect();
    let mut group_name = vec![String::new(); gid.len()];
    gid.iter().for_each(|(k, v)| group_name[*v] = k.clone());
    let k = truths.iter().map(|t| { let mut a = [0u64; 5]; (0..5).for_each(|j| a[j] = t.k[j] as u64); a }).collect();
    let n = atoms.len();
    (Cohort { atoms, y: truths.iter().map(|t| t.y as usize).collect(), item: group.clone(), group, group_name, split: vec![Split::DesignTrain; n] }, k)
}

fn bijective(a: &[usize], b: &[usize]) -> bool {
    let (mut f, mut g) = (BTreeMap::new(), BTreeMap::new());
    a.iter().zip(b).all(|(x, y)| *f.entry(*x).or_insert(*y) == *y && *g.entry(*y).or_insert(*x) == *x)
}

#[test]
fn importer_rejects_what_it_must_and_reasons_name_the_fault() {
    let (c, _) = world(301, 120);
    let fields = word_fields(&c.atoms);
    let ctx = Ctx { atoms: &c.atoms, group: &c.group, fields: &fields };
    let t = |c: usize| json!({"op": "table", "col": c});
    let cases = [
        (json!({"levels": 2, "expr": {"op": "exec", "code": "import os"}}), "unknown op"),
        (json!({"levels": 2, "expr": {"op": "word_lut", "field": 0}}), "word_lut must be"),
        (json!({"levels": 2, "expr": {"op": "table", "col": 8}}), "out of range"),
        (json!({"levels": 2, "expr": {"op": "graph", "col": 4}}), "out of range"),
        (json!({"levels": 13, "expr": t(0)}), "'levels'"),
        (json!({"levels": 1, "expr": t(0)}), "'levels'"),
        (json!({"expr": t(0)}), "'levels'"),
        (json!({"levels": 2, "expr": {"op": "sub", "a": t(0), "b": t(0)}}), "DEGENERATE_OUTPUT"),
        (json!({"levels": 2, "expr": {"op": "add", "a": {"op": "word_lut", "field": 99}, "b": t(0)}}), "out of range"),
        (json!({"levels": 2, "expr": {"op": "mod", "of": t(0), "m": 1}}), "'m'"),
        (json!("table[0]"), "'levels'"),
    ];
    for (raw, want) in &cases {
        let got = import(raw, "local-llm", &ctx).expect_err(&raw.to_string());
        assert!(got.contains(want), "{raw}: reason '{got}' lacks '{want}'");
    }
    // Nesting: depth 6 is the last one accepted.
    let nest = |d: usize| (0..d).fold(t(0), |e, _| json!({"op": "add", "a": e, "b": t(1)}));
    assert!(import(&json!({"levels": 6, "expr": nest(6)}), "local-llm", &ctx).is_ok());
    assert!(import(&json!({"levels": 6, "expr": nest(7)}), "local-llm", &ctx).unwrap_err().contains("nests deeper"));
}

#[test]
fn importer_computes_what_the_text_says_and_fits_lookups_that_recover_hidden_constants() {
    let (c, k) = world(302, 600);
    let fields = word_fields(&c.atoms);
    let ctx = Ctx { atoms: &c.atoms, group: &c.group, fields: &fields };
    // A numeric candidate equals the arithmetic done by hand here.
    let spec = import(&json!({"levels": 3, "expr": {"op": "add", "a": {"op": "table", "col": 1}, "b": {"op": "graph", "col": 2}}}), "local-llm", &ctx).unwrap();
    let by_hand: Vec<usize> = c.atoms.iter().map(|a| ((a.table[1].round() as i64 + a.graph[2] as i64).rem_euclid(3)) as usize).collect();
    assert_eq!(spec.values(&c.atoms), by_hand);
    assert_eq!(spec.track, "local-llm");
    // Lookup candidates: over every (field, table column, modulus) the model could
    // name, the two constants that live in the text are both recovered.
    // Constants in Z_3 are where the sign of the fit matters; each must be found by "add" and by "sub" separately.
    let mut found: BTreeMap<&str, [bool; 5]> = BTreeMap::new();
    let numeric: Vec<serde_json::Value> = (0..8).map(|c| json!({"op": "table", "col": c})).chain((0..4).map(|c| json!({"op": "graph", "col": c}))).collect();
    for f in 0..fields.len() {
        for x in &numeric {
            for m in [2, 3] {
                for (op, lut_first) in [("add", true), ("sub", true), ("sub", false)] {
                    let lut = json!({"op": "word_lut", "field": f});
                    let (a, b) = if lut_first { (lut, x.clone()) } else { (x.clone(), lut) };
                    if let Ok(s) = import(&json!({"levels": m, "expr": {"op": op, "a": a, "b": b}}), "local-llm", &ctx) {
                        let v = s.values(&c.atoms);
                        let key = match (op, lut_first) { ("add", _) => "add", (_, true) => "lut-x", _ => "x-lut" };
                        for j in 0..5 {
                            found.entry(key).or_insert([false; 5])[j] |= bijective(&v, &k.iter().map(|r| r[j] as usize).collect::<Vec<_>>());
                        }
                    }
                }
            }
        }
    }
    println!("constants recovered through a fitted lookup, by form: {found:?}");
    // k3 (Z_2) and k4 (Z_3) are the two constants that live partly in the text.
    for form in ["add", "lut-x", "x-lut"] {
        assert!(found[form][2] && found[form][3], "form {form} did not recover both text constants: {:?}", found[form]);
    }
}

#[test]
fn miner_pairs_differ_in_label_and_group_and_use_each_atom_once() {
    let (c, k) = world(303, 200);
    // A panel that reads one hidden constant: atoms sharing it collide.
    let reading = |j: usize| {
        let spec = Spec::new("test", Expr::Table { col: 0 }, 2);
        let mut m = autosense_assay::mat::Mat::zeros(c.atoms.len(), 3);
        for (i, r) in k.iter().enumerate() {
            m.data[i * 3 + r[j] as usize] = 1.0;
        }
        Cand { source: Source::Dsl { spec }, reading: m }
    };
    let report = mine(&c, &[reading(1)], 40).unwrap();
    assert_eq!(report.rows, c.atoms.len());
    assert!(!report.collisions.is_empty() && report.collisions.len() <= 40);
    let row: BTreeMap<&str, usize> = c.atoms.iter().enumerate().map(|(i, a)| (a.id.as_str(), i)).collect();
    let mut used = std::collections::BTreeSet::new();
    for col in &report.collisions {
        let (i, j) = (row[col.a.as_str()], row[col.b.as_str()]);
        assert_ne!(c.y[i], c.y[j]);
        assert_ne!(c.group[i], c.group[j]);
        assert_eq!((col.y_a, col.y_b), (c.y[i], c.y[j]));
        assert!(used.insert(i) && used.insert(j), "an atom appears in two packets");
        // The panel truly cannot tell the pair apart.
        assert_eq!(k[i][1], k[j][1]);
        assert!(col.phi_cosine > 0.999);
        // A packet carries shadows only.
        let keys: Vec<&str> = col.shadows_a.as_object().unwrap().keys().map(String::as_str).collect();
        assert_eq!(keys, ["graph", "table", "text"]);
    }
    // One constant in Z_3 says nothing about the label on its own: surprise stays near the entropy.
    assert!((report.mean_surprise_bits - report.label_entropy_bits).abs() < 0.15, "{} vs {}", report.mean_surprise_bits, report.label_entropy_bits);
    assert_eq!(report.high_loss_by_label.iter().map(|p| p.1).sum::<usize>(), c.atoms.len() / 10);
}

#[test]
fn calibration_error_matches_cases_with_known_answers() {
    assert_eq!(ece(&[], &[]), None);
    // Says 1.0, always wrong: error 1.
    assert_eq!(ece(&[1.0; 4], &[false; 4]), Some(1.0));
    // Says 0.75, right three times in four: error 0.
    assert!(ece(&[0.75; 4], &[true, true, true, false]).unwrap().abs() < 1e-12);
    // Two bins: (0.25 said, 0 right) on half the rows, (0.95 said, all right) on the other half.
    let e = ece(&[0.25, 0.25, 0.95, 0.95], &[false, false, true, true]).unwrap();
    assert!((e - (0.5 * 0.25 + 0.5 * 0.05)).abs() < 1e-12, "{e}");
    // 0.62 and 0.78 fall in different tenths; merged into one bin the answer would be 0.20.
    let e = ece(&[0.62, 0.62, 0.78, 0.78], &[false, false, true, true]).unwrap();
    assert!((e - (0.5 * 0.62 + 0.5 * 0.22)).abs() < 1e-12, "{e}");
}

#[test]
fn predictions_are_scored_against_labels_and_silence_counts_as_wrong() {
    let (c, _) = world(304, 60);
    let rows: Vec<usize> = (0..c.atoms.len()).collect();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("pred.jsonl");
    // First half answered correctly with confidence 1; third quarter answered wrongly; last quarter silent.
    let n = rows.len();
    let mut body = String::new();
    for &i in &rows[..3 * n / 4] {
        let label = if i < n / 2 { c.y[i] } else { (c.y[i] + 1) % 6 };
        body += &(json!({"id": c.atoms[i].id, "label": label, "confidence": 1.0}).to_string() + "\n");
    }
    std::fs::write(&path, body).unwrap();
    let r = score_predictions(&c, &rows, &path, "arm1").unwrap();
    assert_eq!(r.rows, n);
    assert!((r.coverage - (3 * n / 4) as f64 / n as f64).abs() < 1e-12);
    let acc = r.accuracy.unwrap();
    assert!((acc.mean - (n / 2) as f64 / n as f64).abs() < 1e-12, "{}", acc.mean);
    // Of the answered rows, two thirds are right at stated confidence 1.
    assert!((r.ece.unwrap() - 1.0 / 3.0).abs() < 1e-9, "{:?}", r.ece);
    assert_eq!(r.admitted_senses, 0);
    // A missing file is a refusal, not a zero.
    assert!(score_predictions(&c, &rows, &dir.path().join("absent.jsonl"), "arm1").is_err());
}

#[test]
fn merkle_root_ignores_arm_order_and_moves_when_any_result_moves() {
    let arm = |name: &str, served: bool| ArmResult {
        arm: name.into(), panel: vec![], panel_sha256: vec![], admitted_senses: 0, rows: 10, coverage: 1.0, accuracy: None, ece: None, sufficiency: None,
        gate: json!(null), served, binary: Some(json!(null)), runtime_gate: json!(null), decision_gate: None, selective: None, notes: vec![],
    };
    let (a, b, c) = (arm("a", true), arm("b", false), arm("c", true));
    let root = merkle_root(&[a.clone(), b.clone(), c.clone()]);
    assert_eq!(root, merkle_root(&[c.clone(), a.clone(), b.clone()]));
    assert_ne!(root, merkle_root(&[a.clone(), arm("b", true), c.clone()]));
    assert_ne!(root, merkle_root(&[a.clone(), b.clone()]));
    assert_ne!(merkle_root(&[a]), merkle_root(&[]));
    assert_eq!(root.len(), 64);
}

#[test]
fn an_arm_record_written_before_a_field_existed_reads_back_to_the_same_bytes() {
    // A verdict sealed before `binary` was added has no such key. Reading it and writing it again
    // must give the bytes that were hashed then, or its Merkle root can no longer be recomputed.
    let old = r#"{"arm":"a","panel":[],"panel_sha256":[],"admitted_senses":0,"rows":10,"coverage":1.0,"accuracy":null,"ece":null,"sufficiency":null,"gate":null,"served":true,"runtime_gate":{"status":"x"},"notes":[]}"#;
    let back: ArmResult = serde_json::from_str(old).unwrap();
    assert_eq!(String::from_utf8(serde_json::to_vec(&back).unwrap()).unwrap(), old);
    // A record that did carry the key, even as null, keeps it.
    let newer = old.replace(r#""served":true,"#, r#""served":true,"binary":null,"#);
    let back: ArmResult = serde_json::from_str(&newer).unwrap();
    assert_eq!(String::from_utf8(serde_json::to_vec(&back).unwrap()).unwrap(), newer);
    assert_ne!(merkle_root(&[serde_json::from_str(old).unwrap()]), merkle_root(&[back]));
}

#[test]
fn binary_readout_matches_cases_with_known_answers() {
    // Three classes, class 0 positive, 40 rows in 40 groups: 10 positives.
    let y: Vec<usize> = (0..40).map(|i| if i < 10 { 0 } else { 1 + i % 2 }).collect();
    let g: Vec<usize> = (0..40).collect();
    // A perfect, confident predictor.
    let perfect: Vec<f64> = y.iter().flat_map(|l| (0..3).map(move |k| if k == *l { 1.0 } else { 0.0 })).collect();
    let v = binary_readout(&perfect, 3, &y, &g, 0).unwrap();
    assert_eq!(v["accuracy"]["mean"], 1.0);
    assert!((v["entropy_bits"].as_f64().unwrap() - 0.8112781244591328).abs() < 1e-12); // h2(0.25)
    assert!((v["certified_bits"].as_f64().unwrap() - 0.8112781244591328).abs() < 1e-6);
    assert!(v["fano_error_floor"].as_f64().unwrap() < 1e-6);
    assert_eq!(v["majority_baseline_accuracy"], 0.75);
    // A predictor that only knows the base rate: says "not positive" always, certifies nothing, error ceiling near h2(0.25)/2.
    let prior: Vec<f64> = y.iter().flat_map(|_| [0.25, 0.375, 0.375]).collect();
    let v = binary_readout(&prior, 3, &y, &g, 0).unwrap();
    assert_eq!(v["accuracy"]["mean"], 0.75);
    assert_eq!(v["certified_bits"], 0.0);
    assert!(v["hellman_raviv_error_ceiling"].as_f64().unwrap() >= 0.40);
    assert!(v["fano_error_floor"].as_f64().unwrap() > 0.2);
}

#[test]
fn the_screen_seats_the_largest_or_the_smallest_sufficient_gain_and_never_one_below_delta() {
    use autosense_pipeline::sleep::{ScreenOrder, pick};
    // (candidate index, Design-Select lower bound). 0.049 is below delta and is never eligible.
    let scored = [(3, 0.30), (5, 0.049), (7, 0.06), (9, 0.90), (11, 0.06)];
    assert_eq!(pick(&scored, ScreenOrder::StrongestFirst), Some(9));
    assert_eq!(pick(&scored, ScreenOrder::WeakestFirst), Some(7), "the smallest gain at or above delta; a tie goes to the earlier candidate");
    assert_eq!(pick(&[(1, 0.049), (2, -0.3)], ScreenOrder::WeakestFirst), None);
    assert_eq!(pick(&[(1, 0.049), (2, -0.3)], ScreenOrder::StrongestFirst), None);
    assert_eq!(pick(&[(4, f64::NAN), (6, 0.05)], ScreenOrder::WeakestFirst), Some(6));
}

/// Wire format 2: the root is over the arm values as stored. Writing the
/// verdict to bytes and reading it back must give the same root; adding a key
/// to a stored arm (what a later struct field would do) must move it; arm order
/// must not.
#[test]
fn format_two_root_is_over_stored_values_and_survives_a_round_trip() {
    let arms: Vec<serde_json::Value> = vec![
        serde_json::json!({"arm": "b", "accuracy": {"lower": 0.1, "mean": 0.2333333333333333, "upper": 0.3}, "rows": 7}),
        serde_json::json!({"arm": "a", "ece": 0.012345678901234567, "served": false}),
    ];
    let root = merkle_root_values(&arms);
    let bytes = serde_json::to_vec_pretty(&serde_json::json!({"wire_format": 2, "arms": arms})).unwrap();
    let back: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(root, merkle_root_values(back["arms"].as_array().unwrap()));
    assert_eq!(root, merkle_root_values(&[arms[1].clone(), arms[0].clone()]));
    let mut grown = arms.clone();
    grown[0]["binary"] = serde_json::Value::Null;
    assert_ne!(root, merkle_root_values(&grown));
}
