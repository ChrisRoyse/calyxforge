//! The two anchors every candidate is measured against, as reusable problems.
//!
//! * the class outcome, by stacked held-out log-loss gain;
//! * identity among the lineage groups of a split, by the identity bound.
//!
//! Both take readings as one matrix per instrument over a fixed row order and
//! return per-row gains with the cluster each row belongs to, so one bootstrap
//! serves both.

use autosense::contract::alpha_adj;
use autosense::error::Result;
use autosense_assay::boot::{Interval, cluster_bootstrap};
use autosense_assay::identity::{self, Identity};
use autosense_assay::mat::Mat;
use autosense_assay::stack::{self, Reading, StackOpts, Task};
use std::collections::BTreeMap;

/// Resamples at the adjusted level: 20 draws beyond alpha_adj = 0.001.
pub const N_BOOT: usize = 20_000;
pub const BOOT_SEED: u64 = 0x5EED_B007;

pub fn interval(gains: &[f64], clusters: &[usize]) -> Result<Interval> {
    cluster_bootstrap(gains, clusters, alpha_adj(), N_BOOT, BOOT_SEED)
}

/// Rows of the training and evaluation sides of an outcome problem.
pub struct Outcome {
    pub classes: usize,
    pub train_rows: Vec<usize>,
    pub eval_rows: Vec<usize>,
    pub y_train: Vec<usize>,
    pub g_train: Vec<usize>,
    pub y_eval: Vec<usize>,
    pub g_eval: Vec<usize>,
    pub opts: StackOpts,
}

impl Outcome {
    /// `y` and `group` cover all rows; the two row lists select the sides.
    pub fn new(classes: usize, y: &[usize], group: &[usize], train_rows: Vec<usize>, eval_rows: Vec<usize>, opts: StackOpts) -> Self {
        let pick = |v: &[usize], rows: &[usize]| rows.iter().map(|i| v[*i]).collect::<Vec<_>>();
        Self {
            classes,
            y_train: pick(y, &train_rows),
            g_train: pick(group, &train_rows),
            y_eval: pick(y, &eval_rows),
            g_eval: pick(group, &eval_rows),
            train_rows,
            eval_rows,
            opts,
        }
    }

    fn task(&self) -> Task<'_> {
        Task { classes: self.classes, y_train: &self.y_train, g_train: &self.g_train, y_eval: &self.y_eval }
    }

    /// Stage-one readings of one instrument given over all rows.
    pub fn read(&self, x: &Mat) -> Vec<Reading> {
        stack::stage_one(&x.gather(&self.train_rows), &x.gather(&self.eval_rows), &self.task(), &self.opts)
    }

    /// Interval on the gain of `joint` over `base`, and unconverged fits.
    pub fn gain(&self, base: &[&[Reading]], joint: &[&[Reading]]) -> Result<(Interval, usize)> {
        let g = stack::gain_rows(&self.task(), base, joint, &self.opts);
        Ok((interval(&g.gains, &self.g_eval)?, g.unconverged))
    }

    /// The stage-two fit of one panel, to be reused across several gains.
    pub fn fit(&self, panel: &[&[Reading]]) -> stack::PanelFit {
        stack::panel_fit(&self.task(), panel, &self.opts)
    }

    /// `gain`, from panels already fitted: the same numbers, each fit done once.
    pub fn gain_between(&self, base: &stack::PanelFit, joint: &stack::PanelFit) -> Result<(Interval, usize)> {
        let g = stack::gain_between(base, joint);
        Ok((interval(&g.gains, &self.g_eval)?, g.unconverged))
    }

    /// Interval on the held-out log-loss in bits of the panel `joint`. Its
    /// upper bound is the certified deficit: sufficiency is stated as the
    /// evaluation entropy minus this, not as a gain over the training prior,
    /// which over-reads when the two priors differ.
    pub fn log_loss(&self, joint: &[&[Reading]]) -> Result<(Interval, usize)> {
        let g = stack::gain_rows(&self.task(), &[], joint, &self.opts);
        let loss: Vec<f64> = g.joint_log2.iter().map(|v| -v).collect();
        Ok((interval(&loss, &self.g_eval)?, g.unconverged))
    }

    /// Bits per row that a direct fit of `x` gains over the class prior ON THE
    /// ROWS IT WAS FITTED ON. Not a measurement of information: it is the
    /// in-sample figure the fingerprint check compares with the held-out gain.
    pub fn train_fit_bits(&self, x: &Mat) -> f64 {
        let xt = x.gather(&self.train_rows);
        let m = autosense_assay::softmax::fit(&xt, &self.y_train, self.classes, 1e-4);
        let lp = m.log_probs(&xt);
        let mut prior = vec![0.5; self.classes];
        self.y_train.iter().for_each(|c| prior[*c] += 1.0);
        let total: f64 = prior.iter().sum();
        let n = self.y_train.len() as f64;
        self.y_train.iter().enumerate().map(|(i, c)| lp.row(i)[*c] / std::f64::consts::LN_2 - (prior[*c] / total).log2()).sum::<f64>() / n
    }

    /// Empirical entropy of the evaluation labels, in bits.
    pub fn eval_entropy(&self) -> f64 {
        let mut c = vec![0.0; self.classes];
        self.y_eval.iter().for_each(|y| c[*y] += 1.0);
        let n = self.y_eval.len() as f64;
        -c.iter().filter(|v| **v > 0.0).map(|v| v / n * (v / n).log2()).sum::<f64>()
    }
}

