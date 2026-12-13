//! The partial-sufficiency tier (ruling D22): serve where certified, refuse elsewhere.
//!
//! A serve/refuse rule "answer when confidence >= lambda" is certified by
//! Learn-then-Test (Angelopoulos et al. 2021): each candidate threshold is a
//! null hypothesis "risk among served queries >= r", tested in a fixed
//! sequence chosen before the calibration labels are read; the certified
//! threshold is the last one rejected before the first failure. The p-value is
//! the Waudby-Smith & Ramdas betting test on one bounded value per function,
//! so rows of the same function are never treated as independent.
//!
//! Everything here is arithmetic on numbers the caller supplies; nothing reads
//! a split.

use crate::contract::{FAMILY_ALPHA, M_MAX};
use crate::error::{Code, Refusal, Result};

/// Risk ceiling among served queries (D22).
pub const SERVED_RISK: f64 = 0.05;
/// Eval-Certify shots the calibration spends: its level is this many shots' share of the family budget.
pub const CALIBRATION_SHOTS: u64 = 10;
/// Smallest served share, on Eval-Certify and on Sealed-Final, for the tier to count as unlocked.
pub const MIN_COVERAGE: f64 = 0.40;
/// Candidate coverages on design data, strictest first.
pub const COVERAGE_GRID: [f64; 16] = [0.20, 0.25, 0.30, 0.35, 0.40, 0.45, 0.50, 0.55, 0.60, 0.65, 0.70, 0.75, 0.80, 0.85, 0.90, 0.95];

/// Level of the calibration test: `CALIBRATION_SHOTS` Bonferroni shares of the family budget.
pub fn calibration_alpha() -> f64 {
    FAMILY_ALPHA * CALIBRATION_SHOTS as f64 / M_MAX as f64
}

/// Deterministic permutation (SplitMix64-driven Fisher-Yates); the order the betting test reads groups in.
pub fn permutation(n: usize, seed: u64) -> Vec<usize> {
    let mut s = seed;
    let mut next = move || {
        s = s.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = s;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    };
    let mut p: Vec<usize> = (0..n).collect();
    for i in (1..n).rev() {
        let j = (next() % (i as u64 + 1)) as usize;
        p.swap(i, j);
    }
    p
}

/// p-value for H0: mean(u) >= mu0, every u in [0, 1].
///
/// `population = None`: the u are independent draws (a superpopulation null).
/// `population = Some(N)`: the u are a sequential draw WITHOUT replacement from a finite population of N
/// values, and H0 is about that population's mean (Waudby-Smith & Ramdas 2020, "Confidence sequences for
/// sampling without replacement"). Before the t-th value, the null mean of what remains is
/// mu_t = (N mu0 - S_{t-1}) / (N - t + 1); a bet lambda_t >= 0 on "below mu_t" gives the factor
/// 1 + lambda_t (mu_t - u_t), whose conditional expectation is <= 1 under H0. Here dependence between
/// population members is irrelevant: the only randomness used is which members are drawn and in what order.
/// Either way the capital is a nonnegative supermartingale under H0 and, by Ville's inequality,
/// `1 / max capital` is a valid p-value. The order is `permutation(n, seed)`; for the finite-population
/// reading it must be a uniformly random order, so `seed` must not be fixed in advance of the draw
/// (the pipeline derives it from the drand seal seed).
pub fn betting_pvalue(u: &[f64], mu0: f64, population: Option<usize>, seed: u64) -> Result<f64> {
    if !(mu0 > 0.0 && mu0 < 1.0) {
        return Err(Refusal::new(Code::ErrValidation, "mu0 must lie in (0, 1)", "pass a null mean inside (0, 1)"));
    }
    if u.iter().any(|x| !x.is_finite() || *x < 0.0 || *x > 1.0) {
        return Err(Refusal::new(Code::ErrValidation, "every value must lie in [0, 1]", "rescale the statistic before testing"));
    }
    if let Some(n) = population {
        if n < u.len() {
            return Err(Refusal::new(Code::ErrValidation, format!("population of {n} is smaller than the {} values drawn from it", u.len()), "count the population the sample was drawn from"));
        }
    }
    // aGRAPA (Waudby-Smith & Ramdas 2023, sec. B.3): the growth-rate-adaptive bet
    // (mu_t - m) / (s2 + (mu_t - m)^2) from the values already seen, clipped to [0, 0.9 / (1 - mu_t)]
    // so the capital stays positive whatever the next value is.
    let (mut cap, mut best, mut m, mut s2, mut sum) = (1.0f64, 1.0f64, mu0, 0.01f64, 0.0f64);
    for (i, k) in permutation(u.len(), seed).into_iter().enumerate() {
        let x = u[k];
        let mu_t = match population {
            None => mu0,
            Some(n) => (n as f64 * mu0 - sum) / (n - i) as f64,
        };
        if mu_t > 1.0 {
            // What remains would have to average above the largest possible value: H0 is false.
            return Ok(0.0);
        }
        // The bet uses only values already seen (m and s2 before this one).
        let lam = if mu_t <= 0.0 {
            0.0
        } else {
            let d = mu_t - m;
            (d / (s2 + d * d)).clamp(0.0, 0.9 / (1.0 - mu_t).max(1e-9))
        };
        cap *= 1.0 + lam * (mu_t - x);
        best = best.max(cap);
        sum += x;
        let t = (i + 2) as f64;
        m += (x - m) / t;
        s2 = (s2 + ((x - m) * (x - m) - s2) / t).max(1e-6);
    }
    Ok((1.0 / best).min(1.0))
}

