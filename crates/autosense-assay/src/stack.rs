//! Held-out conditional gain by posterior stacking (bits paper §8.2, §8.4).
//!
//! Stage one turns each instrument's reading into class log-posteriors with a
//! multinomial logistic regression whose regularisation is chosen by inner
//! group-fold log-loss; training rows get out-of-fold readings, evaluation
//! rows get the reading of a model fitted on all training rows. Stage two fits
//! the same kind of regression on the concatenated stage-one readings, with
//! and without the candidate. The per-row gain is
//! `log2 q1(y | panel, candidate) - log2 q0(y | panel)` on evaluation rows.
//!
//! Departure from the paper, stated: the paper cross-fits within one sample
//! over outer folds. Here the models are fitted on training rows from other
//! lineage groups (the design splits) and scored on a disjoint evaluation
//! split, so no outer fold is needed. Seeds vary the inner folds only.
//!
//! By Proposition 4 the expected gain equals the conditional information minus
//! the joint-model error plus the baseline-model error, so it is a lower bound
//! only where the baseline error is not the larger. That is checked by running
//! known-zero controls through this same function, not assumed.

use crate::mat::Mat;
use crate::softmax;
use rand::SeedableRng;
use rand::seq::SliceRandom;
use rand_chacha::ChaCha8Rng;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Variant {
    /// Stage two sees class log-posteriors.
    LogPost,
    /// Stage two sees log-posteriors and posteriors.
    LogPostPlusPost,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StackOpts {
    pub seeds: Vec<u64>,
    pub lambdas: Vec<f64>,
    pub oof_folds: usize,
    pub select_folds: usize,
    pub variant: Variant,
}

impl Default for StackOpts {
    fn default() -> Self {
        Self {
            seeds: vec![11, 23, 37, 41, 53],
            lambdas: vec![1e-4, 1e-3, 1e-2, 1e-1, 1.0],
            oof_folds: 5,
            select_folds: 3,
            variant: Variant::LogPost,
        }
    }
}

/// Labels and lineage groups. Evaluation groups are needed only by the
/// bootstrap, so they are not part of the task.
#[derive(Debug, Clone, Copy)]
pub struct Task<'a> {
    pub classes: usize,
    pub y_train: &'a [usize],
    pub g_train: &'a [usize],
    pub y_eval: &'a [usize],
}

/// Fold index per row; every row of one group lands in one fold.
pub fn group_folds(groups: &[usize], k: usize, seed: u64) -> Vec<usize> {
    let mut uniq: Vec<usize> = groups.iter().copied().collect::<BTreeSet<_>>().into_iter().collect();
    assert!(uniq.len() >= k, "fewer groups than folds");
    uniq.shuffle(&mut ChaCha8Rng::seed_from_u64(seed));
    let fold_of: std::collections::BTreeMap<usize, usize> = uniq.iter().enumerate().map(|(i, g)| (*g, i % k)).collect();
    groups.iter().map(|g| fold_of[g]).collect()
}

fn split_rows(folds: &[usize], f: usize) -> (Vec<usize>, Vec<usize>) {
    let inside = (0..folds.len()).filter(|i| folds[*i] == f).collect();
    let outside = (0..folds.len()).filter(|i| folds[*i] != f).collect();
    (inside, outside)
}

fn pick(y: &[usize], idx: &[usize]) -> Vec<usize> {
    idx.iter().map(|i| y[*i]).collect()
}

fn select_lambda(x: &Mat, y: &[usize], groups: &[usize], classes: usize, opts: &StackOpts, seed: u64) -> f64 {
    let folds = group_folds(groups, opts.select_folds, seed);
    // Every (lambda, fold) fit is independent, so all run side by side; each fold's rows are gathered once.
    // The losses are then added in the same order as a serial loop would add them, so the choice is the same.
    let sides: Vec<(Mat, Vec<usize>, Mat, Vec<usize>)> = (0..opts.select_folds)
        .map(|f| {
            let (inside, outside) = split_rows(&folds, f);
            (x.gather(&outside), pick(y, &outside), x.gather(&inside), pick(y, &inside))
        })
        .collect();
    let terms: Vec<f64> = (0..opts.lambdas.len() * opts.select_folds)
        .into_par_iter()
        .map(|k| {
            let (lam, (xo, yo, xi, yi)) = (opts.lambdas[k / opts.select_folds], &sides[k % opts.select_folds]);
            let m = softmax::fit(xo, yo, classes, lam);
            softmax::log_loss(&m, xi, yi) * yi.len() as f64
        })
        .collect();
    let mut best = (f64::INFINITY, opts.lambdas[0]);
    for (l, &lam) in opts.lambdas.iter().enumerate() {
        let mut loss = 0.0;
        for f in 0..opts.select_folds {
            loss += terms[l * opts.select_folds + f];
        }
        // Ties go to the stronger regularisation.
        if loss <= best.0 {
            best = (loss, lam);
        }
    }
    best.1
}

