//! Tier 1 of the runtime gate and the slot geometry handed to Tier 2.

use autosense_assay::mat::Mat;
use autosense_pipeline::candidates::Source;
use autosense_pipeline::cohort::Atom;
use autosense_pipeline::dsl::{Expr, Spec};
use autosense_pipeline::runtime_gate::{FormalIndex, FormalRefusal, SlotModel, content_address, uncovered_for, uncovered_pairs};

fn atom(id: &str, text: &str) -> Atom {
    Atom { id: id.into(), table: [0.0, 1.1, 2.0, 3.0, 4.0, 5.0, 0.2, 1.0], text: text.into(), graph: [0, 1, 2, 5] }
}

#[test]
fn content_address_moves_with_every_field_and_field_boundaries_cannot_be_shifted() {
    let a = atom("ab", "c d");
    let base = content_address(&a);
    assert_eq!(base, content_address(&a.clone()));
    assert_eq!(base.len(), 64);
    let mut b = a.clone();
    b.table[6] = 0.2000001;
    assert_ne!(base, content_address(&b));
    let mut b = a.clone();
    b.graph[3] = 4;
    assert_ne!(base, content_address(&b));
    let mut b = a.clone();
    b.text.push(' ');
    assert_ne!(base, content_address(&b));
    // Moving a character from the text to the id must not collide.
    assert_ne!(content_address(&atom("ab", "c")), content_address(&atom("a", "bc")));
    // -0.0 and 0.0 are different bytes.
    let mut b = a.clone();
    b.table[0] = -0.0;
    assert_ne!(base, content_address(&b));
}

#[test]
fn formal_tier_refuses_each_broken_invariant_with_its_own_code_and_passes_the_honest_query() {
    let corpus = vec![atom("a1", "pump amber"), atom("a2", "valve jade")];
    let index = FormalIndex::build(&corpus, 6);
    let spec = Spec::new("test", Expr::Add { a: Box::new(Expr::Table { col: 0 }), b: Box::new(Expr::Graph { col: 1 }) }, 2);
    let sense = Source::Dsl { spec };
    let senses = [&sense];
    assert_eq!(index.check(&corpus[0], Some(5), &senses), Ok(()));
    let code = |r: Result<(), FormalRefusal>| serde_json::to_value(r.unwrap_err()).unwrap()["code"].as_str().unwrap().to_owned();
    assert_eq!(code(index.check(&corpus[0], Some(6), &senses)), "OUT_OF_SCOPE");
    assert_eq!(code(index.check(&corpus[0], None, &senses)), "OUT_OF_SCOPE");
    assert_eq!(code(index.check(&atom("zz", "pump amber"), Some(0), &senses)), "NOT_IN_CORPUS");
    assert_eq!(code(index.check(&atom("a1", "pump amber "), Some(0), &senses)), "CONTENT_ADDRESS_MISMATCH");
    for (j, v) in [(0, f64::NAN), (3, f64::INFINITY), (7, 6.5), (1, -1.5)] {
        let mut bad = corpus[0].clone();
        bad.table[j] = v;
        assert_eq!(code(index.check(&bad, Some(0), &senses)), "SCHEMA_INVALID", "table[{j}] = {v}");
    }
    let mut bad = corpus[0].clone();
    bad.graph[2] = 6;
    assert_eq!(code(index.check(&bad, Some(0), &senses)), "SCHEMA_INVALID");
    let mut bad = corpus[0].clone();
    bad.text = "  ".into();
    assert_eq!(code(index.check(&bad, Some(0), &senses)), "SCHEMA_INVALID");
    // Schema is judged before provenance: a malformed record is not looked up.
    let mut bad = atom("zz", "x");
    bad.table[0] = f64::NAN;
    assert_eq!(code(index.check(&bad, Some(0), &senses)), "SCHEMA_INVALID");
}

/// A sense with levels 0..4 that reads `label % 3` the way an unreduced sum does:
/// phase 0 -> {0 or 3}, phase 1 -> {1 or 4}, phase 2 -> {2}; the mix differs by label.
fn phase_world() -> (Mat, Vec<usize>, Vec<usize>) {
    let (mut values, mut y) = (Vec::new(), Vec::new());
    for i in 0..1200usize {
        let label = i % 6;
        let high = if label < 3 { i % 4 == 0 } else { i % 3 == 0 };
        let level = match label % 3 { 0 => if high { 3 } else { 0 }, 1 => if high { 4 } else { 1 }, _ => 2 };
        values.push(level);
        y.push(label);
    }
    (Mat::one_hot(&values, 6), y, (0..1200).collect())
}

#[test]
fn a_slot_that_reads_part_of_the_label_separates_exactly_the_pairs_it_can() {
    let (reading, y, rows) = phase_world();
    let m = SlotModel::fit("phase", &reading, &rows, &y, 6);
    for a in 0..6 {
        for b in 0..6 {
            assert_eq!(m.separable[a][b], a % 3 != b % 3, "labels {a} and {b}");
        }
    }
    // Matched is an exemplar identical to the query for the true label and for its look-alike label...
    let p = m.produced(reading.row(0));
    assert_eq!(m.matched(0, &p), p);
    assert_eq!(m.matched(3, &p), p);
    // ...and a different vector for a label the slot can tell apart.
    assert_ne!(m.matched(1, &p), p);
    assert!(m.matched(9, &p).is_empty());
    // Alone it leaves the same-phase pairs uncovered; with a parity slot nothing is left.
    let gaps = uncovered_pairs(&[&m], 6);
    assert_eq!(gaps, vec![(0, 3), (1, 4), (2, 5), (3, 0), (4, 1), (5, 2)]);
    let parity = SlotModel::fit("parity", &Mat::one_hot(&y.iter().map(|l| l / 3).collect::<Vec<_>>(), 2), &rows, &y, 6);
    assert!(uncovered_pairs(&[&m, &parity], 6).is_empty());
    // Per claim: a claim of label 3 could be hiding a true label 0, and nothing else.
    assert_eq!(uncovered_for(&[&m], 6, 3), vec![0]);
    assert_eq!(uncovered_for(&[&parity], 6, 3), vec![4, 5]);
    assert!(uncovered_for(&[&m, &parity], 6, 3).is_empty());
}

#[test]
fn a_slot_that_reads_nothing_about_the_label_separates_no_pair() {
    let y: Vec<usize> = (0..600).map(|i| i % 6).collect();
    let noise: Vec<usize> = (0..600).map(|i| (i / 6) % 4).collect();
    let rows: Vec<usize> = (0..600).collect();
    let m = SlotModel::fit("noise", &Mat::one_hot(&noise, 4), &rows, &y, 6);
    assert!(m.separable.iter().flatten().all(|s| !s));
    assert_eq!(uncovered_pairs(&[&m], 6).len(), 30);
}
