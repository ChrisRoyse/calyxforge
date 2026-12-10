//! Cluster bootstrap of a mean of per-row values.
//!
//! The resampling unit is the cluster (lineage group), never the row: a row
//! bootstrap on clustered rows gives an interval too narrow by the square root
//! of the design effect.

use autosense::error::{Code, Refusal, Result};
use rand::Rng;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use std::collections::BTreeMap;

/// Fewest resamples allowed in the tail beyond the requested level.
pub const MIN_TAIL_DRAWS: f64 = 20.0;

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Interval {
    pub mean: f64,
    /// One-sided lower bound at level `alpha`.
    pub lower: f64,
    /// One-sided upper bound at level `alpha`.
    pub upper: f64,
    pub alpha: f64,
    pub n_boot: usize,
    pub clusters: usize,
    pub rows: usize,
}

pub fn cluster_bootstrap(values: &[f64], groups: &[usize], alpha: f64, n_boot: usize, seed: u64) -> Result<Interval> {
    if values.is_empty() || values.len() != groups.len() {
        return Err(Refusal::new(Code::ErrValidation, "bootstrap needs one group per value and at least one value", "pass matching slices"));
    }
    if !(alpha > 0.0 && alpha < 0.5) || (n_boot as f64) * alpha < MIN_TAIL_DRAWS {
        return Err(Refusal::new(
            Code::ErrValidation,
            format!("{n_boot} resamples leave fewer than {MIN_TAIL_DRAWS} draws beyond level {alpha}"),
            "raise the number of resamples",
        ));
    }
    if values.iter().any(|v| !v.is_finite()) {
        return Err(Refusal::new(Code::ErrValidation, "non-finite per-row value", "inspect the model that produced it"));
    }
    let mut by: BTreeMap<usize, (f64, f64)> = BTreeMap::new();
    for (v, g) in values.iter().zip(groups) {
        let e = by.entry(*g).or_insert((0.0, 0.0));
        e.0 += v;
        e.1 += 1.0;
    }
    let cl: Vec<(f64, f64)> = by.into_values().collect();
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut means = Vec::with_capacity(n_boot);
    for _ in 0..n_boot {
        let (mut s, mut c) = (0.0, 0.0);
        for _ in 0..cl.len() {
            let (a, b) = cl[rng.random_range(0..cl.len())];
            s += a;
            c += b;
        }
        means.push(s / c);
    }
    means.sort_by(f64::total_cmp);
    let lo = ((alpha * n_boot as f64).floor() as usize).min(n_boot - 1);
    let hi = n_boot - 1 - lo;
    Ok(Interval {
        mean: values.iter().sum::<f64>() / values.len() as f64,
        lower: means[lo],
        upper: means[hi],
        alpha,
        n_boot,
        clusters: cl.len(),
        rows: values.len(),
    })
}
