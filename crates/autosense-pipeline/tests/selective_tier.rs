//! D22 on planted worlds with known answers. A reading that decides Y_bin on
//! some functions and is noise on the rest must be certified on roughly the
//! decided share, and the served risk must hold on fresh rows; with labels
//! that carry nothing, nothing may be certified.

use autosense::selective::{MIN_COVERAGE, SERVED_RISK, calibration_alpha};
use autosense::split::{Split, assign};
use autosense_assay::mat::Mat;
use autosense_pipeline::candidates::Source;
use autosense_pipeline::cohort::{Atom, Cohort};
use autosense_pipeline::selective_tier::{Draw, calibrate, design_grid, evaluate};
use autosense_pipeline::sleep::Cand;
use rand::Rng;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

/// `functions` functions of 6 rows. On a "clear" function (share `clear`) the reading shows the label
/// with strength 4; elsewhere it is noise. `labels_informative = false` draws labels independent of everything.
fn world(seed: u64, functions: usize, clear: f64, labels_informative: bool) -> (Cohort, Vec<Cand>) {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let (mut y, mut group, mut split, mut rows, mut atoms) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for g in 0..functions {
        let name = format!("w{seed}-f{g}");
        let s = assign(&format!("planted-{seed}"), &name);
        let is_clear = rng.random::<f64>() < clear;
        for r in 0..6 {
            let label = usize::from(rng.random::<f64>() < 0.5);
            let x = if is_clear && labels_informative { if label == 1 { 4.0 } else { -4.0 } } else { 0.0 };
            let noise: f64 = rng.random::<f64>() - 0.5;
            y.push(if labels_informative { label } else { usize::from(rng.random::<f64>() < 0.5) });
            group.push(g);
            split.push(s);
            rows.push(vec![x + noise, f64::from(u8::from(is_clear)) + 0.1 * noise]);
            atoms.push(Atom { id: format!("{name}-{r}"), table: [0.0; 8], text: String::new(), graph: [0; 4] });
        }
    }
    let n = y.len();
    let c = Cohort { atoms, y, group: group.clone(), group_name: (0..functions).map(|g| format!("f{g}")).collect(), item: group, split };
    let src = Source::Embedding { name: "planted".into(), track: "test".into(), signal_kind: "planted".into(), file: "planted.f32".into(), ids_file: "ids.txt".into(), cols: 2,
        sha256: "0".into(), model_sha256: "0".into(), determinism: ["0".into(), "0".into()], ids_sha256: None };
    let _ = n;
    (c, vec![Cand { source: src, reading: Mat::from_rows(&rows) }])
}

/// The draw as the sealed calibration makes it: Eval-Certify functions out of Eval-Certify + Sealed-Final.
fn draw(c: &Cohort, order_seed: u64) -> Draw {
    let unseen: std::collections::BTreeSet<usize> = c.rows(Split::EvalCertify).into_iter().chain(c.rows(Split::SealedFinal)).map(|i| c.group[i]).collect();
    Draw { population: Some(unseen.len()), order_seed, serve: autosense::selective::ServeRule::Loosest }
}

fn train(c: &Cohort) -> Vec<usize> {
    [Split::DesignTrain, Split::DesignSelect].iter().flat_map(|s| c.rows(*s)).collect()
}

#[test]
fn a_reading_decisive_on_most_functions_is_certified_there_and_holds_on_fresh_rows() {
    let (c, k) = world(5, 2600, 0.6, true);
    let grid = design_grid(&c, &k).unwrap();
    let (report, cert) = calibrate(&c, &k, &grid, train(&c), c.rows(Split::EvalCertify), calibration_alpha(), draw(&c, 0x5EA1)).unwrap();
    let cert = cert.unwrap_or_else(|| panic!("nothing certified: {report}"));
    assert!(cert.coverage >= MIN_COVERAGE && cert.coverage <= 0.75, "{cert:?}");
    let (v, answers) = evaluate(&c, &k, &cert, train(&c), c.rows(Split::SealedFinal), draw(&c, 0x5EA1)).unwrap();
    assert!(v["finite_sample_check"]["p_value"].as_f64().is_some(), "{v}");
    // The certificate's claim, on rows it never saw: risk among served at most SERVED_RISK.
    assert!(v["risk_served"]["mean"].as_f64().unwrap() <= SERVED_RISK, "{v}");
    // "verified" is the stricter sealed confirmation (upper bound at alpha 0.001), and says exactly that.
    let upper = v["risk_served"]["upper"].as_f64().unwrap();
    let finite = v["finite_sample_check"]["rejects"].as_bool().unwrap();
    assert_eq!(v["verified"], serde_json::json!(upper <= SERVED_RISK && v["coverage"].as_f64().unwrap() >= MIN_COVERAGE && finite), "{v}");
    assert_eq!(answers.iter().filter(|a| a.is_some()).count() as u64, v["served"].as_u64().unwrap());
}

#[test]
fn labels_that_carry_nothing_certify_nothing() {
    let (c, k) = world(6, 2600, 0.6, false);
    let grid = design_grid(&c, &k).unwrap();
    let (report, cert) = calibrate(&c, &k, &grid, train(&c), c.rows(Split::EvalCertify), calibration_alpha(), draw(&c, 0x5EA2)).unwrap();
    assert!(cert.is_none(), "{report}");
}

#[test]
fn the_sealed_confirmation_reads_the_upper_bound_not_the_mean() {
    use autosense_assay::boot::Interval;
    use autosense_pipeline::selective_tier::sealed_verified;
    let iv = |mean: f64, upper: f64| Interval { mean, lower: 0.0, upper, alpha: 0.001, n_boot: 20000, clusters: 400, rows: 2000 };
    assert!(sealed_verified(0.5, &iv(0.02, 0.04), true));
    assert!(!sealed_verified(0.5, &iv(0.03, 0.06), true), "a mean under the ceiling with an upper bound over it is not confirmed");
    assert!(!sealed_verified(0.39, &iv(0.01, 0.02), true), "too little served");
    assert!(!sealed_verified(0.5, &iv(0.01, 0.02), false), "the finite-sample test must also reject");
}
