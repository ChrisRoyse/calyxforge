//! The gate on a FRESH ShadowBox world (seed 104, never the sealed cohort),
//! with the true hidden constants as readings. Every candidate here has a
//! known right answer; the gate must give it.

use autosense::split::{Split, assign};
use autosense_assay::mat::Mat;
use autosense_assay::stack::StackOpts;
use autosense_pipeline::anchors::{IdentitySide, Outcome};
use autosense_pipeline::gate::{PlantedTruth, Seated, Verdict, assay_identity, assay_outcome};
use autosense_pipeline::redundancy::redundancy;
use autosense_shadowbox::{MODULI, generate};
use rand::Rng;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use std::collections::BTreeMap;

// scripts/planted_truth.py 6 200000 and scripts/planted_truth.py 249 20000
const OUTCOME_TRUTH: PlantedTruth = PlantedTruth { weak_bits: 0.1483, strong_bits: 1.6234 };
const IDENTITY_TRUTH: PlantedTruth = PlantedTruth { weak_bits: 0.1825, strong_bits: 2.7917 };

struct World {
    y: Vec<usize>,
    group: Vec<usize>,
    rows: BTreeMap<&'static str, Vec<usize>>,
    consts: Vec<Mat>,
    parity: Mat,
    phase: Mat,
}

fn world(seed: u64) -> World {
    let (_, truths) = generate(seed, "fw", 1200);
    let mut gid: BTreeMap<String, usize> = BTreeMap::new();
    let mut group = Vec::new();
    let mut rows: BTreeMap<&'static str, Vec<usize>> = BTreeMap::new();
    for (i, t) in truths.iter().enumerate() {
        let next = gid.len();
        group.push(*gid.entry(t.group.clone()).or_insert(next));
        rows.entry(assign(&format!("fresh-{seed}"), &t.group).as_str()).or_default().push(i);
    }
    let hot = |f: &dyn Fn(&[u64; 5]) -> u64, levels: usize| Mat::one_hot(&truths.iter().map(|t| f(&t.k) as usize).collect::<Vec<_>>(), levels);
    World {
        y: truths.iter().map(|t| t.y as usize).collect(),
        group,
        rows,
        consts: (0..5).map(|j| hot(&|k| k[j], MODULI[j] as usize)).collect(),
        parity: hot(&|k| (k[0] + k[2]) % 2, 2),
        phase: hot(&|k| (k[1] + k[3]) % 3, 3),
    }
}

