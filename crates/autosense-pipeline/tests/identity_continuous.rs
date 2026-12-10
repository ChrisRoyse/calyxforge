//! The identity gate on a CONTINUOUS reading (a noisy embedding of one hidden
//! constant), fresh world seed 106. A copy, a negation, a doubling, a
//! rotation and sin(3a) of the candidate are functions of it and must add
//! nothing given it. The first identity estimator failed this: its ridge
//! penalty let a second copy of an instrument buy weight at half price.

use autosense::split::{Split, assign};
use autosense_assay::mat::Mat;
use autosense_assay::synth::normal;
use autosense_pipeline::anchors::IdentitySide;
use autosense_pipeline::gate::{Expect, PlantedTruth, Verdict, assay_identity};
use autosense_shadowbox::generate;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use std::collections::BTreeMap;

fn run(label: &str, dims: usize, noise: f64, key: impl Fn(&[u64; 5]) -> usize, max_bits: f64) {
    let (_, truths) = generate(106, "ic", 1200);
    let mut gid: BTreeMap<&str, usize> = BTreeMap::new();
    let group: Vec<usize> = truths.iter().map(|t| { let n = gid.len(); *gid.entry(t.group.as_str()).or_insert(n) }).collect();
    let rows = |s: Split| (0..truths.len()).filter(|i| assign("ic-106", &truths[*i].group) == s).collect::<Vec<_>>();
    let mut rng = ChaCha8Rng::seed_from_u64(9);
    // One cluster centre per key value, plus per-atom noise.
    let centres: Vec<Vec<f64>> = (0..72).map(|_| (0..dims).map(|_| normal(&mut rng)).collect()).collect();
    let reading = Mat::from_rows(&truths.iter().map(|t| centres[key(&t.k)].iter().map(|c| c + noise * normal(&mut rng)).collect()).collect::<Vec<_>>());
    let fit = IdentitySide::leave_one_out(&rows(Split::DesignSelect), &group);
    let eval = IdentitySide::leave_one_out(&rows(Split::EvalCertify), &group);
    let r = assay_identity(&fit, &eval, &[], label, &reading, PlantedTruth { weak_bits: 0.18, strong_bits: 2.79 }, 5).unwrap();
    println!("== {label}");
    for c in &r.controls {
        println!("{:36} mean {:8.4} lower {:8.4} {}", c.name, c.mean, c.lower, if c.pass { "ok" } else { "FAIL" });
    }
    println!("gain {:.4} [{:.4}, {:.4}] {:?}: {}", r.gain.mean, r.gain.lower, r.gain.upper, r.verdict, r.reason);
    let failed: Vec<&str> = r.controls.iter().filter(|c| c.expect == Expect::Zero && !c.pass).map(|c| c.name.as_str()).collect();
    assert!(failed.is_empty(), "{label}: known-zero controls failed: {failed:?}");
    assert_eq!(r.verdict, Verdict::Admitted, "{}", r.reason);
    assert_eq!(r.unconverged_fits, 0, "{label}: identity weight fits that did not converge");
    assert!(r.gain.upper <= max_bits + 0.05, "{label}: reads more than the key can carry");
}

#[test]
fn known_zero_controls_hold_for_a_continuous_reading_of_one_constant() {
    run("noisy embedding of k2", 8, 0.3, |k| k[1] as usize, 3f64.log2());
}

#[test]
fn known_zero_controls_hold_for_a_continuous_reading_of_all_five_constants() {
    // 72 clusters in 24 dimensions: the shape of the residual head that failed
    // its copy control on the rehearsal cohort.
    run("noisy embedding of the whole tuple", 24, 0.3, |k| (k[0] + 2 * (k[1] + 3 * (k[2] + 2 * (k[3] + 3 * k[4])))) as usize, 72f64.log2());
}
