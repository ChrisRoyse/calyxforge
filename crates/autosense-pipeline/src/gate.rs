//! The assay gate: one candidate, one anchor, the full control battery through
//! the same code path, and the three-way verdict of bits paper Eq. (51).
//!
//! ```text
//! ADMITTED        gate usable and L >= delta
//! NOT_ADMITTED    gate usable and U <  delta
//! CONTROL_FAILED  a control did not behave: the gate measured nothing
//! UNDERPOWERED    otherwise (interval straddles delta, or a fit did not converge)
//! ```
//!
//! The gate is usable only if every known-zero control has a lower bound below
//! delta and every planted control has a lower bound at or above it. A gate
//! that cannot see its own planted control has not measured the candidate.
//!
//! Known-zero controls are functions of the conditioning set `C = panel + the
//! candidate`, so their true gain over `C` is exactly zero (Proposition 5):
//! copy, negation, doubling, rotation, `sin(3a)`; plus independent Gaussian
//! noise and an independent per-row categorical.

use crate::anchors::{IdentitySide, Outcome, identity_gain_checked};
use autosense::contract::DELTA_BITS;
use autosense::error::Result;
use autosense_assay::boot::Interval;
use autosense_assay::identity::Identity;
use autosense_assay::mat::Mat;
use autosense_assay::stack::Reading;
use autosense_assay::synth::normal;
use rand::Rng;
use rand::SeedableRng;
use rayon::prelude::*;
use rand::seq::SliceRandom;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Known-zero controls valid for a similarity reader (identity anchor), from 2026-12-12 (v4 on).
pub const IDENTITY_KNOWN_ZEROS: [&str; 5] = ["known_zero:copy", "known_zero:negation", "known_zero:doubling", "known_zero:noise", "known_zero:discrete_noise"];
pub const PLANTED_WEAK_D: f64 = 0.5;
pub const PLANTED_STRONG_D: f64 = 2.0;
/// A planted control must recover this share of its standalone value.
pub const PLANTED_RECOVERY: f64 = 0.5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Verdict {
    Admitted,
    NotAdmitted,
    Underpowered,
    /// A known-zero control showed signal, or a planted control was not seen.
    /// Until 2026-12 this was reported as `UNDERPOWERED`; records written
    /// before then keep that label.
    ControlFailed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Expect {
    /// Lower bound must be below delta.
    Zero,
    /// Lower bound must be at or above delta.
    Positive,
    /// Mean must reach `PLANTED_RECOVERY` of the stated standalone truth.
    Recovery,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Control {
    pub name: String,
    pub expect: Expect,
    pub truth_bits: Option<f64>,
    pub mean: f64,
    pub lower: f64,
    pub upper: f64,
    pub pass: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnchorReport {
    pub anchor: String,
    pub candidate: String,
    pub conditioned_on: Vec<String>,
    pub gain: Interval,
    pub delta_bits: f64,
    pub controls: Vec<Control>,
    pub gate_usable: bool,
    pub verdict: Verdict,
    pub reason: String,
    pub unconverged_fits: usize,
    /// Outcome anchor only: bits the candidate gains over the prior on the
    /// rows it was fitted on. A candidate that fits its own lineage groups and
    /// does not transfer to held-out groups is a key fingerprint.
    pub train_fit_bits: Option<f64>,
    pub fingerprint_detected: bool,
    /// Identity anchor only: known-zero controls measured and reported but not used for the verdict
    /// (sin3, rotation45; predeclaration v4 section 4b). A sense admitted while one of these fails would
    /// have been refused under v3's control set, and the report says so.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reported_only_controls: Vec<Control>,
}

/// Standalone information of the planted controls on this anchor, from an
/// independent script (`scripts/planted_truth.py`), never from the estimator.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PlantedTruth {
    pub weak_bits: f64,
    pub strong_bits: f64,
}

fn control(name: &str, expect: Expect, truth_bits: Option<f64>, iv: &Interval) -> Control {
    let pass = match expect {
        Expect::Zero => iv.lower < DELTA_BITS,
        Expect::Positive => iv.lower >= DELTA_BITS,
        Expect::Recovery => iv.mean >= PLANTED_RECOVERY * truth_bits.expect("recovery needs a truth"),
    };
    Control { name: name.into(), expect, truth_bits, mean: iv.mean, lower: iv.lower, upper: iv.upper, pass }
}

fn conclude(gain: &Interval, controls: &[Control], unconverged: usize) -> (bool, Verdict, String) {
    let failed: Vec<&str> = controls.iter().filter(|c| !c.pass).map(|c| c.name.as_str()).collect();
    let zero_failed = controls.iter().any(|c| !c.pass && c.expect == Expect::Zero);
    let usable = failed.is_empty() && unconverged == 0;
    if !usable {
        if failed.is_empty() {
            return (false, Verdict::Underpowered, format!("{unconverged} fits did not converge"));
        }
        let why = if zero_failed {
            format!("ERR_FAILED_KNOWN_ZERO: controls failed: {}", failed.join(", "))
        } else {
            format!("gate could not see its planted control: {}", failed.join(", "))
        };
        return (false, Verdict::ControlFailed, why);
    }
    if gain.lower >= DELTA_BITS {
        (true, Verdict::Admitted, format!("lower bound {:.4} >= {DELTA_BITS}", gain.lower))
    } else if gain.upper < DELTA_BITS {
        (true, Verdict::NotAdmitted, format!("LOW_SIGNAL: upper bound {:.4} < {DELTA_BITS}", gain.upper))
    } else {
        (true, Verdict::Underpowered, format!("interval [{:.4}, {:.4}] straddles {DELTA_BITS}", gain.lower, gain.upper))
    }
}

fn map(a: &Mat, f: impl Fn(f64) -> f64) -> Mat {
    Mat { rows: a.rows, cols: a.cols, data: a.data.iter().map(|v| f(*v)).collect() }
}

fn gaussian(rows: usize, cols: usize, seed: u64) -> Mat {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    Mat { rows, cols, data: (0..rows * cols).map(|_| normal(&mut rng)).collect() }
}

/// Functions of `a` (and `b` when given) with zero conditional information,
/// plus independent noise.
pub fn known_zero_blocks(a: &Mat, b: Option<&Mat>, seed: u64) -> Vec<(String, Mat)> {
    let mut out = vec![
        ("known_zero:copy".to_string(), a.clone()),
        ("known_zero:negation".to_string(), map(a, |v| -v)),
        ("known_zero:doubling".to_string(), map(a, |v| 2.0 * v)),
        ("known_zero:sin3".to_string(), map(a, |v| (3.0 * v).sin())),
    ];
    let r = std::f64::consts::FRAC_1_SQRT_2;
    let rot = match b {
        Some(b) => {
            let w = a.cols.min(b.cols);
            Some(Mat::from_rows(&(0..a.rows).map(|i| (0..w).map(|j| r * (a.row(i)[j] + b.row(i)[j])).collect()).collect::<Vec<_>>()))
        }
        None if a.cols >= 2 => {
            Some(Mat::from_rows(&(0..a.rows).map(|i| (0..a.cols).map(|j| r * (a.row(i)[j] + a.row(i)[(j + 1) % a.cols])).collect()).collect::<Vec<_>>()))
        }
        None => None,
    };
    if let Some(m) = rot {
        out.push(("known_zero:rotation45".to_string(), m));
    }
    out.push(("known_zero:noise".to_string(), gaussian(a.rows, a.cols.max(1), seed)));
    // A per-row categorical with nothing in it. Exact matches between rows are
    // what a similarity reading keys on, and Gaussian noise never has any.
    let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0xD15C);
    let levels: Vec<usize> = (0..a.rows).map(|_| rng.random_range(0..6)).collect();
    out.push(("known_zero:discrete_noise".to_string(), Mat::one_hot(&levels, 6)));
    out
}

/// One seated instrument on the outcome anchor.
pub struct Seated<'a> {
    pub name: &'a str,
    pub raw: &'a Mat,
    pub readings: &'a [Reading],
}

