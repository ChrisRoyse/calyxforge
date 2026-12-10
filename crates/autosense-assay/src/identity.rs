//! The identity bound (bits paper §8.5).
//!
//! The anchor is which of `N` enumerated items a query came from, so
//! `H(Y) = log2 N` exactly and the uniform baseline is exactly right. Each
//! instrument contributes one similarity between query `i` and item `j`,
//! standardised within the query's row; a panel scores item `j` by a weighted
//! sum and predicts through a softmax over all `N` items. The per-query
//! quantity `log2 N + log2 softmax_i(true item)` is a lower bound in
//! expectation on the bits the panel's readings carry about identity, and
//! never exceeds `log2 N`.
//!
//! Weights are fitted on one identity problem (design items) and scored on
//! another (evaluation items); the paper fits on half the queries of one
//! problem and scores the other half. Each instrument enters through one
//! weight on one scalar similarity, so information living in an interaction
//! between instruments is invisible here. That limit is the paper's.

use crate::mat::Mat;
use rayon::prelude::*;

#[derive(Debug, Clone)]
pub struct Identity {
    pub n_items: usize,
    /// True item of each query.
    pub query_item: Vec<usize>,
    /// Bootstrap cluster of each query: its lineage group. Equal to
    /// `query_item` when items are the lineage groups themselves.
    pub query_cluster: Vec<usize>,
    /// Per instrument: queries by items, standardised within each row.
    pub sims: Vec<Mat>,
}

fn unit_rows(m: &Mat) -> Mat {
    let mut u = m.clone();
    for i in 0..u.rows {
        let norm = u.row(i).iter().map(|v| v * v).sum::<f64>().sqrt();
        if norm > 0.0 {
            u.row_mut(i).iter_mut().for_each(|v| *v /= norm);
        }
    }
    u
}

/// Query-by-item similarity: the largest cosine between the query's reading
/// and any key reading of the item, standardised within each query row.
///
/// Query and key rows must come from disjoint atoms. When the same atoms serve
/// as both (leave-one-out), `skip = (query_pos, key_pos)` gives each row's
/// position within its item, and a query at position `p` ignores the key at
/// position `p` of EVERY item, its own included. Dropping only the query's own
/// row would leave the true item as the one item short of a key, which a
/// fitted weight can read as identity with no information in the reading.
pub fn similarity(query: &Mat, key: &Mat, key_item: &[usize], n_items: usize, skip: Option<(&[usize], &[usize])>) -> Mat {
    assert_eq!(query.cols, key.cols, "query and key readings differ in width");
    assert_eq!(key.rows, key_item.len());
    let mut seen = vec![false; n_items];
    key_item.iter().for_each(|j| seen[*j] = true);
    assert!(seen.iter().all(|s| *s), "an item has no key reading");
    let (q, k) = (unit_rows(query), unit_rows(key));
    let mut out = Mat { rows: q.rows, cols: n_items, data: vec![f64::NEG_INFINITY; q.rows * n_items] };
    for i in 0..q.rows {
        let qi = q.row(i);
        let o = out.row_mut(i);
        for (r, item) in key_item.iter().enumerate() {
            if skip.is_some_and(|(qp, kp)| qp[i] == kp[r]) {
                continue;
            }
            let s: f64 = qi.iter().zip(k.row(r)).map(|(a, b)| a * b).sum();
            if s > o[*item] {
                o[*item] = s;
            }
        }
        // An item whose only key was skipped cannot match; it reads the row minimum.
        let floor = o.iter().copied().filter(|v| v.is_finite()).fold(f64::INFINITY, f64::min);
        o.iter_mut().filter(|v| !v.is_finite()).for_each(|v| *v = if floor.is_finite() { floor } else { 0.0 });
        let mean = o.iter().sum::<f64>() / n_items as f64;
        let sd = (o.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / n_items as f64).sqrt();
        // A row that cannot tell items apart reads zero for every item.
        o.iter_mut().for_each(|v| *v = if sd > 1e-12 { (*v - mean) / sd } else { 0.0 });
    }
    out
}

fn scores(p: &Identity, which: &[usize], w: &[f64], i: usize) -> Vec<f64> {
    let mut s = vec![0.0; p.n_items];
    for (k, wk) in which.iter().zip(w) {
        for (sj, z) in s.iter_mut().zip(p.sims[*k].row(i)) {
            *sj += wk * z;
        }
    }
    s
}

