//! The sleep phase: Design-Select screen, then ledgered Eval-Certify
//! certification of the survivors, in the order the screen chose.

use crate::anchors::{IdentitySide, Outcome, interval};
use crate::candidates::Source;
use crate::cohort::Cohort;
use crate::gate::{AnchorReport, OutcomeAssay, PlantedTruth, Seated, Verdict, assay_identity, assay_outcome_reusing};
use crate::redundancy::{Redundancy, redundancy};
use autosense::contract::{DELTA_BITS, M_MAX, alpha_adj};
use autosense::error::{Code, Refusal, Result};
use autosense::ledger::{EntryKind, Ledger};
use autosense::split::Split;
use autosense_assay::boot::Interval;
use autosense_assay::identity;
use autosense_assay::mat::Mat;
use autosense_assay::stack::{Reading, StackOpts};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::json;

pub struct Cand {
    pub source: Source,
    pub reading: Mat,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScreenRow {
    pub name: String,
    pub sha256: String,
    /// `SELECTED`, `PRUNED_IN_DESIGN` or `REDUNDANT`.
    pub status: String,
    pub order: Option<usize>,
    pub outcome_lower: Option<f64>,
    pub identity_lower: Option<f64>,
    pub redundant_with: Option<Redundancy>,
}

fn classes(y: &[usize]) -> usize {
    y.iter().max().map_or(2, |m| m + 1).max(2)
}

/// Which eligible candidate the screen seats next. Eligibility is the same in
/// both: a Design-Select lower bound of at least delta given those seated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum ScreenOrder {
    /// The largest gain first.
    StrongestFirst,
    /// The smallest sufficient gain first. A strong panel hides the gate's
    /// weak planted control, after which no small gain can be certified; so
    /// small real gains are tested while the panel is still weak.
    WeakestFirst,
}

/// The next candidate among `(index, score)` pairs, or none if no score reaches delta.
/// Ties go to the earlier pair.
pub fn pick(scored: &[(usize, f64)], order: ScreenOrder) -> Option<usize> {
    let mut best: Option<(usize, f64)> = None;
    for &(i, score) in scored {
        let better = |b: f64| match order {
            ScreenOrder::StrongestFirst => score > b,
            ScreenOrder::WeakestFirst => score < b,
        };
        if score >= DELTA_BITS && best.is_none_or(|b| better(b.1)) {
            best = Some((i, score));
        }
    }
    best.map(|b| b.0)
}

/// Greedy forward selection on Design-Select, strongest first.
pub fn screen(c: &Cohort, seated: &[Cand], cands: &[Cand]) -> Result<Vec<ScreenRow>> {
    screen_ordered(c, seated, cands, ScreenOrder::StrongestFirst)
}

