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
//! Both statistics come from Calyx. The interval on the correlation is a
//! cluster bootstrap over lineage groups (`BOOT` resamples, one-sided level
//! 0.001 at each end): rows of one group are not independent, so a row-level
//! interval would be too narrow. Each draw gives every group a multiplicity;
//! a row counts with its group's multiplicity, a pair with the product of its
//! two groups' multiplicities, and the draw's correlation is the weighted
//! Pearson correlation of the full-sample ranks (Spearman's rho with ranks
//! held fixed, a standard approximation; recorded in `interval`).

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
pub const BOOT: usize = 20_000;
const ALPHA: f64 = 0.001;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Redundancy {
    pub against: String,
    pub statistic: String,
    pub spearman_abs: Option<f64>,
    pub spearman_lower: Option<f64>,
    pub spearman_upper: Option<f64>,
    pub spearman_n: usize,
    /// How the interval on the correlation was made, and over how many groups.
    pub interval: String,
    pub groups: usize,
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
pub fn redundancy(cand: &Mat, seated: &Mat, against: &str, rows: &[usize], group: &[usize], seed: u64) -> Redundancy {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let scalar = cand.cols == 1 && seated.cols == 1;
    // Each entry is a row (scalar case) or a pair of rows, with the groups it belongs to.
    let (a, b, members, statistic): (Vec<f32>, Vec<f32>, Vec<(usize, Option<usize>)>, &str) = if scalar {
        let pick: Vec<usize> = (0..PAIRS.min(rows.len())).map(|_| rows[rng.random_range(0..rows.len())]).collect();
        (
            pick.iter().map(|i| cand.row(*i)[0] as f32).collect(),
            pick.iter().map(|i| seated.row(*i)[0] as f32).collect(),
            pick.iter().map(|i| (group[*i], None)).collect(),
            "spearman of scalar readings",
        )
    } else {
        let pairs: Vec<(usize, usize)> = (0..PAIRS).map(|_| (rows[rng.random_range(0..rows.len())], rows[rng.random_range(0..rows.len())])).collect();
        let sim = |m: &Mat| -> Vec<f32> {
            pairs.iter().map(|(i, j)| unit(m, *i).iter().zip(unit(m, *j)).map(|(x, y)| x * y).sum::<f64>() as f32).collect()
        };
        (sim(cand), sim(seated), pairs.iter().map(|(i, j)| (group[*i], Some(group[*j]))).collect(), "spearman of pair-similarity readings")
    };
    let rho = spearman_rho(&a, &b).ok().map(|r| f64::from(r.rho).abs());
    let n = a.len();
    let (bounds, n_groups) = match rho {
        Some(_) => {
            let (lo, hi, g) = cluster_interval(&a, &b, &members, seed ^ 0xC1D5);
            (Some((lo, hi)), g)
        }
        None => (None, 0),
    };
    let sub: Vec<usize> = if rows.len() > NMI_ROWS { (0..NMI_ROWS).map(|_| rows[rng.random_range(0..rows.len())]).collect() } else { rows.to_vec() };
    let bins = ((sub.len() as f64).sqrt().round() as usize).clamp(4, 32);
    let nmi = partitioned_histogram_nmi(&centroid_reading(cand, &sub), &centroid_reading(seated, &sub), bins).ok().map(|r| f64::from(r.nmi));
    let monotone_twin = scalar && rho.is_some_and(|r| r >= 0.999);
    let verdict = match (bounds, nmi) {
        _ if monotone_twin => "REDUNDANT",
        (Some((lo, _)), _) if lo > RHO_MAX => "REDUNDANT",
        (_, Some(v)) if v > RHO_MAX => "REDUNDANT",
        // A statistic that could not be computed cannot clear the pair.
        (None, _) | (_, None) => "UNRESOLVED",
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
        interval: format!("cluster bootstrap over {n_groups} lineage groups, {BOOT} resamples, weighted Pearson of fixed ranks, one-sided {ALPHA} each end"),
        groups: n_groups,
        centroid_nmi: nmi,
        nmi_bins: bins,
        nmi_n: sub.len(),
        monotone_twin,
        verdict: verdict.into(),
        rho_max: RHO_MAX,
    }
}

fn ranks(v: &[f32]) -> Vec<f64> {
    let mut idx: Vec<usize> = (0..v.len()).collect();
    idx.sort_by(|i, j| v[*i].total_cmp(&v[*j]));
    let mut r = vec![0.0; v.len()];
    let mut s = 0;
    while s < idx.len() {
        let mut e = s;
        while e + 1 < idx.len() && v[idx[e + 1]] == v[idx[s]] {
            e += 1;
        }
        let mid = (s + e) as f64 / 2.0;
        idx[s..=e].iter().for_each(|i| r[*i] = mid);
        s = e + 1;
    }
    r
}

fn weighted_abs_pearson(x: &[f64], y: &[f64], w: &[f64]) -> Option<f64> {
    let sw: f64 = w.iter().sum();
    if sw <= 0.0 {
        return None;
    }
    let mx = x.iter().zip(w).map(|(a, b)| a * b).sum::<f64>() / sw;
    let my = y.iter().zip(w).map(|(a, b)| a * b).sum::<f64>() / sw;
    let (mut sxy, mut sxx, mut syy) = (0.0, 0.0, 0.0);
    for ((a, b), c) in x.iter().zip(y).zip(w) {
        sxy += c * (a - mx) * (b - my);
        sxx += c * (a - mx) * (a - mx);
        syy += c * (b - my) * (b - my);
    }
    (sxx > 0.0 && syy > 0.0).then(|| (sxy / (sxx * syy).sqrt()).abs())
}

/// Lower and upper one-sided `ALPHA` quantiles of |rho| under a cluster
/// bootstrap over the groups the entries belong to, and the number of groups.
/// A draw in which either reading is constant is counted as rho = 1 at the
/// upper end and 0 at the lower end, so it can only widen the interval.
pub fn cluster_interval(a: &[f32], b: &[f32], members: &[(usize, Option<usize>)], seed: u64) -> (f64, f64, usize) {
    let (ra, rb) = (ranks(a), ranks(b));
    let mut ids: Vec<usize> = members.iter().flat_map(|(g, h)| std::iter::once(*g).chain(*h)).collect();
    ids.sort_unstable();
    ids.dedup();
    let pos = |g: usize| ids.binary_search(&g).expect("group of an entry");
    let m: Vec<(usize, Option<usize>)> = members.iter().map(|(g, h)| (pos(*g), h.map(pos))).collect();
    let k = ids.len();
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let (mut lows, mut highs) = (Vec::with_capacity(BOOT), Vec::with_capacity(BOOT));
    let mut mult = vec![0.0f64; k];
    let mut w = vec![0.0f64; m.len()];
    for _ in 0..BOOT {
        mult.iter_mut().for_each(|v| *v = 0.0);
        (0..k).for_each(|_| mult[rng.random_range(0..k)] += 1.0);
        m.iter().zip(w.iter_mut()).for_each(|((g, h), wi)| *wi = mult[*g] * h.map_or(1.0, |h| mult[h]));
        match weighted_abs_pearson(&ra, &rb, &w) {
            Some(r) => {
                lows.push(r);
                highs.push(r);
            }
            None => {
                lows.push(0.0);
                highs.push(1.0);
            }
        }
    }
    lows.sort_by(f64::total_cmp);
    highs.sort_by(f64::total_cmp);
    let q = ((ALPHA * BOOT as f64).floor() as usize).min(BOOT - 1);
    (lows[q], highs[BOOT - 1 - q], k)
}