/// Assays `cand` against the class outcome, conditional on `seated`.
/// `y` and `group` cover all rows of the row space `prob` was built on.
#[allow(clippy::too_many_arguments)]
pub fn assay_outcome(
    prob: &Outcome,
    y: &[usize],
    group: &[usize],
    seated: &[Seated],
    cand_name: &str,
    cand: &Mat,
    truth: PlantedTruth,
    seed: u64,
) -> Result<AnchorReport> {
    Ok(assay_outcome_reusing(prob, y, group, seated, cand_name, cand, truth, seed, None)?.report)
}

/// What [`assay_outcome_reusing`] computed that a caller can use again: the candidate's stage-one reading and
/// the stage-two fits of the seated panel and of the panel with the candidate.
pub struct OutcomeAssay {
    pub report: AnchorReport,
    pub reading: Vec<Reading>,
    pub base_fit: autosense_assay::stack::PanelFit,
    pub with_c_fit: autosense_assay::stack::PanelFit,
}

/// [`assay_outcome`], given the stage-two fit of `seated` if the caller already holds it (a fit is a fixed
/// function of the panel's readings, so a held fit and a new one are the same numbers).
#[allow(clippy::too_many_arguments)]
pub fn assay_outcome_reusing(
    prob: &Outcome,
    y: &[usize],
    group: &[usize],
    seated: &[Seated],
    cand_name: &str,
    cand: &Mat,
    truth: PlantedTruth,
    seed: u64,
    base_fit: Option<autosense_assay::stack::PanelFit>,
) -> Result<OutcomeAssay> {
    let base: Vec<&[Reading]> = seated.iter().map(|s| s.readings).collect();
    let r_c = prob.read(cand);
    let mut with_c = base.clone();
    with_c.push(&r_c);
    // The panel and the panel with the candidate are each fitted once and
    // reused as the base of every gain below; a fit does not depend on what it
    // is compared with, so the numbers are those of fitting each time.
    let (base_fit, with_c_fit) = rayon::join(|| base_fit.unwrap_or_else(|| prob.fit(&base)), || prob.fit(&with_c));
    let (gain, mut unconverged) = prob.gain_between(&base_fit, &with_c_fit)?;
    let mut controls = Vec::new();

    // Every control is independent of the others, so all of them (known zeros, planted, lens, permutation)
    // run side by side. Results are gathered in a fixed order; nothing depends on scheduling.
    let zeros_job = || -> Result<Vec<(Control, usize)>> {
        known_zero_blocks(cand, seated.first().map(|s| s.raw), seed)
            .par_iter()
            .map(|(name, block)| -> Result<_> {
                // The copy control is the candidate itself: its reading is the candidate's, already computed.
                let own;
                let r = if name == "known_zero:copy" { &r_c } else { own = prob.read(block); &own };
                let mut joint = with_c.clone();
                joint.push(r);
                let (iv, u) = prob.gain_between(&with_c_fit, &prob.fit(&joint))?;
                Ok((control(name, Expect::Zero, None, &iv), u))
            })
            .collect()
    };
    // Planted: d * onehot(y) + standard normal noise, one coordinate per class.
    let planted_job = || -> Result<Vec<(Control, Control, usize)>> {
        [("weak", PLANTED_WEAK_D, truth.weak_bits), ("strong", PLANTED_STRONG_D, truth.strong_bits)]
            .par_iter()
            .map(|(label, d, t)| -> Result<_> {
                let mut m = gaussian(y.len(), prob.classes, seed ^ d.to_bits());
                y.iter().enumerate().for_each(|(i, c)| m.row_mut(i)[*c] += d);
                let r = prob.read(&m);
                let mut joint = base.clone();
                joint.push(&r);
                let ((alone, u1), (cond, u2)) = {
                    let (a, b) = rayon::join(|| prob.gain(&[], &[&r]), || prob.gain_between(&base_fit, &prob.fit(&joint)));
                    (a?, b?)
                };
                Ok((
                    control(&format!("planted:{label}:standalone_recovery"), Expect::Recovery, Some(*t), &alone),
                    control(&format!("planted:{label}:conditional"), Expect::Positive, None, &cond),
                    u1 + u2,
                ))
            })
            .collect()
    };
    let permuted = Outcome::new(prob.classes, &permute_labels(y, group, seed ^ 0xBEEF), group, prob.train_rows.clone(), prob.eval_rows.clone(), prob.opts.clone());
    let lens_perm_job = || {
        rayon::join(
            || -> Result<_> {
                let r = prob.read(&gaussian(y.len(), cand.cols.max(1), seed ^ 0xA11CE));
                prob.gain(&[], &[&r])
            },
            || -> Result<_> {
                let r = permuted.read(cand);
                permuted.gain(&[], &[&r])
            },
        )
    };
    let (zeros, (planted, (lens, perm))) = rayon::join(zeros_job, || rayon::join(planted_job, lens_perm_job));
    let (zeros, planted) = (zeros?, planted?);
    let ((lens_iv, lens_u), (perm_iv, perm_u)) = (lens?, perm?);

    for (c, u) in zeros {
        controls.push(c);
        unconverged += u;
    }
    for (a, b, u) in planted {
        controls.push(a);
        controls.push(b);
        unconverged += u;
    }
    controls.push(control("random_lens", Expect::Zero, None, &lens_iv));
    controls.push(control("label_permutation", Expect::Zero, None, &perm_iv));
    unconverged += lens_u + perm_u;

    let (gate_usable, mut verdict, mut reason) = conclude(&gain, &controls, unconverged);
    // Direct-description / key-fingerprint check. Only standalone: given a
    // seated panel, an honest candidate may fit alone and add nothing. A
    // fingerprint fits the lineage groups it was built on and does not
    // transfer: it cannot be admitted on held-out groups, and what it shows
    // there is less than half of what it shows in-sample.
    let train_fit_bits = prob.train_fit_bits(cand);
    let fingerprint_detected = seated.is_empty() && train_fit_bits >= DELTA_BITS && gain.lower < DELTA_BITS && gain.mean < PLANTED_RECOVERY * train_fit_bits;
    if fingerprint_detected {
        verdict = Verdict::NotAdmitted;
        reason = format!(
            "ERR_FINGERPRINT_KEY_DETECTED: fits its own lineage groups ({train_fit_bits:.3} bits in-sample) and does not transfer to held-out groups ({:.4} bits, interval [{:.4}, {:.4}])",
            gain.mean, gain.lower, gain.upper
        );
    }
    let report = AnchorReport {
        train_fit_bits: Some(train_fit_bits),
        fingerprint_detected,
        anchor: "outcome".into(),
        candidate: cand_name.into(),
        conditioned_on: seated.iter().map(|s| s.name.to_string()).collect(),
        gain,
        delta_bits: DELTA_BITS,
        controls,
        gate_usable,
        verdict,
        reason,
        unconverged_fits: unconverged,
        reported_only_controls: Vec::new(),
    };
    Ok(OutcomeAssay { report, reading: r_c, base_fit, with_c_fit })
}