/// Forward selection on Design-Select. Models are fitted on
/// Design-Train. `seated` candidates are already in the panel and come first.
pub fn screen_ordered(c: &Cohort, seated: &[Cand], cands: &[Cand], order: ScreenOrder) -> Result<Vec<ScreenRow>> {
    let (dt, ds) = (c.rows(Split::DesignTrain), c.rows(Split::DesignSelect));
    let prob = Outcome::new(classes(&c.y), &c.y, &c.group, dt.clone(), ds.clone(), StackOpts::default());
    let all: Vec<&Cand> = seated.iter().chain(cands).collect();
    let readings: Vec<Vec<Reading>> = all.par_iter().map(|k| prob.read(&k.reading)).collect();
    let mats: Vec<&Mat> = all.iter().map(|k| &k.reading).collect();
    let (fit, eval) = (IdentitySide::leave_one_out(&dt, &c.item).clustered(&c.group).problem(&mats), IdentitySide::leave_one_out(&ds, &c.item).clustered(&c.group).problem(&mats));

    let mut selected: Vec<usize> = (0..seated.len()).collect();
    let mut rows: Vec<ScreenRow> = cands
        .iter()
        .map(|k| ScreenRow { name: k.source.name().into(), sha256: k.source.sha256(), status: "PRUNED_IN_DESIGN".into(), order: None, outcome_lower: None, identity_lower: None, redundant_with: None })
        .collect();
    let mut live: Vec<usize> = (seated.len()..all.len()).collect();
    // How many of `selected` each candidate has already been checked against
    // for redundancy, all found not REDUNDANT. A check is a fixed function of
    // the two readings, so it is not repeated in later rounds.
    let mut checked: Vec<usize> = vec![0; all.len()];
    loop {
        let base: Vec<&[Reading]> = selected.iter().map(|i| readings[*i].as_slice()).collect();
        // The round's base panel, fitted once for every candidate (outcome and identity).
        let (base_fit, base_id) = rayon::join(|| prob.fit(&base), || identity::panel_rows(&fit, &eval, &selected));
        let scored: Vec<(usize, Option<Redundancy>, f64, f64)> = live
            .par_iter()
            .map(|&i| -> Result<_> {
                for &s in &selected[checked[i]..] {
                    let r = redundancy(&all[i].reading, &all[s].reading, all[s].source.name(), &ds, &c.group, 17);
                    if r.verdict == "REDUNDANT" {
                        return Ok((i, Some(r), f64::NAN, f64::NAN));
                    }
                }
                let mut joint = base.clone();
                joint.push(&readings[i]);
                let (out, _) = prob.gain_between(&base_fit, &prob.fit(&joint))?;
                let mut with: Vec<usize> = selected.clone();
                with.push(i);
                let id_rows: Vec<f64> = identity::panel_rows(&fit, &eval, &with).iter().zip(&base_id).map(|(j, b)| j - b).collect();
                let id = interval(&id_rows, &eval.query_cluster)?;
                Ok((i, None, out.lower, id.lower))
            })
            .collect::<Result<Vec<_>>>()?;
        live.iter().for_each(|&i| checked[i] = selected.len());
        let mut eligible: Vec<(usize, f64)> = Vec::new();
        for (i, red, out, id) in scored {
            let row = &mut rows[i - seated.len()];
            if let Some(r) = red {
                row.status = "REDUNDANT".into();
                row.redundant_with = Some(r);
                live.retain(|l| *l != i);
                continue;
            }
            row.outcome_lower = Some(out);
            row.identity_lower = Some(id);
            eligible.push((i, out.max(id)));
        }
        let Some(i) = pick(&eligible, order) else { break };
        rows[i - seated.len()].status = "SELECTED".into();
        rows[i - seated.len()].order = Some(selected.len() - seated.len());
        selected.push(i);
        live.retain(|l| *l != i);
    }
    Ok(rows)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CertRow {
    pub name: String,
    pub sha256: String,
    pub track: String,
    pub signal_kind: String,
    pub shot: u64,
    pub outcome: AnchorReport,
    pub identity: AnchorReport,
    pub redundancy: Vec<Redundancy>,
    /// `ADMITTED`, `NOT_ADMITTED`, `CONTROL_FAILED` or `UNDERPOWERED`.
    pub verdict: Verdict,
    pub admitted_on: Vec<String>,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sufficiency {
    pub split: String,
    pub panel: Vec<String>,
    pub eval_entropy_bits: f64,
    pub log_loss_bits: Interval,
    /// `eval_entropy_bits - log_loss_bits.upper`, floored at zero.
    pub certified_bits: f64,
    pub identity_entropy_bits: f64,
    pub identity_bits: Interval,
    pub unconverged_fits: usize,
}

pub struct Truths {
    pub outcome: PlantedTruth,
    pub identity: PlantedTruth,
    /// Number of alternatives the identity truth was computed for.
    pub identity_alternatives: usize,
}

/// The admission decision for one candidate, from its redundancy checks against the seated instruments and its
/// two anchor verdicts (each computed conditional on every seated instrument).
///
/// REDUNDANT with any seated instrument refuses. An UNRESOLVED check (the interval on the correlation reaches
/// rho_max, or a statistic could not be computed) no longer refuses a candidate admitted on an anchor: that
/// anchor's gain is certified conditional on the seated instruments, which already shows the candidate carries
/// information they do not (D26 on #3, 2026-12-13: v4 arm3a seated `doctest`, zero on 97% of rows; its
/// pair-similarity reading was constant in most bootstrap draws, every later interval was [0, 1], and every later
/// candidate was refused whatever its conditional gain). Without an admitted anchor it still reads UNDERPOWERED.
pub fn decide(reds: &[Redundancy], admitted_on: &[String], out: (Verdict, &str), id: (Verdict, &str)) -> (Verdict, String) {
    let unresolved = reds.iter().filter(|r| r.verdict == "UNRESOLVED").map(|r| r.against.as_str()).collect::<Vec<_>>();
    if let Some(r) = reds.iter().find(|r| r.verdict == "REDUNDANT") {
        (Verdict::NotAdmitted, format!("REDUNDANT with {}{}", r.against, if r.monotone_twin { " (REDUNDANT_MONOTONE_TWIN)" } else { "" }))
    } else if !admitted_on.is_empty() {
        let note = if unresolved.is_empty() { String::new() } else { format!("; redundancy UNRESOLVED against {}, gain conditional on it certified (D26)", unresolved.join(", ")) };
        (Verdict::Admitted, format!("admitted on: {}{note}", admitted_on.join("; ")))
    } else if !unresolved.is_empty() {
        (Verdict::Underpowered, "redundancy interval spans rho_max".to_string())
    } else if out.0 == Verdict::NotAdmitted && id.0 == Verdict::NotAdmitted {
        (Verdict::NotAdmitted, format!("outcome: {}; identity: {}", out.1, id.1))
    } else if out.0 == Verdict::ControlFailed || id.0 == Verdict::ControlFailed {
        (Verdict::ControlFailed, format!("outcome: {}; identity: {}", out.1, id.1))
    } else {
        (Verdict::Underpowered, format!("outcome: {}; identity: {}", out.1, id.1))
    }
}

/// Certifies `order` (indices into `cands`) on Eval-Certify, one ledger shot
/// each, conditional on `seated` and on every candidate admitted before it.
/// Each result is appended to the ledger before the next test starts.
pub fn certify(c: &Cohort, ledger: &Ledger, seated: &[Cand], cands: &[Cand], order: &[usize], truths: &Truths) -> Result<(Vec<CertRow>, Vec<usize>)> {
    certify_with_readings(c, ledger, seated, cands, order, truths).map(|(rows, admitted, _)| (rows, admitted))
}

/// [`certify`], also returning the stage-one readings of the final panel (seated, then admitted, in order),
/// computed through the same problem [`sufficiency_problem`] builds for Design-Train + Design-Select on Eval-Certify.
pub fn certify_with_readings(c: &Cohort, ledger: &Ledger, seated: &[Cand], cands: &[Cand], order: &[usize], truths: &Truths) -> Result<(Vec<CertRow>, Vec<usize>, Vec<Vec<Reading>>)> {
    let (dt, ds, ec) = (c.rows(Split::DesignTrain), c.rows(Split::DesignSelect), c.rows(Split::EvalCertify));
    let train: Vec<usize> = dt.iter().chain(&ds).copied().collect();
    let prob = Outcome::new(classes(&c.y), &c.y, &c.group, train, ec.clone(), StackOpts::default());
    let (fit, eval) = (IdentitySide::leave_one_out(&ds, &c.item).clustered(&c.group), IdentitySide::leave_one_out(&ec, &c.item).clustered(&c.group));
    if eval.n_items != truths.identity_alternatives {
        return Err(Refusal::new(
            Code::ErrValidation,
            format!("identity planted truth is for {} alternatives; Eval-Certify has {}", truths.identity_alternatives, eval.n_items),
            "run scripts/planted_truth.py for the right number of alternatives",
        ));
    }
    let mut panel: Vec<(&Cand, Vec<Reading>)> = seated.par_iter().map(|k| (k, prob.read(&k.reading))).collect();
    let mut rows = Vec::new();
    let mut admitted = Vec::new();
    // The seated panel's stage-two fit, carried from shot to shot: it changes only when a candidate is
    // admitted, and then it is that shot's fit of the panel with the candidate.
    let mut base_fit = None;
    for &i in order {
        let k = &cands[i];
        let shot = ledger.reserve_eval_shot(k.source.name())?.payload["shot"].as_u64().expect("a reserved shot carries its number");
        let seated_out: Vec<Seated> = panel.iter().map(|(p, r)| Seated { name: p.source.name(), raw: &p.reading, readings: r }).collect();
        let seated_id: Vec<(&str, &Mat)> = panel.iter().map(|(p, _)| (p.source.name(), &p.reading)).collect();
        // The outcome anchor, the identity anchor and the redundancy checks share no state; they run side by side.
        let held_in = base_fit.take();
        let (outcome, (id, reds)) = rayon::join(
            || assay_outcome_reusing(&prob, &c.y, &c.group, &seated_out, k.source.name(), &k.reading, truths.outcome, 1000 + shot, held_in),
            || {
                rayon::join(
                    || assay_identity(&fit, &eval, &seated_id, k.source.name(), &k.reading, truths.identity, 2000 + shot),
                    || panel.par_iter().map(|(p, _)| redundancy(&k.reading, &p.reading, p.source.name(), &ds, &c.group, 17)).collect::<Vec<Redundancy>>(),
                )
            },
        );
        let (outcome, id) = (outcome?, id?);
        let OutcomeAssay { report: out, reading: r_c, base_fit: held, with_c_fit } = outcome;
        let admitted_on: Vec<String> = [&out, &id].iter().filter(|r| r.verdict == Verdict::Admitted).map(|r| r.anchor.clone()).collect();
        let (verdict, reason) = decide(&reds, &admitted_on, (out.verdict, &out.reason), (id.verdict, &id.reason));
        let row = CertRow {
            name: k.source.name().into(),
            sha256: k.source.sha256(),
            track: k.source.track().into(),
            signal_kind: k.source.signal_kind().into(),
            shot,
            outcome: out,
            identity: id,
            redundancy: reds,
            verdict,
            admitted_on,
            reason,
        };
        ledger.append(EntryKind::EvalCertifyResult, &row.name, json!({ "m_max": M_MAX, "alpha_adj": alpha_adj(), "result": row }))?;
        if verdict == Verdict::Admitted {
            panel.push((k, r_c));
            admitted.push(i);
            base_fit = Some(with_c_fit);
        } else {
            base_fit = Some(held);
        }
        rows.push(row);
    }
    Ok((rows, admitted, panel.into_iter().map(|(_, r)| r).collect()))
}

/// What the panel carries on the rows of `eval_split`, models fitted on
/// `train_splits`; identity weights fitted on `fit_split`.
pub fn sufficiency(c: &Cohort, panel: &[&Cand], train_splits: &[Split], fit_split: Split, eval_split: Split) -> Result<Sufficiency> {
    let prob = sufficiency_problem(c, train_splits, eval_split);
    let readings: Vec<Vec<Reading>> = panel.par_iter().map(|k| prob.read(&k.reading)).collect();
    sufficiency_with(c, panel, &readings.iter().map(Vec::as_slice).collect::<Vec<_>>(), train_splits, fit_split, eval_split)
}

/// The outcome problem [`sufficiency`] reads instruments through: fitted on `train_splits`, scored on `eval_split`.
/// Its stage-one readings of an instrument can be computed once and passed to [`sufficiency_with`] for any panel.
pub fn sufficiency_problem(c: &Cohort, train_splits: &[Split], eval_split: Split) -> Outcome {
    let train: Vec<usize> = train_splits.iter().flat_map(|s| c.rows(*s)).collect();
    Outcome::new(classes(&c.y), &c.y, &c.group, train, c.rows(eval_split), StackOpts::default())
}

/// [`sufficiency`] from readings already computed through [`sufficiency_problem`] (one per panel instrument, in
/// panel order): the same numbers, without reading any instrument again.
pub fn sufficiency_with(c: &Cohort, panel: &[&Cand], joint: &[&[Reading]], train_splits: &[Split], fit_split: Split, eval_split: Split) -> Result<Sufficiency> {
    assert_eq!(panel.len(), joint.len(), "one reading per panel instrument");
    let prob = sufficiency_problem(c, train_splits, eval_split);
    let ev = c.rows(eval_split);
    let joint: Vec<&[Reading]> = joint.to_vec();
    let h = prob.eval_entropy();
    let (loss, unconverged) = if joint.is_empty() {
        // An empty panel predicts with the training prior.
        let g = autosense_assay::stack::gain_rows(
            &autosense_assay::stack::Task { classes: prob.classes, y_train: &prob.y_train, g_train: &prob.g_train, y_eval: &prob.y_eval },
            &[],
            &[],
            &prob.opts,
        );
        (interval(&g.base_log2.iter().map(|v| -v).collect::<Vec<_>>(), &prob.g_eval)?, 0)
    } else {
        prob.log_loss(&joint)?
    };
    let mats: Vec<&Mat> = panel.iter().map(|k| &k.reading).collect();
    let (fit, eval) = (IdentitySide::leave_one_out(&c.rows(fit_split), &c.item).clustered(&c.group).problem(&mats), IdentitySide::leave_one_out(&ev, &c.item).clustered(&c.group).problem(&mats));
    let which: Vec<usize> = (0..mats.len()).collect();
    let id = interval(&identity::panel_rows(&fit, &eval, &which), &eval.query_cluster)?;
    Ok(Sufficiency {
        split: eval_split.as_str().into(),
        panel: panel.iter().map(|k| k.source.name().to_string()).collect(),
        eval_entropy_bits: h,
        certified_bits: (h - loss.upper).max(0.0),
        log_loss_bits: loss,
        identity_entropy_bits: (eval.n_items as f64).log2(),
        identity_bits: id,
        unconverged_fits: unconverged,
    })
}