/// Identity among the groups of one row set. Within each group the first half
/// of its rows (in the given order) are keys and the rest are queries.
pub struct IdentitySide {
    pub n_items: usize,
    pub key_rows: Vec<usize>,
    pub key_item: Vec<usize>,
    pub query_rows: Vec<usize>,
    pub query_item: Vec<usize>,
    /// Bootstrap cluster of each query (see [`IdentitySide::clustered`]).
    pub query_cluster: Vec<usize>,
    /// Leave-one-out sides only: each row's position within its item. A query
    /// ignores the key at its own position in every item.
    pub pos: Option<Vec<usize>>,
}

impl IdentitySide {
    pub fn new(rows: &[usize], group: &[usize]) -> Self {
        let mut by: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        rows.iter().for_each(|r| by.entry(group[*r]).or_default().push(*r));
        let mut s = Self { n_items: by.len(), key_rows: vec![], key_item: vec![], query_rows: vec![], query_item: vec![], query_cluster: vec![], pos: None };
        for (item, (_, members)) in by.into_iter().enumerate() {
            assert!(members.len() >= 2, "an item needs a key row and a query row");
            let half = members.len() / 2;
            for (i, r) in members.into_iter().enumerate() {
                if i < half {
                    s.key_rows.push(r);
                    s.key_item.push(item);
                } else {
                    s.query_rows.push(r);
                    s.query_item.push(item);
                }
            }
        }
        s.query_cluster = s.query_item.clone();
        s
    }

    /// Every row is a query. A query at position `p` of its group is compared
    /// with every group's rows except the one at position `p`, so the true
    /// group is treated exactly like the others. Twice the queries of
    /// [`IdentitySide::new`].
    ///
    /// An item with a single row has no key to be retrieved by and is left
    /// out; `n_items` counts the items kept.
    pub fn leave_one_out(rows: &[usize], group: &[usize]) -> Self {
        let mut by: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        rows.iter().for_each(|r| by.entry(group[*r]).or_default().push(*r));
        by.retain(|_, members| members.len() >= 2);
        let mut s = Self { n_items: by.len(), key_rows: vec![], key_item: vec![], query_rows: vec![], query_item: vec![], query_cluster: vec![], pos: None };
        let mut pos = Vec::new();
        for (item, (_, members)) in by.into_iter().enumerate() {
            for (p, r) in members.into_iter().enumerate() {
                s.key_rows.push(r);
                s.key_item.push(item);
                pos.push(p);
            }
        }
        s.query_rows = s.key_rows.clone();
        s.query_item = s.key_item.clone();
        s.query_cluster = s.query_item.clone();
        s.pos = Some(pos);
        s
    }

    /// Resamples by lineage group instead of by item, for items that are
    /// finer than the groups the splits were drawn by.
    pub fn clustered(mut self, lineage: &[usize]) -> Self {
        self.query_cluster = self.query_rows.iter().map(|r| lineage[*r]).collect();
        self
    }

    pub fn problem(&self, instruments: &[&Mat]) -> Identity {
        let sims = instruments
            .iter()
            .map(|x| identity::similarity(&x.gather(&self.query_rows), &x.gather(&self.key_rows), &self.key_item, self.n_items, self.pos.as_deref().map(|p| (p, p))))
            .collect();
        Identity { n_items: self.n_items, query_item: self.query_item.clone(), query_cluster: self.query_cluster.clone(), sims }
    }
}

/// Interval on the identity gain of `joint` over `base` (instrument indices).
pub fn identity_gain(train: &Identity, eval: &Identity, base: &[usize], joint: &[usize]) -> Result<Interval> {
    interval(&identity::gain_rows(train, eval, base, joint), &eval.query_cluster)
}

/// `identity_gain`, with the number of weight fits that did not converge.
pub fn identity_gain_checked(train: &Identity, eval: &Identity, base: &[usize], joint: &[usize]) -> Result<(Interval, usize)> {
    let (rows, unconverged) = identity::gain_rows_checked(train, eval, base, joint);
    Ok((interval(&rows, &eval.query_cluster)?, unconverged))
}
