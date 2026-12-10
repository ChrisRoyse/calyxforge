//! The identity weight fit says whether it converged.

use autosense_assay::identity::{Identity, MAX_ITER, RIDGE, fit_weights, fit_weights_checked};
use autosense_assay::mat::Mat;
use autosense_assay::synth::normal;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

fn problem() -> Identity {
    let (items, per) = (6usize, 20usize);
    let mut rng = ChaCha8Rng::seed_from_u64(41);
    let query_item: Vec<usize> = (0..items * per).map(|i| i % items).collect();
    // Two instruments: one sharp, one weak. The best weights are far from the zero start.
    let sims: Vec<Mat> = [3.0, 0.3]
        .iter()
        .map(|d| Mat::from_rows(&query_item.iter().map(|j| (0..items).map(|k| if k == *j { *d } else { 0.0 } + normal(&mut rng)).collect()).collect::<Vec<_>>()))
        .collect();
    Identity { n_items: items, query_item: query_item.clone(), query_cluster: query_item, sims }
}

#[test]
fn a_fit_stopped_after_one_step_is_reported_as_unconverged_and_a_full_fit_as_converged() {
    let p = problem();
    let (w1, ok1) = fit_weights_checked(&p, &[0, 1], RIDGE, 1);
    assert!(!ok1, "one Newton step from zero cannot have converged; weights {w1:?}");
    let (w, ok) = fit_weights_checked(&p, &[0, 1], RIDGE, MAX_ITER);
    assert!(ok, "the full fit must converge; weights {w:?}");
    assert_eq!(w, fit_weights(&p, &[0, 1], RIDGE));
    assert!((w[0] - w1[0]).abs() > 1e-3, "the two fits should differ, or the test shows nothing");
    assert_eq!(fit_weights_checked(&p, &[], RIDGE, MAX_ITER), (vec![], true));
}
