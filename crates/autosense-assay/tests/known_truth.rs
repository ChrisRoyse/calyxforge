//! The stacked conditional-gain estimator against cases whose answer is known.
//!
//! Truths come from `scripts/known_truth.py` (standard-library Python, exact
//! class posteriors by Monte Carlo), which shares no code with the estimator.

use autosense::contract::{DELTA_BITS, alpha_adj};
use autosense_assay::boot::cluster_bootstrap;
use autosense_assay::mat::Mat;
use autosense_assay::stack::{StackOpts, Task, gain_rows, stage_one};
use autosense_assay::synth::normal;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use serde_json::Value;

const CASES: &str = include_str!("../../../scripts/known_truth_cases.json");
const TRUTH: &str = include_str!("../../../scripts/known_truth.json");
const N_BOOT: usize = 20_000;

fn means(v: &Value) -> Vec<Vec<f64>> {
    v.as_array().unwrap().iter().map(|r| r.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect()).collect()
}

fn draw(rng: &mut ChaCha8Rng, m: &[Vec<f64>], y: &[usize]) -> Mat {
    Mat::from_rows(&y.iter().map(|c| m.iter().map(|row| row[*c] + normal(rng)).collect()).collect::<Vec<_>>())
}

struct Outcome {
    mean: f64,
    lower: f64,
    upper: f64,
    unconverged: usize,
}

fn run(case: &Value, n_train: usize, n_eval: usize, seed: u64) -> Outcome {
    let classes = 6;
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let y_train: Vec<usize> = (0..n_train).map(|i| i % classes).collect();
    let y_eval: Vec<usize> = (0..n_eval).map(|i| i % classes).collect();
    let g_train: Vec<usize> = (0..n_train).collect();
    let g_eval: Vec<usize> = (0..n_eval).collect();
    let task = Task { classes, y_train: &y_train, g_train: &g_train, y_eval: &y_eval };
    let opts = StackOpts::default();
    let pm = means(&case["panel"]);
    let panel = (!pm.is_empty()).then(|| (draw(&mut rng, &pm, &y_train), draw(&mut rng, &pm, &y_eval)));
    let cand = match &case["candidate"] {
        Value::String(_) => panel.clone().expect("a copy needs a panel"),
        v => {
            let cm = means(v);
            (draw(&mut rng, &cm, &y_train), draw(&mut rng, &cm, &y_eval))
        }
    };
    let panel_r = panel.as_ref().map(|(tr, ev)| stage_one(tr, ev, &task, &opts));
    let cand_r = stage_one(&cand.0, &cand.1, &task, &opts);
    let base: Vec<&[_]> = panel_r.iter().map(|r| r.as_slice()).collect();
    let mut joint = base.clone();
    joint.push(&cand_r);
    let g = gain_rows(&task, &base, &joint, &opts);
    let iv = cluster_bootstrap(&g.gains, &g_eval, alpha_adj(), N_BOOT, 99).unwrap();
    Outcome { mean: iv.mean, lower: iv.lower, upper: iv.upper, unconverged: g.unconverged }
}

#[test]
fn stacked_gain_against_known_truth() {
    let cases: Value = serde_json::from_str(CASES).unwrap();
    let truth: Value = serde_json::from_str(TRUTH).unwrap();
    let mut failures = Vec::new();
    println!("case | n_train/n_eval | truth | estimate | lower(a=0.001) | upper | unconverged");
    for case in cases["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let t = truth[name]["true_gain_bits"].as_f64().unwrap();
        for (n_train, n_eval, seed) in [(2000, 1000, 5u64), (2000, 1000, 6), (600, 300, 7), (600, 300, 8)] {
            let o = run(case, n_train, n_eval, seed);
            println!("{name} | {n_train}/{n_eval} | {t:.4} | {:.4} | {:.4} | {:.4} | {}", o.mean, o.lower, o.upper, o.unconverged);
            if o.unconverged > 0 {
                failures.push(format!("{name} {n_train}: {} unconverged fits", o.unconverged));
            }
            if t == 0.0 && o.lower >= DELTA_BITS {
                failures.push(format!("{name} {n_train}: known zero read lower bound {:.4}", o.lower));
            }
            if t > 0.0 && o.lower > t {
                failures.push(format!("{name} {n_train}: lower bound {:.4} above truth {t:.4}", o.lower));
            }
            if t > 0.0 && n_train == 2000 && o.mean < 0.5 * t {
                failures.push(format!("{name} {n_train}: recovered {:.4} of {t:.4}", o.mean));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
