//! Pairwise redundancy between two instruments (contract condition D1).
//!
//! Two statistics, each reported with its summary, bins and sample size, as
//! bits paper §10 requires:
//!
//! * absolute Spearman correlation of pair-similarity readings on a fixed
//!   seeded set of row pairs (§10.4); for two scalar readings the correlation
//!   of the readings themselves, which is 1 for monotone twins;
//! * partitioned-histogram NMI of scalar centroid readings (Eq. 18, Eq. 22),
//!   bins = clamp(round(sqrt(n)), 4, 32).
//!
//! Both statistics come from Calyx. The interval on the correlation is the
//! Fisher-z approximation with standard error 1.03 / sqrt(n - 3); it is an
//! approximation and is labelled as one.

use autosense::contract::RHO_MAX;
use autosense_assay::mat::Mat;
use calyx_assay::{partitioned_histogram_nmi, spearman_rho};
use rand::Rng;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

pub const PAIRS: usize = 2000;
pub const NMI_ROWS: usize = 2000;
/// Normal quantile for a one-sided level of 0.001.
const Z_ALPHA: f64 = 3.090_232_306_167_813;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Redundancy {
    pub against: String,
    pub statistic: String,
    pub spearman_abs: Option<f64>,
    pub spearman_lower: Option<f64>,
    pub spearman_upper: Option<f64>,
    pub spearman_n: usize,
    pub centroid_nmi: Option<f64>,
    pub nmi_bins: usize,
    pub nmi_n: usize,
    pub monotone_twin: bool,
    /// `REDUNDANT`, `DISTINCT` or `UNRESOLVED` under rho_max.
    pub verdict: String,
    pub rho_max: f64,
}

fn unit(m: &Mat, i: usize) -> Vec<f64> {
    let r = m.row(i);
    let n = r.iter().map(|v| v * v).sum::<f64>().sqrt();
    r.iter().map(|v| if n > 0.0 { v / n } else { 0.0 }).collect()
}

fn centroid_reading(m: &Mat, rows: &[usize]) -> Vec<f32> {
    let mut c = vec![0.0; m.cols];
    let units: Vec<Vec<f64>> = rows.iter().map(|i| unit(m, *i)).collect();
    units.iter().for_each(|u| c.iter_mut().zip(u).for_each(|(a, b)| *a += b));
    let n = c.iter().map(|v| v * v).sum::<f64>().sqrt();
    c.iter_mut().for_each(|v| *v = if n > 0.0 { *v / n } else { 0.0 });
    units.iter().map(|u| u.iter().zip(&c).map(|(a, b)| a * b).sum::<f64>() as f32).collect()
}

/// Redundancy of `cand` with one seated instrument over `rows` (design rows).
pub fn redundancy(cand: &Mat, seated: &Mat, against: &str, rows: &[usize], seed: u64) -> Redundancy {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let scalar = cand.cols == 1 && seated.cols == 1;
    let (a, b, statistic): (Vec<f32>, Vec<f32>, &str) = if scalar {
        let pick: Vec<usize> = (0..PAIRS.min(rows.len())).map(|_| rows[rng.random_range(0..rows.len())]).collect();
        (pick.iter().map(|i| cand.row(*i)[0] as f32).collect(), pick.iter().map(|i| seated.row(*i)[0] as f32).collect(), "spearman of scalar readings")
    } else {
        let pairs: Vec<(usize, usize)> = (0..PAIRS).map(|_| (rows[rng.random_range(0..rows.len())], rows[rng.random_range(0..rows.len())])).collect();
        let sim = |m: &Mat| -> Vec<f32> {
            pairs.iter().map(|(i, j)| unit(m, *i).iter().zip(unit(m, *j)).map(|(x, y)| x * y).sum::<f64>() as f32).collect()
        };
        (sim(cand), sim(seated), "spearman of pair-similarity readings")
    };
    let rho = spearman_rho(&a, &b).ok().map(|r| f64::from(r.rho).abs());
    let n = a.len();
    let bounds = rho.map(|r| {
        let z = r.min(0.999_999).atanh();
        let se = 1.03 / ((n as f64) - 3.0).sqrt();
        ((z - Z_ALPHA * se).tanh().max(0.0), (z + Z_ALPHA * se).tanh())
    });
    let sub: Vec<usize> = if rows.len() > NMI_ROWS { (0..NMI_ROWS).map(|_| rows[rng.random_range(0..rows.len())]).collect() } else { rows.to_vec() };
    let bins = ((sub.len() as f64).sqrt().round() as usize).clamp(4, 32);
    let nmi = partitioned_histogram_nmi(&centroid_reading(cand, &sub), &centroid_reading(seated, &sub), bins).ok().map(|r| f64::from(r.nmi));
    let monotone_twin = scalar && rho.is_some_and(|r| r >= 0.999);
    let verdict = match (bounds, nmi) {
        _ if monotone_twin => "REDUNDANT",
        (Some((lo, _)), _) if lo > RHO_MAX => "REDUNDANT",
        (_, Some(v)) if v > RHO_MAX => "REDUNDANT",
        (Some((_, hi)), _) if hi > RHO_MAX => "UNRESOLVED",
        _ => "DISTINCT",
    };
    Redundancy {
        against: against.into(),
        statistic: statistic.into(),
        spearman_abs: rho,
        spearman_lower: bounds.map(|b| b.0),
        spearman_upper: bounds.map(|b| b.1),
        spearman_n: n,
        centroid_nmi: nmi,
        nmi_bins: bins,
        nmi_n: sub.len(),
        monotone_twin,
        verdict: verdict.into(),
        rho_max: RHO_MAX,
    }
}
