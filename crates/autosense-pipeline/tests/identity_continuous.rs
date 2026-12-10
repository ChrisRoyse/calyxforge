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

#[test]
fn known_zero_controls_hold_for_a_continuous_reading() {
    let (_, truths) = generate(106, "ic", 1200);
    let mut gid: BTreeMap<&str, usize> = BTreeMap::new();
    let group: Vec<usize> = truths.iter().map(|t| { let n = gid.len(); *gid.entry(t.group.as_str()).or_insert(n) }).collect();
    let rows = |s: Split| (0..truths.len()).filter(|i| assign("ic-106", &truths[*i].group) == s).collect::<Vec<_>>();
    let mut rng = ChaCha8Rng::seed_from_u64(9);
    // Three cluster centres in R^8 for k2 in Z_3, plus per-atom noise.
    let centres: Vec<Vec<f64>> = (0..3).map(|_| (0..8).map(|_| normal(&mut rng)).collect()).collect();
    let reading = Mat::from_rows(&truths.iter().map(|t| centres[t.k[1] as usize].iter().map(|c| c + 0.3 * normal(&mut rng)).collect()).collect::<Vec<_>>());
    let fit = IdentitySide::leave_one_out(&rows(Split::DesignSelect), &group);
    let eval = IdentitySide::leave_one_out(&rows(Split::EvalCertify), &group);
    let r = assay_identity(&fit, &eval, &[], "noisy embedding of k2", &reading, PlantedTruth { weak_bits: 0.18, strong_bits: 2.79 }, 5).unwrap();
    for c in &r.controls {
        println!("{:36} mean {:8.4} lower {:8.4} {}", c.name, c.mean, c.lower, if c.pass { "ok" } else { "FAIL" });
    }
    println!("gain {:.4} [{:.4}, {:.4}] {:?}: {}", r.gain.mean, r.gain.lower, r.gain.upper, r.verdict, r.reason);
    let failed: Vec<&str> = r.controls.iter().filter(|c| c.expect == Expect::Zero && !c.pass).map(|c| c.name.as_str()).collect();
    assert!(failed.is_empty(), "known-zero controls failed: {failed:?}");
    assert_eq!(r.verdict, Verdict::Admitted, "{}", r.reason);
    assert!(r.gain.upper <= 3f64.log2() + 0.05, "a reading of k2 cannot carry more than log2 3 bits");
}