/// A function has at most this many rows: the v4 cohort builder keeps at most 8 per function
/// (`build_cohort.py --max-per-function 8`); the test refuses a function with more.
pub const MAX_ROWS_PER_FUNCTION: f64 = 8.0;

/// Per function: how many of its rows were served and wrong, how many served.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GroupShare {
    pub wrong_served: f64,
    pub served: f64,
}

/// p-value for "row-weighted risk among served >= r", i.e. E[wrong_served - r served] >= 0 over
/// independent functions. With M = MAX_ROWS_PER_FUNCTION, `(wrong - r served + r M) / ((1 + r) M)`
/// lies in [0, 1] and has mean at least `r / (1 + r)` under the null.
/// `population`: see `betting_pvalue` (Some(N) = the functions are a draw without replacement from N functions).
pub fn served_risk_pvalue(groups: &[GroupShare], r: f64, population: Option<usize>, seed: u64) -> Result<f64> {
    let m = MAX_ROWS_PER_FUNCTION;
    if groups.iter().any(|g| g.served > m || g.wrong_served > g.served || g.wrong_served < 0.0) {
        return Err(Refusal::new(Code::ErrValidation, format!("a function has more than {m} served rows, or more wrong than served"), "count rows per function"));
    }
    let u: Vec<f64> = groups.iter().map(|g| ((g.wrong_served - r * g.served + r * m) / ((1.0 + r) * m)).clamp(0.0, 1.0)).collect();
    betting_pvalue(&u, r / (1.0 + r), population, seed)
}

fn ln_choose(n: u64, k: u64) -> f64 {
    let lg = |x: u64| -> f64 { (1..=x).map(|v| (v as f64).ln()).sum() };
    lg(n) - lg(k) - lg(n - k)
}

/// P(X <= k) for X ~ Binomial(n, p).
pub fn binomial_cdf(k: u64, n: u64, p: f64) -> f64 {
    if k >= n {
        return 1.0;
    }
    if p <= 0.0 {
        return 1.0;
    }
    if p >= 1.0 {
        return 0.0;
    }
    (0..=k).map(|j| (ln_choose(n, j) + j as f64 * p.ln() + (n - j) as f64 * (1.0 - p).ln()).exp()).sum::<f64>().min(1.0)
}

/// One-sided Clopper-Pearson upper bound at level `alpha` for k errors in n.
pub fn clopper_pearson_upper(k: u64, n: u64, alpha: f64) -> f64 {
    if n == 0 || k >= n {
        return 1.0;
    }
    let (mut lo, mut hi) = (k as f64 / n as f64, 1.0);
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if binomial_cdf(k, n, mid) > alpha { lo = mid } else { hi = mid }
    }
    hi
}