fn log_softmax_at(s: &[f64], j: usize) -> f64 {
    let top = s.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    s[j] - top - s.iter().map(|v| (v - top).exp()).sum::<f64>().ln()
}

/// Per-query bound in bits for the instruments `which` with weights `w`.
pub fn bound_rows(p: &Identity, which: &[usize], w: &[f64]) -> Vec<f64> {
    let log_n = (p.n_items as f64).log2();
    (0..p.query_item.len())
        .map(|i| log_n + log_softmax_at(&scores(p, which, w, i), p.query_item[i]) / std::f64::consts::LN_2)
        .collect()
}

/// Mean log-softmax of the true item minus the ridge, with its gradient and
/// (negated) Hessian. Per-query terms are computed in parallel and summed
/// serially in row order, so the result does not depend on the thread pool.
fn objective(p: &Identity, which: &[usize], w: &[f64], ridge: f64) -> (f64, Vec<f64>, Vec<f64>) {
    let k = w.len();
    let q = p.query_item.len() as f64;
    let terms: Vec<(f64, Vec<f64>, Vec<f64>)> = (0..p.query_item.len())
        .into_par_iter()
        .map(|i| {
            let s = scores(p, which, w, i);
            let top = s.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let lse = top + s.iter().map(|v| (v - top).exp()).sum::<f64>().ln();
            let t = p.query_item[i];
            let rows: Vec<&[f64]> = which.iter().map(|a| p.sims[*a].row(i)).collect();
            let mut mean = vec![0.0; k];
            let mut second = vec![0.0; k * k];
            for (j, sj) in s.iter().enumerate() {
                let pj = (sj - lse).exp();
                if pj < 1e-300 {
                    continue;
                }
                for a in 0..k {
                    let za = pj * rows[a][j];
                    mean[a] += za;
                    for b in a..k {
                        second[a * k + b] += za * rows[b][j];
                    }
                }
            }
            let g: Vec<f64> = (0..k).map(|a| rows[a][t] - mean[a]).collect();
            // Covariance of the similarities under the model's posterior.
            for a in 0..k {
                for b in a..k {
                    second[a * k + b] -= mean[a] * mean[b];
                }
            }
            (s[t] - lse, g, second)
        })
        .collect();
    let mut f = 0.0;
    let mut g = vec![0.0; k];
    let mut h = vec![0.0; k * k];
    for (fi, gi, hi) in &terms {
        f += fi;
        g.iter_mut().zip(gi).for_each(|(a, b)| *a += b);
        h.iter_mut().zip(hi).for_each(|(a, b)| *a += b);
    }
    f = f / q - 0.5 * ridge * w.iter().map(|v| v * v).sum::<f64>();
    for a in 0..k {
        g[a] = g[a] / q - ridge * w[a];
        for b in a..k {
            let v = h[a * k + b] / q + if a == b { ridge } else { 0.0 };
            h[a * k + b] = v;
            h[b * k + a] = v;
        }
    }
    (f, g, h)
}

/// Solves `h x = g` for symmetric positive definite `h` by Gaussian
/// elimination with partial pivoting; `None` if `h` is numerically singular.
fn solve(h: &[f64], g: &[f64]) -> Option<Vec<f64>> {
    let k = g.len();
    let mut a: Vec<Vec<f64>> = (0..k).map(|r| h[r * k..(r + 1) * k].iter().copied().chain([g[r]]).collect()).collect();
    for c in 0..k {
        let pivot = (c..k).max_by(|x, y| a[*x][c].abs().total_cmp(&a[*y][c].abs()))?;
        if a[pivot][c].abs() < 1e-14 {
            return None;
        }
        a.swap(c, pivot);
        for r in 0..k {
            if r != c {
                let m = a[r][c] / a[c][c];
                for j in c..=k {
                    a[r][j] -= m * a[c][j];
                }
            }
        }
    }
    Some((0..k).map(|r| a[r][k] / a[r][r]).collect())
}

/// Maximises the mean log-softmax of the true item (concave) by damped
/// Newton steps with backtracking. Gradient ascent was the first version and
/// was a real error: with one instrument wanting a weight near 135 and
/// another near 0.5 it stopped far from the optimum, so a panel with an added
/// instrument scored BELOW the panel without it.
pub fn fit_weights(p: &Identity, which: &[usize], ridge: f64) -> Vec<f64> {
    fit_weights_checked(p, which, ridge, MAX_ITER).0
}

