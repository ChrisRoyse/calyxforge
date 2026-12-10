//! Calyx's Ross estimator against experiment E1 of *Bits of Grounded
//! Information* (section 13, table 4): three classes, one informative
//! coordinate plus `d - 1` noise coordinates, n = 192, 12 draws.
//!
//! The paper reports means of 0.655, 0.601, 0.455 and 0.151 bits at
//! d = 1, 8, 24, 240 against a truth of 0.645. The paper does not state the
//! generating distribution. Three unit-variance Gaussians spaced 1.5 apart
//! have exactly that truth (`scripts/gaussian_mixture_truth.py 3 1.5` gives
//! 0.645117), so that is the population used here. The comparison is
//! therefore indicative, not a replication.

use autosense_assay::ksg_mi_continuous_discrete;
use autosense_assay::synth::gaussian_classes;

const TRUTH: f64 = 0.645117;
const PAPER: [(usize, f64); 4] = [(1, 0.655), (8, 0.601), (24, 0.455), (240, 0.151)];

#[test]
fn ross_estimator_tracks_e1() {
    let mut means = Vec::new();
    for (dim, paper) in PAPER {
        let mut vals = Vec::new();
        let mut covered = 0;
        for draw in 0..12u64 {
            let (x, y) = gaussian_classes(1000 + draw, 192, 3, 1.5, dim);
            let est = ksg_mi_continuous_discrete(&x, &y, 3).expect("estimate");
            if (est.ci_low as f64) <= TRUTH && TRUTH <= (est.ci_high as f64) {
                covered += 1;
            }
            vals.push(est.bits as f64);
        }
        let mean = vals.iter().sum::<f64>() / vals.len() as f64;
        let sd = (vals.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (vals.len() - 1) as f64).sqrt();
        println!("E1 d={dim:>3}  mean={mean:.3}  sd={sd:.3}  paper={paper:.3}  truth={TRUTH:.3}  ci_covers_truth={covered}/12");
        means.push(mean);
    }
    assert!((means[0] - TRUTH).abs() < 0.06, "d=1 mean {} far from truth", means[0]);
    assert!(means[0] > means[1] && means[1] > means[2] && means[2] > means[3], "bias must grow with nuisance dimension: {means:?}");
    assert!(means[3] < 0.30, "d=240 should read far below truth, got {}", means[3]);
}