#[test]
fn outcome_gate_gives_the_known_answers() {
    let w = world(104);
    let train: Vec<usize> = [Split::DesignTrain, Split::DesignSelect].iter().flat_map(|s| w.rows[s.as_str()].clone()).collect();
    let prob = Outcome::new(6, &w.y, &w.group, train, w.rows[Split::EvalCertify.as_str()].clone(), StackOpts::default());
    let run = |seated: &[Seated], name: &str, cand: &Mat| {
        let r = assay_outcome(&prob, &w.y, &w.group, seated, name, cand, OUTCOME_TRUTH, 1).unwrap();
        println!("{}", serde_json::to_string(&r).unwrap());
        r
    };
    let k1 = run(&[], "k1 alone", &w.consts[0]);
    assert_eq!(k1.verdict, Verdict::NotAdmitted, "{}", k1.reason);
    // Edge case 7: a primary-key lookup. It returns the memorised label for
    // atoms of the lineage groups it was built on and nothing for the rest.
    let seen: std::collections::BTreeSet<usize> = prob.train_rows.iter().copied().collect();
    let lookup = Mat::from_rows(&(0..w.y.len()).map(|i| (0..6).map(|c| if seen.contains(&i) && w.y[i] == c { 1.0 } else { 0.0 }).collect()).collect::<Vec<_>>());
    let key = run(&[], "primary-key lookup", &lookup);
    assert!(key.fingerprint_detected, "train fit {:?}, held-out upper {}", key.train_fit_bits, key.gain.upper);
    assert_eq!(key.verdict, Verdict::NotAdmitted);
    assert!(key.reason.starts_with("ERR_FINGERPRINT_KEY_DETECTED"), "{}", key.reason);
    let parity = run(&[], "parity", &w.parity);
    assert!(!parity.fingerprint_detected);
    assert_eq!(parity.verdict, Verdict::Admitted, "{}", parity.reason);
    assert!(parity.controls.iter().all(|c| c.pass));

    let r_par = prob.read(&w.parity);
    let seat_par = Seated { name: "parity", raw: &w.parity, readings: &r_par };
    let phase = run(&[Seated { ..seat_par }], "phase", &w.phase);
    assert_eq!(phase.verdict, Verdict::Admitted, "{}", phase.reason);

    // Edge case 6: a 45-degree rotation of two seated senses adds nothing.
    let r_ph = prob.read(&w.phase);
    let seat_ph = Seated { name: "phase", raw: &w.phase, readings: &r_ph };
    let r = std::f64::consts::FRAC_1_SQRT_2;
    let rot = Mat::from_rows(&(0..w.parity.rows).map(|i| vec![r * (w.parity.row(i)[0] + w.phase.row(i)[0]), r * (w.parity.row(i)[1] - w.phase.row(i)[1])]).collect::<Vec<_>>());
    let rotated = run(&[Seated { ..seat_par }, Seated { ..seat_ph }], "rotation of parity and phase", &rot);
    assert_ne!(rotated.verdict, Verdict::Admitted);
    assert!(rotated.gain.lower < 0.05);
    // With the outcome fully explained the planted controls cannot be seen,
    // so the gate must say it has not measured, not that the candidate failed,
    // and not that more data would settle it.
    assert_eq!(rotated.verdict, Verdict::ControlFailed, "{}", rotated.reason);
    assert_eq!(serde_json::to_string(&rotated.verdict).unwrap(), "\"CONTROL_FAILED\"");
    assert!(!rotated.gate_usable);
}

#[test]
fn identity_gate_seats_five_constants_and_rejects_the_rest() {
    let w = world(104);
    let fit = IdentitySide::leave_one_out(&w.rows[Split::DesignSelect.as_str()], &w.group);
    let eval = IdentitySide::leave_one_out(&w.rows[Split::EvalCertify.as_str()], &w.group);
    let names = ["k1", "k2", "k3", "k4", "k5"];
    let mut seated: Vec<(&str, &Mat)> = Vec::new();
    for j in [1usize, 3, 0, 2, 4] {
        let r = assay_identity(&fit, &eval, &seated, names[j], &w.consts[j], IDENTITY_TRUTH, 2).unwrap();
        println!("{}", serde_json::to_string(&r).unwrap());
        assert_eq!(r.verdict, Verdict::Admitted, "{}: {}", names[j], r.reason);
        seated.push((names[j], &w.consts[j]));
    }
    let copy = assay_identity(&fit, &eval, &seated, "copy of k1", &w.consts[0], IDENTITY_TRUTH, 3).unwrap();
    println!("{}", serde_json::to_string(&copy).unwrap());
    assert_eq!(copy.verdict, Verdict::NotAdmitted, "{}", copy.reason);
    // A per-atom categorical drawn independently of everything: zero bits.
    let mut rng = ChaCha8Rng::seed_from_u64(77);
    let nuisance = Mat::one_hot(&(0..w.y.len()).map(|_| rng.random_range(0..6)).collect::<Vec<_>>(), 6);
    let junk = assay_identity(&fit, &eval, &seated[..1], "independent per-atom categorical", &nuisance, IDENTITY_TRUTH, 4).unwrap();
    println!("{}", serde_json::to_string(&junk).unwrap());
    assert_eq!(junk.verdict, Verdict::NotAdmitted, "{}", junk.reason);

    // A reading computed from the atom's row index is NOT a zero: the index
    // encodes the trajectory (the value multiset per trajectory has 2.9 bits
    // of entropy over 1,200 trajectories), and the gate reads some of it. No
    // statistic can tell this from a real sense. It is kept out by the
    // sandbox's input schema, which gives a transform no id and no row order.
    let keyed = Mat::one_hot(&(0..w.y.len()).map(|i| (i * 7919 + i / 13) % 6).collect::<Vec<_>>(), 6);
    let fp = assay_identity(&fit, &eval, &seated[..1], "index-derived fingerprint", &keyed, IDENTITY_TRUTH, 4).unwrap();
    println!("{}", serde_json::to_string(&fp).unwrap());
    assert!(fp.gain.lower > 0.05, "an index-derived reading carries identity bits");
}

