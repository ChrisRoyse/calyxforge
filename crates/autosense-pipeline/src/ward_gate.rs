//! The two-tier runtime gate for one panel: fit, calibrate, decide.
//!
//! Fitting reads Design-Train (exemplars for matched vectors) and Design-Select (known-good
//! and known-bad scores for calibration) and nothing else.
//!
//! Policy, stated because it is a choice:
//! * A slot is required when Calyx calls it load-bearing for the label: its
//!   bits about the outcome reach 0.05. A sense admitted only on the identity
//!   anchor says nothing about whether a label is right and is not required.
//!   A slot's bits are the larger of what it certifies alone and what the
//!   panel loses without it, both measured on Design-Select.
//! * Known-bad pairs are a Design-Select record with each wrong label. A
//!   slot is calibrated on the wrong labels it can tell from the true one.
//!   A sense that reads only part of the label cannot reject the rest, and
//!   asking it to would leave no usable threshold.
//! * A claim is served only when every wrong label it could be hiding is
//!   separable from it by at least one required slot. A claim with an
//!   uncovered alternative gets a typed refusal: the guard would wave that
//!   mistake through. If no claim at all is coverable the guard is refused
//!   outright.
//! * All required slots must pass (`AllRequired`). Beside it, `evaluate` reports k-of-m for every k
//!   (at least k of the m required slots pass; D27 on #3), as a reading only: nothing is served by it.

use crate::cohort::Cohort;
use crate::runtime_gate::{FormalIndex, FormalRefusal, SlotModel, uncovered_for, uncovered_pairs};
use crate::sleep::{Cand, sufficiency_problem, sufficiency_with};
use autosense_assay::stack::Reading;
use rayon::prelude::*;
use autosense::error::{Code, Refusal, Result};
use autosense::split::Split;
use autosense_ward::{GuardProfile, SlotScores, calibrate_profile, check, cosine, load_bearing, slot_table};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