fn features(lp: &Mat, variant: Variant) -> Mat {
    let floor = (1e-9f64).ln();
    let mut clipped = lp.clone();
    clipped.data.iter_mut().for_each(|v| *v = v.max(floor));
    match variant {
        Variant::LogPost => clipped,
        Variant::LogPostPlusPost => {
            let mut post = lp.clone();
            post.data.iter_mut().for_each(|v| *v = v.exp());
            Mat::hcat(&[&clipped, &post])
        }
    }
}

/// One instrument's stage-one reading for one seed.
#[derive(Debug, Clone)]
pub struct Reading {
    pub train: Mat,
    pub eval: Mat,
    /// Fits behind this reading that did not reach the gradient tolerance.
    pub unconverged: usize,
}

fn mix(seed: u64, tag: u64) -> u64 {
    seed.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(tag)
}

pub fn stage_one_seed(x_train: &Mat, x_eval: &Mat, task: &Task, opts: &StackOpts, seed: u64) -> Reading {
    assert_eq!(x_train.rows, task.y_train.len());
    assert_eq!(x_eval.rows, task.y_eval.len());
    let lam = select_lambda(x_train, task.y_train, task.g_train, task.classes, opts, mix(seed, 1));
    let folds = group_folds(task.g_train, opts.oof_folds, mix(seed, 2));
    let mut oof = Mat::zeros(x_train.rows, task.classes);
    let mut unconverged = 0;
    // The out-of-fold fits and the full fit are independent; they run side by side and are written in fold order.
    let (per_fold, m) = rayon::join(
        || {
            (0..opts.oof_folds)
                .into_par_iter()
                .map(|f| {
                    let (inside, outside) = split_rows(&folds, f);
                    let m = softmax::fit(&x_train.gather(&outside), &pick(task.y_train, &outside), task.classes, lam);
                    (inside.clone(), m.log_probs(&x_train.gather(&inside)), m.converged)
                })
                .collect::<Vec<_>>()
        },
        || softmax::fit(x_train, task.y_train, task.classes, lam),
    );
    for (inside, lp, converged) in per_fold {
        unconverged += usize::from(!converged);
        for (r, i) in inside.iter().enumerate() {
            oof.row_mut(*i).copy_from_slice(lp.row(r));
        }
    }
    unconverged += usize::from(!m.converged);
    Reading { train: features(&oof, opts.variant), eval: features(&m.log_probs(x_eval), opts.variant), unconverged }
}

/// Stage-one readings of one instrument, one per seed in `opts.seeds`.
pub fn stage_one(x_train: &Mat, x_eval: &Mat, task: &Task, opts: &StackOpts) -> Vec<Reading> {
    opts.seeds.par_iter().map(|s| stage_one_seed(x_train, x_eval, task, opts, *s)).collect()
}

/// Natural-log class posteriors `q(. | readings)` on evaluation rows. With no
/// readings, `q` is the training class prior (add-half smoothed so an unseen
/// class is not `-inf`).
fn held_out_logp(readings: &[&Reading], task: &Task, opts: &StackOpts, seed: u64) -> (Mat, usize) {
    if readings.is_empty() {
        let mut counts = vec![0.5; task.classes];
        task.y_train.iter().for_each(|c| counts[*c] += 1.0);
        let total: f64 = counts.iter().sum();
        let row: Vec<f64> = counts.iter().map(|c| (c / total).ln()).collect();
        return (Mat::from_rows(&vec![row; task.y_eval.len()]), 0);
    }
    let train = Mat::hcat(&readings.iter().map(|r| &r.train).collect::<Vec<_>>());
    let eval = Mat::hcat(&readings.iter().map(|r| &r.eval).collect::<Vec<_>>());
    let lam = select_lambda(&train, task.y_train, task.g_train, task.classes, opts, mix(seed, 3));
    let m = softmax::fit(&train, task.y_train, task.classes, lam);
    (m.log_probs(&eval), usize::from(!m.converged) + readings.iter().map(|r| r.unconverged).sum::<usize>())
}

