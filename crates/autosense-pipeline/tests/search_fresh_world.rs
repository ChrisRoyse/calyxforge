//! Track B on a fresh world: the search sees Design-Train shadows, labels and
//! groups only. The hidden constants are used here, in the test, to check
//! what it found.

use autosense::split::{Split, assign};
use autosense_pipeline::cohort::Atom;
use autosense_pipeline::search::track_b;
use autosense_shadowbox::generate;
use std::collections::BTreeMap;

/// True when `a` and `b` determine each other on these rows.
fn bijective(a: &[usize], b: &[usize]) -> bool {
    let (mut f, mut g) = (BTreeMap::new(), BTreeMap::new());
    a.iter().zip(b).all(|(x, y)| *f.entry(*x).or_insert(*y) == *y && *g.entry(*y).or_insert(*x) == *x)
}

#[test]
fn search_recovers_every_hidden_constant_and_both_outcome_invariants() {
    let (shadows, truths) = generate(105, "sw", 1200);
    let atoms: Vec<Atom> = shadows.iter().map(|s| Atom { id: s.id.clone(), table: s.table, text: s.text.clone(), graph: s.graph }).collect();
    let mut gid: BTreeMap<&str, usize> = BTreeMap::new();
    let group: Vec<usize> = truths.iter().map(|t| { let n = gid.len(); *gid.entry(t.group.as_str()).or_insert(n) }).collect();
    let train: Vec<usize> = (0..atoms.len()).filter(|i| assign("search-105", &truths[*i].group) == Split::DesignTrain).collect();
    let pick = |v: &[usize]| train.iter().map(|i| v[*i]).collect::<Vec<_>>();
    let y: Vec<usize> = truths.iter().map(|t| t.y as usize).collect();
    let train_atoms: Vec<Atom> = train.iter().map(|i| atoms[*i].clone()).collect();
    let report = track_b(&train_atoms, &pick(&y), &pick(&group), 32);
    println!("level1 {} level2 {} fields {:?}", report.considered_level1, report.considered_level2, report.word_fields.iter().map(Vec::len).collect::<Vec<_>>());
    for p in &report.proposals {
        println!("{:8} id {:.3} y {:.3} levels {} {}", p.proposed_for, p.design_identity_bits, p.design_outcome_bits, p.spec.levels, p.show);
    }
    assert!(report.proposals.len() <= 32);
    // Checked on ALL rows, including the three splits the search never saw.
    let targets: Vec<(&str, Vec<usize>)> = (0..5)
        .map(|j| (["k1", "k2", "k3", "k4", "k5"][j], truths.iter().map(|t| t.k[j] as usize).collect()))
        .chain([
            ("parity", truths.iter().map(|t| ((t.k[0] + t.k[2]) % 2) as usize).collect()),
            ("phase", truths.iter().map(|t| ((t.k[1] + t.k[3]) % 3) as usize).collect()),
        ])
        .collect();
    for (name, target) in &targets {
        let found = report.proposals.iter().any(|p| bijective(&p.spec.values(&atoms), target));
        assert!(found, "no proposal equals {name}");
    }
}