pub struct WardGate {
    pub profile: GuardProfile,
    /// `(panel index, model)` of each required slot.
    pub slots: Vec<(usize, SlotModel)>,
    pub formal: FormalIndex,
    /// `uncovered[l]`: the true labels no required slot can tell from a claim of `l`.
    pub uncovered: Vec<Vec<usize>>,
    pub report: Value,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Decision {
    Served,
    FormalRefused(FormalRefusal),
    /// The claim could be hiding these true labels and no slot would notice.
    ClaimUncovered(Vec<usize>),
    WardRefused(Vec<u16>),
}

fn refuse(message: String) -> Refusal {
    Refusal::new(Code::ErrGuardRefused, message, "no answer is served through this panel; invent senses that carry the label, then recalibrate")
}

fn classes(c: &Cohort) -> usize {
    c.y.iter().max().map_or(2, |m| m + 1).max(2)
}

impl WardGate {
    /// `c` must hold Design-Train and Design-Select; rows of other splits are not read here.
    pub fn fit(c: &Cohort, cands: &[Cand], dataset: &str) -> Result<Self> {
        let k = classes(c);
        let all: Vec<&Cand> = cands.iter().collect();
        let train = [Split::DesignTrain];
        // Each instrument is read once; every panel below (the full one, each alone, each left out) is a
        // stage-two fit over those readings, so the figures are those of calling `sufficiency` on each panel.
        let prob = sufficiency_problem(c, &train, Split::DesignSelect);
        let readings: Vec<Vec<Reading>> = all.par_iter().map(|k| prob.read(&k.reading)).collect();
        let bits_of = |which: &[usize]| -> Result<f64> {
            Ok(if which.is_empty() {
                0.0
            } else {
                let panel: Vec<&Cand> = which.iter().map(|i| all[*i]).collect();
                let joint: Vec<&[Reading]> = which.iter().map(|i| readings[*i].as_slice()).collect();
                sufficiency_with(c, &panel, &joint, &train, Split::DesignTrain, Split::DesignSelect)?.certified_bits
            })
        };
        let n = cands.len();
        let full_ix: Vec<usize> = (0..n).collect();
        let (full, per_slot) = rayon::join(
            || bits_of(&full_ix),
            || {
                (0..n)
                    .into_par_iter()
                    .map(|i| -> Result<(f64, f64)> {
                        let without: Vec<usize> = (0..n).filter(|j| *j != i).collect();
                        let (alone, rest) = rayon::join(|| bits_of(&[i]), || bits_of(&without));
                        Ok((alone?, rest?))
                    })
                    .collect::<Result<Vec<_>>>()
            },
        );
        let (full, per_slot) = (full?, per_slot?);
        let mut bits = Vec::new();
        for (i, (alone, rest)) in per_slot.into_iter().enumerate() {
            let drop = full - rest;
            bits.push((i as u16, alone.max(drop) as f32, alone, drop));
        }
        let required = load_bearing(&bits.iter().map(|b| (b.0, b.1)).collect::<Vec<_>>(), "outcome").map_err(refuse)?;
        let fit_rows = c.rows(Split::DesignTrain);
        let slots: Vec<(usize, SlotModel)> =
            required.iter().map(|s| (*s as usize, SlotModel::fit(cands[*s as usize].source.name(), &cands[*s as usize].reading, &fit_rows, &c.y, k))).collect();
        let bits_json: Vec<Value> = bits
            .iter()
            .map(|b| json!({ "slot": b.0, "name": cands[b.0 as usize].source.name(), "bits_alone": b.2, "bits_lost_without": b.3, "load_bearing": required.contains(&b.0) }))
            .collect();
        let uuid = {
            let mut h = Sha256::new();
            h.update(dataset.as_bytes());
            cands.iter().for_each(|k| h.update(k.source.sha256().as_bytes()));
            let x = hex::encode(h.finalize());
            format!("{}-{}-{}-{}-{}", &x[0..8], &x[8..12], &x[12..16], &x[16..20], &x[20..32])
        };
        let models: Vec<&SlotModel> = slots.iter().map(|s| &s.1).collect();
        let uncovered: Vec<Vec<usize>> = (0..k).map(|l| uncovered_for(&models, k, l)).collect();
        if !slots.is_empty() && uncovered.iter().all(|u| !u.is_empty()) {
            return Err(refuse(format!("no claim is coverable: no load-bearing slot separates these (true, claimed) label pairs: {:?}; slot bits: {}", uncovered_pairs(&models, k), json!(bits_json))));
        }
        let cal_rows = c.rows(Split::DesignSelect);
        let scores: Vec<SlotScores> = slots
            .iter()
            .map(|(i, m)| {
                let (mut good, mut bad) = (Vec::new(), Vec::new());
                for &r in &cal_rows {
                    let produced = m.produced(cands[*i].reading.row(r));
                    for l in 0..k {
                        if l == c.y[r] {
                            good.push(cosine(&produced, &m.matched(l, &produced)));
                        } else if m.separable[c.y[r]][l] {
                            bad.push(cosine(&produced, &m.matched(l, &produced)));
                        }
                    }
                }
                SlotScores { slot: *i as u16, good, bad }
            })
            .collect();
        let counts: Vec<(u16, usize, usize)> = scores.iter().map(|s| (s.slot, s.good.len(), s.bad.len())).collect();
        // With no load-bearing slot this is Calyx's refusal of an inert profile.
        let profile = calibrate_profile(&uuid, dataset, 1, scores, 0).map_err(|e| refuse(format!("{e}; slot bits: {}", json!(bits_json))))?;
        let table: Vec<Value> = slot_table(&profile)
            .into_iter()
            .map(|(s, tau, far, frr)| {
                let n = counts.iter().find(|c| c.0 == s).expect("calibrated slot");
                json!({ "slot": s, "name": cands[s as usize].source.name(), "tau": tau, "calibration_far": far, "calibration_frr": frr, "known_good": n.1, "known_bad": n.2 })
            })
            .collect();
        let report = json!({ "guard_id": uuid, "policy": "AllRequired", "target_far": autosense_ward::TARGET_FAR, "alpha": autosense_ward::ALPHA,
            "calibrated_on": "design-select", "matched_vectors_from": "design-train, nearest exemplar with the claimed label", "slot_bits": bits_json, "slots": table,
            "servable_claims": (0..k).filter(|l| uncovered[*l].is_empty()).collect::<Vec<_>>(),
            "uncovered_claims": (0..k).filter(|l| !uncovered[*l].is_empty()).map(|l| json!({ "claimed": l, "could_hide_true": uncovered[l] })).collect::<Vec<_>>() });
        Ok(Self { profile, slots, formal: FormalIndex::build(&c.atoms, k), uncovered, report })
    }

    /// Tier 2 alone: the slots that reject `label` for row `row`, empty if it passes.
    pub fn ward(&self, cands: &[Cand], row: usize, label: usize) -> Result<Vec<u16>> {
        let produced: Vec<(u16, Vec<f32>)> = self.slots.iter().map(|(i, m)| (*i as u16, m.produced(cands[*i].reading.row(row)))).collect();
        let matched = self.slots.iter().zip(&produced).map(|((i, m), p)| (*i as u16, m.matched(label, &p.1))).collect();
        let v = check(&self.profile, produced, matched).map_err(refuse)?;
        Ok(v.per_slot.iter().filter(|s| !s.pass).map(|s| s.slot.0).collect())
    }