/// Newton steps allowed before a fit is called unconverged.
pub const MAX_ITER: usize = 200;
/// A fit has converged when the Newton decrement (the gain a full step
/// promises, in nats) is at or below this.
pub const CONVERGED_DECREMENT: f64 = 1e-6;

/// The weights, and whether the ascent reached a stationary point: it stopped
/// because the Newton decrement fell to `CONVERGED_DECREMENT` or below, not
/// because it ran out of steps or the line search found no improving step
/// while a larger gain was still promised.
pub fn fit_weights_checked(p: &Identity, which: &[usize], ridge: f64, max_iter: usize) -> (Vec<f64>, bool) {
    let mut w = vec![0.0; which.len()];
    if which.is_empty() {
        return (w, true);
    }
    let (mut f, mut g, mut h) = objective(p, which, &w, ridge);
    let mut last = f64::INFINITY;
    for _ in 0..max_iter {
        // Levenberg damping keeps the step defined where the posterior has
        // collapsed and the curvature is nearly zero.
        let k = w.len();
        let mut damped = h.clone();
        (0..k).for_each(|a| damped[a * k + a] += 1e-9);
        let step = solve(&damped, &g).unwrap_or_else(|| g.clone());
        let decrement: f64 = step.iter().zip(&g).map(|(a, b)| a * b).sum();
        last = decrement;
        if decrement <= 1e-12 {
            break;
        }
        let mut t = 1.0;
        let mut moved = false;
        for _ in 0..40 {
            let trial: Vec<f64> = w.iter().zip(&step).map(|(a, b)| a + t * b).collect();
            let (ft, gt, ht) = objective(p, which, &trial, ridge);
            if ft.is_finite() && ft >= f + 1e-4 * t * decrement {
                (w, f, g, h) = (trial, ft, gt, ht);
                moved = true;
                break;
            }
            t *= 0.5;
        }
        if !moved {
            break;
        }
        last = f64::INFINITY;
    }
    if last.is_infinite() {
        // The loop ended on a step that moved: measure where it stopped.
        let k = w.len();
        let mut damped = h.clone();
        (0..k).for_each(|a| damped[a * k + a] += 1e-9);
        let step = solve(&damped, &g).unwrap_or_else(|| g.clone());
        last = step.iter().zip(&g).map(|(a, b)| a * b).sum();
    }
    (w, last <= CONVERGED_DECREMENT)
}

/// Only large enough to keep the objective strictly concave. A ridge of 1e-3
/// was a real error: where items are told apart by small differences in
/// similarity the best weight is large (about 24 on a rehearsal cohort), the
/// penalty then costs tenths of a bit, and a second copy of the instrument
/// buys the same total weight at half the penalty, so a copy "added" 0.32
/// bits. Found by the copy control on a rehearsal cohort.
pub const RIDGE: f64 = 1e-6;

/// Per-query bits of the panel `which` on `eval`, weights fitted on `train`.
pub fn panel_rows(train: &Identity, eval: &Identity, which: &[usize]) -> Vec<f64> {
    bound_rows(eval, which, &fit_weights(train, which, RIDGE))
}

/// `panel_rows`, with the number of weight fits (0 or 1) that did not converge.
pub fn panel_rows_checked(train: &Identity, eval: &Identity, which: &[usize]) -> (Vec<f64>, usize) {
    let (w, ok) = fit_weights_checked(train, which, RIDGE, MAX_ITER);
    (bound_rows(eval, which, &w), usize::from(!ok))
}

/// `gain_rows`, with the number of weight fits (0 to 2) that did not converge.
pub fn gain_rows_checked(train: &Identity, eval: &Identity, base: &[usize], joint: &[usize]) -> (Vec<f64>, usize) {
    let (b, ub) = panel_rows_checked(train, eval, base);
    let (j, uj) = panel_rows_checked(train, eval, joint);
    (j.iter().zip(&b).map(|(j, b)| j - b).collect(), ub + uj)
}

/// Per-query gain of `joint` over `base` on `eval`, weights fitted on `train`.
pub fn gain_rows(train: &Identity, eval: &Identity, base: &[usize], joint: &[usize]) -> Vec<f64> {
    let b = panel_rows(train, eval, base);
    panel_rows(train, eval, joint).iter().zip(&b).map(|(j, b)| j - b).collect()
}