#[test]
fn redundancy_catches_a_monotone_twin_and_passes_independent_constants() {
    let w = world(104);
    let rows = &w.rows[Split::DesignSelect.as_str()];
    let scalar = Mat::from_rows(&(0..w.y.len()).map(|i| vec![((i * 31) % 97) as f64 + 1.0]).collect::<Vec<_>>());
    let twin = Mat { rows: scalar.rows, cols: 1, data: scalar.data.iter().map(|v| v.ln()).collect() };
    let t = redundancy(&twin, &scalar, "scalar", rows, &w.group, 5);
    println!("{}", serde_json::to_string(&t).unwrap());
    assert!(t.monotone_twin && t.verdict == "REDUNDANT");
    let d = redundancy(&w.consts[4], &w.consts[1], "k2", rows, &w.group, 5);
    println!("{}", serde_json::to_string(&d).unwrap());
    assert_eq!(d.verdict, "DISTINCT");
    let c = redundancy(&w.consts[4], &w.consts[4], "k5", rows, &w.group, 5);
    println!("{}", serde_json::to_string(&c).unwrap());
    assert_eq!(c.verdict, "REDUNDANT");
}

/// A constant reading has no rank correlation with anything. A statistic that
/// could not be computed must not clear the pair as DISTINCT.
#[test]
fn redundancy_that_cannot_be_measured_is_not_distinct() {
    let w = world(104);
    let rows = &w.rows[Split::DesignSelect.as_str()];
    let flat = Mat::from_rows(&vec![vec![3.0]; w.y.len()]);
    let scalar = Mat::from_rows(&(0..w.y.len()).map(|i| vec![((i * 31) % 97) as f64 + 1.0]).collect::<Vec<_>>());
    let r = redundancy(&flat, &scalar, "scalar", rows, &w.group, 5);
    println!("{}", serde_json::to_string(&r).unwrap());
    assert!(r.spearman_abs.is_none() || r.centroid_nmi.is_none(), "the precondition: a statistic is missing");
    assert_eq!(r.verdict, "UNRESOLVED");
}

/// 20 lineage groups of 100 identical rows each. Two thousand rows look like a
/// lot of evidence; twenty groups are not. A row-level interval on rho calls
/// a moderate correlation DISTINCT; a group-level one must leave it open.
#[test]
fn redundancy_interval_counts_lineage_groups_not_rows() {
    let (groups, per) = (20usize, 100usize);
    let a_g: Vec<f64> = (0..groups).map(|g| ((g * 37 % 20) as f64) / 20.0).collect();
    let b_g: Vec<f64> = (0..groups).map(|g| 0.4 * a_g[g] + 0.6 * (((g * 53 + 7) % 20) as f64) / 20.0).collect();
    let n = groups * per;
    let group: Vec<usize> = (0..n).map(|i| i / per).collect();
    let a = Mat::from_rows(&(0..n).map(|i| vec![a_g[i / per]]).collect::<Vec<_>>());
    let b = Mat::from_rows(&(0..n).map(|i| vec![b_g[i / per]]).collect::<Vec<_>>());
    let rows: Vec<usize> = (0..n).collect();
    let r = redundancy(&a, &b, "b", &rows, &group, 9);
    println!("{}", serde_json::to_string(&r).unwrap());
    assert_eq!(r.groups, groups);
    assert!(r.spearman_abs.unwrap() < 0.6, "the point estimate is moderate");
    assert_eq!(r.verdict, "UNRESOLVED", "twenty groups cannot rule out rho above 0.6");
}