/// `log2 q(y_i | readings)` on evaluation rows.
fn held_out_log2(readings: &[&Reading], task: &Task, opts: &StackOpts, seed: u64) -> (Vec<f64>, usize) {
    let (lp, unconverged) = held_out_logp(readings, task, opts, seed);
    (task.y_eval.iter().enumerate().map(|(i, c)| lp.row(i)[*c] / std::f64::consts::LN_2).collect(), unconverged)
}

/// Class posteriors on evaluation rows, averaged over seeds: the predictor a
/// panel unlocks. Rows sum to one.
pub fn posteriors(task: &Task, joint: &[&[Reading]], opts: &StackOpts) -> (Mat, usize) {
    let per_seed: Vec<(Mat, usize)> =
        (0..opts.seeds.len()).into_par_iter().map(|s| held_out_logp(&joint.iter().map(|r| &r[s]).collect::<Vec<_>>(), task, opts, opts.seeds[s])).collect();
    let mut out = Mat::zeros(task.y_eval.len(), task.classes);
    let mut unconverged = 0;
    for (lp, u) in &per_seed {
        out.data.iter_mut().zip(&lp.data).for_each(|(o, v)| *o += v.exp() / per_seed.len() as f64);
        unconverged += u;
    }
    (out, unconverged)
}

#[derive(Debug, Clone)]
pub struct GainRows {
    /// Per evaluation row, averaged over seeds, in bits.
    pub gains: Vec<f64>,
    pub base_log2: Vec<f64>,
    pub joint_log2: Vec<f64>,
    pub unconverged: usize,
}

/// One panel's stage-two fit: per seed, `log2 q(y_i | panel)` on evaluation
/// rows and the fits behind it that did not converge. A panel's fit does not
/// depend on what it is compared with, so one fit serves every gain it is the
/// base (or the joint) of.
#[derive(Debug, Clone)]
pub struct PanelFit {
    pub per_seed: Vec<(Vec<f64>, usize)>,
}

/// The stage-two fit of `panel`, one per seed in `opts.seeds`.
pub fn panel_fit(task: &Task, panel: &[&[Reading]], opts: &StackOpts) -> PanelFit {
    PanelFit {
        per_seed: (0..opts.seeds.len()).into_par_iter().map(|s| held_out_log2(&panel.iter().map(|r| &r[s]).collect::<Vec<_>>(), task, opts, opts.seeds[s])).collect(),
    }
}

/// Per-row held-out gain of the panel fitted as `joint` over the one fitted as
/// `base`; `joint` must contain every instrument of `base`.
pub fn gain_between(base: &PanelFit, joint: &PanelFit) -> GainRows {
    assert_eq!(base.per_seed.len(), joint.per_seed.len(), "fits over different seeds");
    let n = base.per_seed.first().map_or(0, |s| s.0.len());
    let k = base.per_seed.len() as f64;
    let mut base_log2 = vec![0.0; n];
    let mut joint_log2 = vec![0.0; n];
    let mut unconverged = 0;
    for ((b, ub), (j, uj)) in base.per_seed.iter().zip(&joint.per_seed) {
        for i in 0..n {
            base_log2[i] += b[i] / k;
            joint_log2[i] += j[i] / k;
        }
        unconverged += ub + uj;
    }
    let gains = joint_log2.iter().zip(&base_log2).map(|(j, b)| j - b).collect();
    GainRows { gains, base_log2, joint_log2, unconverged }
}

/// Per-row held-out gain of `joint` over `base`. Each element of either slice
/// is one instrument's per-seed readings from [`stage_one`]; `joint` must
/// contain every instrument of `base` for the inputs to be nested.
pub fn gain_rows(task: &Task, base: &[&[Reading]], joint: &[&[Reading]], opts: &StackOpts) -> GainRows {
    let (b, j) = rayon::join(|| panel_fit(task, base, opts), || panel_fit(task, joint, opts));
    gain_between(&b, &j)
}
