//! Timing of one certification shot at v4's shapes, on synthetic data (no cohort, no ledger).
//! Prints the time of each part and a SHA-256 of every result, so a speed-up can be shown to
//! change no number:  cargo test --release -p autosense-pipeline --test bench_shot -- --ignored --nocapture
use autosense_assay::mat::Mat;
use autosense_assay::stack::StackOpts;
use autosense_pipeline::anchors::{IdentitySide, Outcome};
use autosense_pipeline::gate::{PlantedTruth, Seated, assay_identity, assay_outcome};
use autosense_pipeline::redundancy::redundancy;
use rand::Rng;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use sha2::{Digest, Sha256};
use std::time::Instant;

const T: PlantedTruth = PlantedTruth { weak_bits: 0.15, strong_bits: 1.6 };

#[test]
#[ignore]
fn one_shot_at_v4_shapes() {
    let mut rng = ChaCha8Rng::seed_from_u64(20261213);
    let (classes, functions, seated_n) = (14usize, 1700usize, 12usize);
    // Functions with 1..=8 rows; a function's split by hash, roughly 40/20/20/20.
    let (mut group, mut split) = (Vec::new(), Vec::new());
    for g in 0..functions {
        let n = rng.random_range(1..=8);
        let s = match rng.random_range(0..10) { 0..=3 => 0, 4..=5 => 1, 6..=7 => 2, _ => 3 };
        for _ in 0..n {
            group.push(g);
            split.push(s);
        }
    }
    let rows = group.len();
    let latent: Vec<f64> = (0..functions).map(|_| rng.random::<f64>()).collect();
    let y: Vec<usize> = (0..rows).map(|i| ((latent[group[i]] * classes as f64) as usize + usize::from(rng.random::<f64>() < 0.3)) % classes).collect();
    let inst = |rng: &mut ChaCha8Rng, w: f64| Mat { rows, cols: 8, data: (0..rows * 8).map(|k| w * latent[group[k / 8]] * ((k % 8) as f64 + 1.0) + rng.random::<f64>()).collect() };
    let seated: Vec<Mat> = (0..seated_n).map(|j| inst(&mut rng, 0.2 + 0.1 * j as f64)).collect();
    let cand = inst(&mut rng, 1.0);
    let of = |s: usize| (0..rows).filter(|i| split[*i] == s).collect::<Vec<_>>();
    let (dt, ds, ec) = (of(0), of(1), of(2));
    println!("rows {rows}: design-train {}, design-select {}, eval-certify {}", dt.len(), ds.len(), ec.len());

    let t0 = Instant::now();
    let train: Vec<usize> = dt.iter().chain(&ds).copied().collect();
    let prob = Outcome::new(classes, &y, &group, train, ec.clone(), StackOpts::default());
    let (fit, eval) = (IdentitySide::leave_one_out(&ds, &group).clustered(&group), IdentitySide::leave_one_out(&ec, &group).clustered(&group));
    let readings: Vec<_> = seated.iter().map(|m| prob.read(m)).collect();
    let t_setup = t0.elapsed();

    let t1 = Instant::now();
    let reds: Vec<_> = seated.iter().enumerate().map(|(j, m)| redundancy(&cand, m, &format!("s{j}"), &ds, &group, 17)).collect();
    let t_red = t1.elapsed();

    let t2 = Instant::now();
    let names: Vec<String> = (0..seated_n).map(|j| format!("s{j}")).collect();
    let so: Vec<Seated> = seated.iter().zip(&readings).zip(&names).map(|((m, r), n)| Seated { name: n, raw: m, readings: r }).collect();
    let out = assay_outcome(&prob, &y, &group, &so, "cand", &cand, T, 1015).unwrap();
    let t_out = t2.elapsed();

    let t3 = Instant::now();
    let si: Vec<(&str, &Mat)> = names.iter().map(String::as_str).zip(seated.iter()).collect();
    let id = assay_identity(&fit, &eval, &si, "cand", &cand, T, 2015).unwrap();
    let t_id = t3.elapsed();

    let h = |v: &serde_json::Value| hex::encode(Sha256::digest(serde_json::to_vec(v).unwrap()));
    println!("setup (stage-one readings of {seated_n} seated) {:.1}s", t_setup.as_secs_f64());
    println!("redundancy x{seated_n}  {:.1}s  sha {}", t_red.as_secs_f64(), h(&serde_json::to_value(&reds).unwrap()));
    println!("outcome anchor   {:.1}s  sha {}", t_out.as_secs_f64(), h(&serde_json::to_value(&out).unwrap()));
    println!("identity anchor  {:.1}s  sha {}", t_id.as_secs_f64(), h(&serde_json::to_value(&id).unwrap()));
}