    /// Both tiers, formal first.
    pub fn decide(&self, c: &Cohort, cands: &[Cand], row: usize, label: Option<usize>) -> Result<Decision> {
        let senses: Vec<_> = self.slots.iter().map(|(i, _)| &cands[*i].source).collect();
        if let Err(e) = self.formal.check(&c.atoms[row], label, &senses) {
            return Ok(Decision::FormalRefused(e));
        }
        let label = label.expect("formal tier requires a label");
        if !self.uncovered[label].is_empty() {
            return Ok(Decision::ClaimUncovered(self.uncovered[label].clone()));
        }
        let failing = self.ward(cands, row, label)?;
        Ok(if failing.is_empty() { Decision::Served } else { Decision::WardRefused(failing) })
    }

    /// Scores a set of answers (`None` is "no answer") on `rows`, and sweeps
    /// every wrong label of every row for the guard's own error rates.
    pub fn evaluate(&self, c: &Cohort, cands: &[Cand], rows: &[usize], answers: &[Option<usize>]) -> Result<Value> {
        let k = classes(c);
        let (mut served, mut served_right, mut formal, mut ward, mut right, mut uncovered) = (0usize, 0usize, 0usize, 0usize, 0usize, 0usize);
        let (mut wrong_total, mut wrong_accepted, mut true_rejected) = (0usize, 0usize, 0usize);
        let mut refused_right = 0usize;
        let m = self.slots.len();
        // Indexed by the number of failing slots (0..=m): answers that reach tier 2, right ones among them,
        // and the two sweeps. k-of-m passes when at most m - k slots fail.
        let (mut kd_ans, mut kd_right, mut kd_wrong_acc, mut kd_true_rej) = (vec![0usize; m + 1], vec![0usize; m + 1], vec![0usize; m + 1], vec![0usize; m + 1]);
        for (&r, a) in rows.iter().zip(answers) {
            let is_right = *a == Some(c.y[r]);
            right += usize::from(is_right);
            let decision = self.decide(c, cands, r, *a)?;
            if let (Decision::Served | Decision::WardRefused(_), Some(l)) = (&decision, a) {
                let f = self.ward(cands, r, *l)?.len();
                kd_ans[f] += 1;
                kd_right[f] += usize::from(is_right);
            }
            match decision {
                Decision::Served => {
                    served += 1;
                    served_right += usize::from(is_right);
                }
                Decision::FormalRefused(_) => {
                    formal += 1;
                    refused_right += usize::from(is_right);
                }
                Decision::ClaimUncovered(_) => {
                    uncovered += 1;
                    refused_right += usize::from(is_right);
                }
                Decision::WardRefused(_) => {
                    ward += 1;
                    refused_right += usize::from(is_right);
                }
            }
            for l in 0..k {
                let covered = self.uncovered[l].is_empty();
                let f = if covered { self.ward(cands, r, l)?.len() } else { m + 1 };
                let pass = covered && f == 0;
                if l == c.y[r] {
                    true_rejected += usize::from(!pass);
                    if f <= m {
                        kd_true_rej[f] += 1;
                    }
                } else {
                    wrong_total += 1;
                    wrong_accepted += usize::from(pass);
                    if f <= m {
                        kd_wrong_acc[f] += 1;
                    }
                }
            }
        }
        let n = rows.len().max(1) as f64;
        let upto = |v: &[usize], max_fail: usize| v[..=max_fail].iter().sum::<usize>();
        let k_of_m: Vec<Value> = (1..=m)
            .map(|kk| {
                let mf = m - kk;
                let (s, sr) = (upto(&kd_ans, mf), upto(&kd_right, mf));
                let tr_pass = upto(&kd_true_rej, mf);
                json!({ "k": kk, "m": m, "served": s, "served_right": sr, "served_share": s as f64 / n,
                        "accuracy_among_served": if s > 0 { Some(sr as f64 / s as f64) } else { None },
                        "false_accept_rate": upto(&kd_wrong_acc, mf) as f64 / wrong_total.max(1) as f64,
                        "false_reject_rate": 1.0 - tr_pass as f64 / n })
            })
            .collect();
        // k = m is AllRequired: its row must reproduce the AllRequired counts exactly.
        if m > 0 && (upto(&kd_ans, 0) != served || upto(&kd_right, 0) != served_right || upto(&kd_wrong_acc, 0) != wrong_accepted || rows.len() - upto(&kd_true_rej, 0) != true_rejected) {
            return Err(Refusal::new(Code::ErrValidation, "k-of-m at k = m disagrees with AllRequired", "the k-of-m bookkeeping is wrong; fix it before reading either"));
        }
        Ok(json!({
            "k_of_m_reported_beside": k_of_m,
            "rows": rows.len(),
            "answers_right_before_gate": right,
            "served": served, "served_right": served_right, "served_wrong": served - served_right,
            "refused_by_formal": formal, "refused_as_uncovered_claim": uncovered, "refused_by_ward": ward, "refused_although_right": refused_right,
            "served_share": served as f64 / n,
            "accuracy_among_served": if served > 0 { Some(served_right as f64 / served as f64) } else { None },
            "wrong_label_sweep": { "pairs": wrong_total, "accepted": wrong_accepted, "false_accept_rate": wrong_accepted as f64 / wrong_total.max(1) as f64 },
            "true_label_sweep": { "rows": rows.len(), "rejected": true_rejected, "false_reject_rate": true_rejected as f64 / n },
        }))
    }
}

impl WardGate {
    /// Shows the two tiers failing on opposite inputs, on `rows` (a design
    /// split). Tampered records are re-read by the senses, which is possible
    /// for expression senses only; with any other kind the tamper rows are
    /// reported as not run.
    pub fn probe(&self, c: &Cohort, cands: &[Cand], rows: &[usize]) -> Result<Value> {
        use crate::candidates::Source;
        let k = classes(c);
        let senses: Vec<_> = self.slots.iter().map(|(i, _)| &cands[*i].source).collect();
        let all_dsl = senses.iter().all(|s| matches!(s, Source::Dsl { .. }));
        let reread = |atom: &crate::cohort::Atom, label: usize| -> Result<bool> {
            let (mut produced, mut matched) = (Vec::new(), Vec::new());
            for (i, m) in &self.slots {
                if let Source::Dsl { spec } = &cands[*i].source {
                    let r = spec.reading(std::slice::from_ref(atom));
                    let p = m.produced(r.row(0));
                    matched.push((*i as u16, m.matched(label, &p)));
                    produced.push((*i as u16, p));
                }
            }
            Ok(self.uncovered[label].is_empty() && check(&self.profile, produced, matched).map_err(refuse)?.overall_pass)
        };
        let mut t = std::collections::BTreeMap::<&str, [usize; 4]>::new(); // [cases, formal pass, ward pass, served]
        let mut tally = |name: &'static str, formal: bool, ward: bool| {
            let e = t.entry(name).or_insert([0; 4]);
            e[0] += 1;
            e[1] += usize::from(formal);
            e[2] += usize::from(ward);
            e[3] += usize::from(formal && ward);
        };
        for &r in rows {
            let a = &c.atoms[r];
            let y = c.y[r];
            let formal = |atom: &crate::cohort::Atom, l: Option<usize>| self.formal.check(atom, l, &senses).is_ok();
            let ward = |l: usize| -> Result<bool> { Ok(self.uncovered[l].is_empty() && self.ward(cands, r, l)?.is_empty()) };
            tally("1 honest record, true label", formal(a, Some(y)), ward(y)?);
            let wrong = (y + 1 + r % (k - 1)) % k;
            tally("2 honest record, wrong label", formal(a, Some(wrong)), ward(wrong)?);
            if all_dsl {
                // Same id, bytes changed where no sense looks: trailing space in the text.
                let mut edited = a.clone();
                edited.text.push(' ');
                tally("3 edited bytes, true label", formal(&edited, Some(y)), reread(&edited, y)?);
                // A record the corpus never held, readings intact.
                let mut foreign = a.clone();
                foreign.id = format!("{}-not-in-corpus", a.id);
                tally("4 unknown id, true label", formal(&foreign, Some(y)), reread(&foreign, y)?);
                let mut broken = a.clone();
                broken.table[7] = f64::NAN;
                tally("5 non-finite field, true label", formal(&broken, Some(y)), reread(&broken, y)?);
            }
            tally("6 honest record, label outside the label set", formal(a, Some(k + 3)), false);
        }
        Ok(json!({
            "rows": rows.len(),
            "tamper_cases_run": all_dsl,
            "cases": t.iter().map(|(name, v)| json!({ "case": name, "n": v[0], "formal_pass": v[1], "ward_pass": v[2], "served": v[3] })).collect::<Vec<_>>(),
            "note": "case 6 never reaches Ward: there is no matched vector for a label outside the set",
        }))
    }
}