/// Permutes labels across lineage groups when every group has one label (so
/// the cluster structure survives), otherwise across rows.
pub fn permute_labels(y: &[usize], group: &[usize], seed: u64) -> Vec<usize> {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut of: BTreeMap<usize, usize> = BTreeMap::new();
    let constant = y.iter().zip(group).all(|(c, g)| *of.entry(*g).or_insert(*c) == *c);
    if constant {
        let mut labels: Vec<usize> = of.values().copied().collect();
        labels.shuffle(&mut rng);
        let new: BTreeMap<usize, usize> = of.keys().copied().zip(labels).collect();
        group.iter().map(|g| new[g]).collect()
    } else {
        let mut out = y.to_vec();
        out.shuffle(&mut rng);
        out
    }
}

fn planted_sims(side: &IdentitySide, d: f64, seed: u64) -> Mat {
    let mut m = gaussian(side.query_item.len(), side.n_items, seed);
    side.query_item.iter().enumerate().for_each(|(i, j)| m.row_mut(i)[*j] += d);
    m
}

fn shuffled_truth(p: &Identity, seed: u64) -> Identity {
    let mut q = p.clone();
    q.query_item.shuffle(&mut ChaCha8Rng::seed_from_u64(seed));
    q
}

/// Assays `cand` against identity among the groups of the evaluation side,
/// conditional on `seated`; weights are fitted on the `fit` side.
pub fn assay_identity(
    fit: &IdentitySide,
    eval: &IdentitySide,
    seated: &[(&str, &Mat)],
    cand_name: &str,
    cand: &Mat,
    truth: PlantedTruth,
    seed: u64,
) -> Result<AnchorReport> {
    // The identity anchor reads instruments through row similarities. sin(3a) and the 45-degree
    // rotation are functions of the conditioning set, but their similarities are not functions of its
    // similarities, so this reader gains from them (tests a_nonlinear_function_... and a_rotation_...
    // in gate_fresh_world.rs; on v3 they read 0.05-0.57 bits for about thirty candidates). They are zero
    // controls for the outcome anchor only. Copy, negation, doubling and the two noises stay here.
    let (zeros, dropped): (Vec<(String, Mat)>, Vec<(String, Mat)>) =
        known_zero_blocks(cand, seated.first().map(|s| s.1), seed).into_iter().partition(|(name, _)| IDENTITY_KNOWN_ZEROS.contains(&name.as_str()));
    let lens = gaussian(cand.rows, cand.cols.max(8), seed ^ 0xA11CE);
    let mut mats: Vec<&Mat> = seated.iter().map(|s| s.1).collect();
    let p = mats.len();
    mats.push(cand);
    mats.extend(zeros.iter().map(|z| &z.1));
    mats.push(&lens);
    mats.extend(dropped.iter().map(|z| &z.1));
    let (mut f, mut e) = (fit.problem(&mats), eval.problem(&mats));
    let base: Vec<usize> = (0..p).collect();
    let with_c: Vec<usize> = (0..=p).collect();
    let mut unconverged = 0;
    let mut measure = |f: &Identity, e: &Identity, base: &[usize], joint: &[usize]| -> Result<Interval> {
        let (iv, u) = identity_gain_checked(f, e, base, joint)?;
        unconverged += u;
        Ok(iv)
    };
    let gain = measure(&f, &e, &base, &with_c)?;
    let mut controls = Vec::new();
    for (z, (name, _)) in zeros.iter().enumerate() {
        let mut joint = with_c.clone();
        joint.push(p + 1 + z);
        controls.push(control(name, Expect::Zero, None, &measure(&f, &e, &with_c, &joint)?));
    }
    let lens_ix = p + 1 + zeros.len();
    controls.push(control("random_lens", Expect::Zero, None, &measure(&f, &e, &[], &[lens_ix])?));
    let mut reported_only = Vec::new();
    for (z, (name, _)) in dropped.iter().enumerate() {
        let mut joint = with_c.clone();
        joint.push(lens_ix + 1 + z);
        // Not through `measure`: an unconverged fit here must not change the verdict either.
        reported_only.push(control(name, Expect::Zero, None, &identity_gain_checked(&f, &e, &with_c, &joint)?.0));
    }
    controls.push(control("label_permutation", Expect::Zero, None, &measure(&shuffled_truth(&f, seed ^ 0xBEEF), &shuffled_truth(&e, seed ^ 0xFEED), &[], &[p])?));
    for (label, d, t) in [("weak", PLANTED_WEAK_D, truth.weak_bits), ("strong", PLANTED_STRONG_D, truth.strong_bits)] {
        f.sims.push(planted_sims(fit, d, seed ^ d.to_bits()));
        e.sims.push(planted_sims(eval, d, seed ^ d.to_bits() ^ 1));
        let ix = f.sims.len() - 1;
        controls.push(control(&format!("planted:{label}:standalone_recovery"), Expect::Recovery, Some(t), &measure(&f, &e, &[], &[ix])?));
        let mut joint = base.clone();
        joint.push(ix);
        controls.push(control(&format!("planted:{label}:conditional"), Expect::Positive, None, &measure(&f, &e, &base, &joint)?));
    }
    let (gate_usable, verdict, reason) = conclude(&gain, &controls, unconverged);
    Ok(AnchorReport {
        train_fit_bits: None,
        fingerprint_detected: false,
        anchor: format!("identity among {} groups", eval.n_items),
        candidate: cand_name.into(),
        conditioned_on: seated.iter().map(|s| s.0.to_string()).collect(),
        gain,
        delta_bits: DELTA_BITS,
        controls,
        gate_usable,
        verdict,
        reason,
        unconverged_fits: unconverged,
        reported_only_controls: reported_only,
    })
}