/// Served share on Eval-Certify that the v5 serving rule asks of a certified threshold before it is preferred
/// (predeclaration v5): a margin over `MIN_COVERAGE`, so the sealed served share is unlikely to fall below it.
pub const SERVE_COVERAGE: f64 = 0.45;

/// Which certified threshold serves. Every threshold rejected before the fixed sequence's first non-rejection is
/// certified at the calibration's level (fixed-sequence FWER control), so choosing among them keeps the guarantee.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServeRule {
    /// v4: the last certified threshold (the loosest, most coverage).
    Loosest,
    /// v5: among certified thresholds with Eval-Certify coverage >= `SERVE_COVERAGE`, the one with the smallest
    /// p-value (ties: more coverage); if none reaches that coverage, the loosest, as v4.
    Margin,
}

/// The serving index under `rule`, given the sequence's p-values and Eval-Certify coverages; `None` if nothing is
/// certified.
pub fn serve_index(pvalues: &[f64], coverage: &[f64], alpha: f64, rule: ServeRule) -> Option<usize> {
    let last = fixed_sequence(pvalues, alpha)?;
    match rule {
        ServeRule::Loosest => Some(last),
        ServeRule::Margin => {
            let mut best: Option<usize> = None;
            for j in 0..=last {
                if coverage[j] < SERVE_COVERAGE {
                    continue;
                }
                best = match best {
                    Some(b) if pvalues[b] < pvalues[j] || (pvalues[b] == pvalues[j] && coverage[b] >= coverage[j]) => Some(b),
                    _ => Some(j),
                };
            }
            Some(best.unwrap_or(last))
        }
    }
}

/// Index of the last hypothesis rejected before the first that is not; `None` if the first fails.
pub fn fixed_sequence(pvalues: &[f64], alpha: f64) -> Option<usize> {
    let mut last = None;
    for (j, p) in pvalues.iter().enumerate() {
        if *p > alpha {
            break;
        }
        last = Some(j);
    }
    last
}

/// The design-chosen start of the sequence: the coverage with the most
/// expected evidence against the null, `coverage * (r - design risk)`.
pub fn start_index(design_coverage: &[f64], design_risk: &[f64], r: f64) -> usize {
    let mut best = (0, f64::NEG_INFINITY);
    for (j, (c, k)) in design_coverage.iter().zip(design_risk).enumerate() {
        let e = c * (r - k);
        if e > best.1 {
            best = (j, e);
        }
    }
    best.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binomial_matches_closed_forms() {
        assert!((binomial_cdf(0, 10, 0.1) - 0.9f64.powi(10)).abs() < 1e-12);
        assert!((binomial_cdf(1, 2, 0.5) - 0.75).abs() < 1e-12);
        // Clopper-Pearson with k = 0: 1 - alpha^(1/n).
        assert!((clopper_pearson_upper(0, 100, 0.01) - (1.0 - 0.01f64.powf(0.01))).abs() < 1e-9);
    }

    #[test]
    fn margin_rule_takes_the_strongest_certified_threshold_with_enough_coverage() {
        // v4's own sequence (calibration p-values and Eval-Certify coverages of arm3c, report_v4 section 1).
        let p = [0.000222, 0.000165, 0.000261, 0.001298, 0.005397, 0.106, 0.805];
        let c = [0.380, 0.433, 0.484, 0.527, 0.561, 0.608, 0.668];
        assert_eq!(serve_index(&p, &c, 0.01, ServeRule::Loosest), Some(4));
        assert_eq!(serve_index(&p, &c, 0.01, ServeRule::Margin), Some(2));
        // Nothing reaches SERVE_COVERAGE: the loosest certified, as v4.
        assert_eq!(serve_index(&[0.001, 0.002, 0.5], &[0.30, 0.42, 0.5], 0.01, ServeRule::Margin), Some(1));
        // Nothing certified.
        assert_eq!(serve_index(&[0.5, 0.001], &[0.5, 0.6], 0.01, ServeRule::Margin), None);
        // Ties on p: the one with more coverage.
        assert_eq!(serve_index(&[0.001, 0.001, 0.002], &[0.46, 0.50, 0.55], 0.01, ServeRule::Margin), Some(1));
    }

    #[test]
    fn fixed_sequence_stops_at_the_first_failure() {
        assert_eq!(fixed_sequence(&[0.001, 0.002, 0.5, 0.001], 0.01), Some(1));
        assert_eq!(fixed_sequence(&[0.5, 0.001], 0.01), None);
    }

    fn rng(seed: u64) -> impl FnMut() -> f64 {
        let mut s = seed;
        move || {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((s >> 11) as f64) / ((1u64 << 53) as f64)
        }
    }

    /// Under the null (risk among served exactly r, errors clustered within
    /// functions), the test rejects at most alpha of the time.
    #[test]
    fn betting_test_holds_its_level_under_clustered_nulls() {
        let (r, alpha, trials) = (0.05, 0.05, 400);
        let mut rejected = 0;
        let mut draw = rng(11);
        for t in 0..trials {
            // Each function: 6 rows, served with prob 0.6; a function is "bad" with prob 0.05 and then every served row is wrong.
            let groups: Vec<GroupShare> = (0..500)
                .map(|_| {
                    let bad = draw() < r;
                    let served = (0..6).filter(|_| draw() < 0.6).count() as f64;
                    GroupShare { wrong_served: if bad { served } else { 0.0 }, served }
                })
                .collect();
            if served_risk_pvalue(&groups, r, None, t).unwrap() <= alpha {
                rejected += 1;
            }
        }
        assert!((rejected as f64) <= alpha * trials as f64 + 3.0 * (alpha * trials as f64).sqrt(), "rejected {rejected} of {trials}");
    }

    /// A second null: every served row wrong independently with probability r, functions of uneven size.
    #[test]
    fn betting_test_holds_its_level_under_row_level_nulls() {
        let (r, alpha, trials) = (0.05, 0.05, 400);
        let mut rejected = 0;
        let mut draw = rng(21);
        for t in 0..trials {
            let groups: Vec<GroupShare> = (0..500)
                .map(|_| {
                    let n = 1 + (draw() * 8.0) as usize;
                    let (mut s, mut w) = (0.0, 0.0);
                    for _ in 0..n {
                        if draw() < 0.5 {
                            s += 1.0;
                            if draw() < r {
                                w += 1.0;
                            }
                        }
                    }
                    GroupShare { wrong_served: w, served: s }
                })
                .collect();
            if served_risk_pvalue(&groups, r, None, t).unwrap() <= alpha {
                rejected += 1;
            }
        }
        assert!((rejected as f64) <= alpha * trials as f64 + 3.0 * (alpha * trials as f64).sqrt(), "rejected {rejected} of {trials}");
    }

    /// The same nulls read as independent rows (what this module refuses to
    /// do) reject far more often than alpha: the check can fail.
    #[test]
    fn treating_clustered_rows_as_independent_breaks_the_level() {
        let (r, alpha, trials) = (0.05, 0.05, 200);
        let mut rejected = 0;
        let mut draw = rng(12);
        for t in 0..trials {
            let mut rows = Vec::new();
            for _ in 0..500 {
                let bad = draw() < r;
                for _ in 0..6 {
                    if draw() < 0.6 {
                        rows.push(GroupShare { wrong_served: f64::from(u8::from(bad)), served: 1.0 });
                    }
                }
            }
            // A one-sided binomial test on rows, as if they were independent, at the null r.
            let k = rows.iter().filter(|g| g.wrong_served > 0.0).count() as u64;
            let p = binomial_cdf(k, rows.len() as u64, r);
            if p <= alpha {
                rejected += 1;
            }
            let _ = t;
        }
        assert!(rejected as f64 > 2.0 * alpha * trials as f64, "rejected only {rejected} of {trials}");
    }

    /// Under a clear alternative (risk 0.01 among half the rows served) the test rejects at alpha 0.01.
    #[test]
    fn betting_test_has_power_against_a_low_risk() {
        let mut draw = rng(13);
        let groups: Vec<GroupShare> = (0..500)
            .map(|_| {
                let served = (0..8).filter(|_| draw() < 0.55).count() as f64;
                GroupShare { wrong_served: if draw() < 0.01 { served } else { 0.0 }, served }
            })
            .collect();
        let p = served_risk_pvalue(&groups, 0.05, None, 1).unwrap();
        assert!(p < 0.01, "p = {p}");
    }

    /// A finite population whose row-weighted risk among served is exactly r, with all bad functions in
    /// two of forty "packages": strong dependence between members. A random half drawn without
    /// replacement, read in a random order, and tested against that population rejects at most alpha
    /// of the time. Package dependence does not matter: the randomness is the draw.
    fn clustered_population() -> Vec<GroupShare> {
        // 1200 functions, 8 served rows each; 60 bad ones (every served row wrong): sum(w - r s) = 60*7.6 - 1140*0.4 = 0.
        (0..1200).map(|g| GroupShare { wrong_served: if g < 60 { 8.0 } else { 0.0 }, served: 8.0 }).collect()
    }

    fn half(pop: &[GroupShare], draw: &mut impl FnMut() -> f64) -> Vec<GroupShare> {
        pop.iter().filter(|_| draw() < 0.5).copied().collect()
    }

    #[test]
    fn without_replacement_test_holds_its_level_on_a_clustered_finite_population() {
        let (r, alpha, trials) = (0.05, 0.05, 400);
        let pop = clustered_population();
        let mut draw = rng(31);
        let mut rejected = 0;
        for t in 0..trials {
            let sample = half(&pop, &mut draw);
            if served_risk_pvalue(&sample, r, Some(pop.len()), 1000 + t).unwrap() <= alpha {
                rejected += 1;
            }
        }
        assert!((rejected as f64) <= alpha * trials as f64 + 3.0 * (alpha * trials as f64).sqrt(), "rejected {rejected} of {trials}");
    }

    /// The same draws read in an order that is not random (every bad function last) reject far more
    /// often than alpha: the random order is what the finite-population test stands on.
    #[test]
    fn without_replacement_test_breaks_when_the_order_is_not_random() {
        let (r, alpha, trials) = (0.05, 0.05, 100);
        let pop = clustered_population();
        let mut draw = rng(32);
        let mut rejected = 0;
        for _ in 0..trials {
            let mut sample = half(&pop, &mut draw);
            sample.sort_by(|a, b| a.wrong_served.total_cmp(&b.wrong_served));
            // The identity order: permutation with this seed is not used; read as sorted.
            let u: Vec<f64> = sample.iter().map(|g| (g.wrong_served - r * g.served + r * 8.0) / ((1.0 + r) * 8.0)).collect();
            if sorted_order_pvalue(&u, r / (1.0 + r), pop.len()) <= alpha {
                rejected += 1;
            }
        }
        assert!(rejected as f64 > 2.0 * alpha * trials as f64, "rejected only {rejected} of {trials}");
    }

    /// `betting_pvalue` with the values read in the given order (test helper: inverts the permutation).
    fn sorted_order_pvalue(u: &[f64], mu0: f64, n: usize) -> f64 {
        let perm = permutation(u.len(), 7);
        let mut placed = vec![0.0; u.len()];
        for (i, k) in perm.iter().enumerate() {
            placed[*k] = u[i];
        }
        betting_pvalue(&placed, mu0, Some(n), 7).unwrap()
    }

    /// Against a clear alternative the finite-population test is at least as strong as the independent one.
    #[test]
    fn without_replacement_test_has_power_and_is_not_weaker() {
        let mut draw = rng(33);
        let pop: Vec<GroupShare> = (0..1200)
            .map(|_| {
                let served = (0..8).filter(|_| draw() < 0.55).count() as f64;
                GroupShare { wrong_served: if draw() < 0.01 { served } else { 0.0 }, served }
            })
            .collect();
        let sample = half(&pop, &mut draw);
        let wor = served_risk_pvalue(&sample, 0.05, Some(pop.len()), 5).unwrap();
        let iid = served_risk_pvalue(&sample, 0.05, None, 5).unwrap();
        assert!(wor < 0.01 && wor <= iid, "without replacement {wor}, independent {iid}");
    }

    #[test]
    fn a_population_smaller_than_the_sample_is_refused() {
        assert!(betting_pvalue(&[0.1, 0.2, 0.3], 0.05, Some(2), 1).is_err());
    }
}
