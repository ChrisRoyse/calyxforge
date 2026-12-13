//! Module 6: the single-use sealed evaluation of every arm.
//!
//! Order of events, which is the point of the design:
//! 1. every panel arm is loaded and checked on the non-sealed splits, so an
//!    arm that cannot be evaluated is found BEFORE the seal is spent;
//! 2. `sealed::open_sealed` commits the CONSUMED flag and its ledger entry,
//!    and only then returns the sealed atom ids;
//! 3. panel arms are scored with models fitted on the three non-sealed
//!    splits; Arm 1's command is run on the sealed shadows (no labels);
//! 4. one verdict is written, with a Merkle root over the per-arm results.

use crate::anchors::{Outcome, interval};
use crate::candidates::Source;
use crate::cohort::Cohort;
use crate::sleep::{Cand, Sufficiency};
use autosense::error::{Code, Refusal, Result};
use autosense::split::Split;
use autosense::train_gate::{GateInput, train_gate_bounded};
use autosense_assay::boot::Interval;
use autosense_assay::stack::{Reading, StackOpts, Task, posteriors};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub struct PanelArm {
    pub name: String,
    /// A panel file written by assay-sleep, or a directory of instruments.
    pub path: PathBuf,
    /// Instruments certified as senses. A directory of frozen instruments
    /// that was never admitted counts zero.
    pub admitted: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ArmResult {
    pub arm: String,
    pub panel: Vec<String>,
    pub panel_sha256: Vec<String>,
    pub admitted_senses: usize,
    pub rows: usize,
    /// Share of rows for which the arm gives an answer at all.
    pub coverage: f64,
    /// Accuracy over all rows; an unanswered row is wrong.
    pub accuracy: Option<Interval>,
    /// Expected calibration error over answered rows, ten equal-width bins.
    pub ece: Option<f64>,
    pub sufficiency: Option<Sufficiency>,
    /// The training gate's decision on this arm's sealed certificate.
    pub gate: Value,
    /// Whether the two-tier gate would let this arm's predictor serve.
    pub served: bool,
    /// The decision anchor Y_bin, read off the same predictor: "is the label
    /// the positive class or not". `None` only for records written before this
    /// field existed: they are written back without it, so their bytes, and
    /// with them the sealed Merkle root, stay what they were.
    #[serde(default, deserialize_with = "present", skip_serializing_if = "Option::is_none")]
    pub binary: Option<Value>,
    /// The two-tier runtime gate's results for this arm's answers, or why there is none.
    #[serde(default)]
    pub runtime_gate: Value,
    /// The same two-tier gate on the decision anchor Y_bin (PRD 5.3): the claim
    /// guarded is "passes" or "does not pass". Absent on records written before
    /// this field existed, and written back without it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decision_gate: Option<Value>,
    /// The partial-sufficiency tier (D22) on Y_bin: the certified threshold applied to
    /// this split, with the Ward guard on served answers only. Absent where no tier was calibrated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selective: Option<Value>,
    pub notes: Vec<String>,
}

/// A key that is present, even as null, is `Some`.
fn present<'de, D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Option<Value>, D::Error> {
    Value::deserialize(d).map(Some)
}

/// An arm's result together with what the runtime gate needs to judge its answers.
pub struct Scored {
    pub result: ArmResult,
    pub cands: Vec<Cand>,
    /// The arm's answer for each row of the evaluated split, in row order.
    pub predictions: Vec<usize>,
    /// The arm's decision-anchor answer per row (1 = positive class), when the cohort names one.
    pub decisions: Option<Vec<usize>>,
}

thread_local! {
    /// Set by the caller from the cohort manifest before scoring.
    pub static BINARY_POSITIVE: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

impl ArmResult {
    fn binary_from(&mut self, post: &[f64], classes: usize, y: &[usize], groups: &[usize]) {
        if let Some(k) = BINARY_POSITIVE.with(|b| b.get()).filter(|k| *k < classes) {
            self.binary = Some(binary_readout(post, classes, y, groups, k).unwrap_or_else(|e| json!({ "refusal": e })));
        }
    }
}

pub fn load_arm(arm: &PanelArm) -> Result<(Vec<Source>, PathBuf)> {
    let read = |p: &Path| -> Result<Value> {
        serde_json::from_slice(&std::fs::read(p).map_err(|e| Refusal::new(Code::ErrIo, format!("{}: {e}", p.display()), "check the arm's path"))?)
            .map_err(|e| Refusal::new(Code::ErrValidation, format!("{}: {e}", p.display()), "fix the arm's file"))
    };
    let parse = |v: Value| -> Result<Source> { serde_json::from_value(v).map_err(|e| Refusal::new(Code::ErrValidation, e.to_string(), "fix the arm's file")) };
    if arm.path.is_dir() {
        let mut files: Vec<PathBuf> = std::fs::read_dir(&arm.path)
            .map_err(|e| Refusal::new(Code::ErrIo, e.to_string(), "check the arm's path"))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "json"))
            .collect();
        files.sort();
        Ok((files.iter().map(|f| parse(read(f)?["source"].clone())).collect::<Result<_>>()?, arm.path.clone()))
    } else {
        let v = read(&arm.path)?;
        let list = v["panel"].as_array().cloned().unwrap_or_default();
        Ok((list.into_iter().map(parse).collect::<Result<_>>()?, arm.path.parent().unwrap_or(Path::new(".")).to_path_buf()))
    }
}

pub fn ece(confidence: &[f64], correct: &[bool]) -> Option<f64> {
    if confidence.is_empty() {
        return None;
    }
    let mut bins = vec![(0.0f64, 0.0f64, 0usize); 10];
    for (c, ok) in confidence.iter().zip(correct) {
        let b = ((c * 10.0) as usize).min(9);
        bins[b].0 += c;
        bins[b].1 += f64::from(u8::from(*ok));
        bins[b].2 += 1;
    }
    let n = confidence.len() as f64;
    Some(bins.iter().filter(|b| b.2 > 0).map(|b| (b.0 - b.1).abs() / n).sum())
}

/// Scores one panel arm on `eval_split`, models fitted on `train_splits`.
/// The cohort's positive class for the binary decision anchor, if its manifest names one.
pub fn binary_positive_class(data: &Path) -> Option<usize> {
    let v: Value = serde_json::from_slice(&std::fs::read(data.join("manifest.json")).ok()?).ok()?;
    v["y_bin_positive_class"].as_u64().map(|k| k as usize)
}

fn h2(p: f64) -> f64 {
    if p <= 0.0 || p >= 1.0 { 0.0 } else { -(p * p.log2() + (1.0 - p) * (1.0 - p).log2()) }
}

/// Binary readout of class posteriors: P(positive) against "label is positive".
pub fn binary_readout(post: &[f64], classes: usize, y: &[usize], groups: &[usize], positive: usize) -> Result<Value> {
    let n = y.len();
    let (mut hits, mut loss, mut conf, mut ok) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for i in 0..n {
        let p = post[i * classes + positive].clamp(1e-12, 1.0 - 1e-12);
        let truth = y[i] == positive;
        let said = p >= 0.5;
        hits.push(f64::from(u8::from(said == truth)));
        loss.push(-(if truth { p } else { 1.0 - p }).log2());
        conf.push(if said { p } else { 1.0 - p });
        ok.push(said == truth);
    }
    let share = y.iter().filter(|v| **v == positive).count() as f64 / n.max(1) as f64;
    let entropy = h2(share);
    let (acc, ll) = (interval(&hits, groups)?, interval(&loss, groups)?);
    let certified = (entropy - ll.upper).max(0.0);
    // Fano for two classes: h2(Pe) >= H(Y|Phi); Hellman-Raviv: Pe <= H(Y|Phi) / 2. The equivocation is bounded above by the held-out log-loss.
    let equivocation = ll.upper.min(1.0).max(0.0);
    let mut floor = 0.0;
    let residual = (entropy - certified).max(0.0);
    let (mut lo, mut hi) = (0.0, 0.5);
    for _ in 0..60 {
        let mid = (lo + hi) / 2.0;
        if h2(mid) < residual.min(1.0) { lo = mid } else { hi = mid }
        floor = lo;
    }
    Ok(json!({ "positive_class": positive, "positive_share": share, "entropy_bits": entropy, "accuracy": acc, "majority_baseline_accuracy": share.max(1.0 - share), "log_loss_bits": ll,
        "certified_bits": certified, "ece": ece(&conf, &ok), "fano_error_floor": floor, "hellman_raviv_error_ceiling": equivocation / 2.0,
        "note": "the floor is Fano's inverse binary entropy of the uncertified bits; the ceiling is half the upper bound of held-out log-loss" }))
}

pub fn score_panel_arm(c: &Cohort, arm: &PanelArm, train_splits: &[Split], fit_split: Split, eval_split: Split, accept_error_ceiling: Option<f64>) -> Result<ArmResult> {
    score_panel_arm_full(c, arm, train_splits, fit_split, eval_split, accept_error_ceiling).map(|s| s.result)
}

pub fn score_panel_arm_full(c: &Cohort, arm: &PanelArm, train_splits: &[Split], fit_split: Split, eval_split: Split, accept_error_ceiling: Option<f64>) -> Result<Scored> {
    let (sources, base) = load_arm(arm)?;
    let mut notes = Vec::new();
    let mut cands = Vec::new();
    for s in &sources {
        match s.reading(c, &base) {
            Ok(reading) => cands.push(Cand { source: s.clone(), reading }),
            Err(e) => notes.push(format!("instrument {} refused: {}", s.name(), e)),
        }
    }
    let panel: Vec<&Cand> = cands.iter().collect();
    let train: Vec<usize> = train_splits.iter().flat_map(|s| c.rows(*s)).collect();
    let ev = c.rows(eval_split);
    let classes = c.y.iter().max().map_or(2, |m| m + 1).max(2);
    let prob = Outcome::new(classes, &c.y, &c.group, train, ev, StackOpts::default());
    let readings: Vec<Vec<Reading>> = panel.par_iter().map(|k| prob.read(&k.reading)).collect();
    // The same problem `sufficiency` builds, so its readings are these: each instrument is read once.
    let suff = crate::sleep::sufficiency_with(c, &panel, &readings.iter().map(Vec::as_slice).collect::<Vec<_>>(), train_splits, fit_split, eval_split)?;
    let joint: Vec<&[Reading]> = readings.iter().map(Vec::as_slice).collect();
    let task = Task { classes, y_train: &prob.y_train, g_train: &prob.g_train, y_eval: &prob.y_eval };
    let (post, unconverged) = posteriors(&task, &joint, &prob.opts);
    if unconverged > 0 {
        notes.push(format!("{unconverged} fits did not converge"));
    }
    let mut correct = Vec::new();
    let mut confidence = Vec::new();
    let mut predictions = Vec::new();
    for (i, y) in prob.y_eval.iter().enumerate() {
        let (best, p) = post.row(i).iter().copied().enumerate().max_by(|a, b| a.1.total_cmp(&b.1)).expect("classes");
        predictions.push(best);
        correct.push(best == *y);
        confidence.push(p);
    }
    let hits: Vec<f64> = correct.iter().map(|b| f64::from(u8::from(*b))).collect();
    let admitted_senses = if arm.admitted { cands.len() } else { 0 };
    let gate = train_gate_bounded(
        GateInput { anchor_grounded: true, admitted_senses, certified_bits_lower: suff.certified_bits, anchor_entropy_bits: suff.eval_entropy_bits, n_classes: classes },
        accept_error_ceiling,
    );
    let served = gate.is_ok();
    if !served {
        notes.push("the gate refuses; accuracy below is what the probe WOULD score, not something this arm may serve".into());
    }
    let result = ArmResult {
        arm: arm.name.clone(),
        panel: sources.iter().map(|s| s.name().to_string()).collect(),
        panel_sha256: sources.iter().map(Source::sha256).collect(),
        admitted_senses,
        rows: hits.len(),
        coverage: 1.0,
        accuracy: Some(interval(&hits, &prob.g_eval)?),
        ece: ece(&confidence, &correct),
        sufficiency: Some(suff),
        gate: match gate {
            Ok(g) => json!(g),
            Err(r) => json!(r),
        },
        served,
        binary: Some(Value::Null),
        runtime_gate: Value::Null,
        decision_gate: None,
        selective: None,
        notes,
    };
    let mut result = result;
    result.binary_from(&post.data, classes, &prob.y_eval, &prob.g_eval);
    drop(panel);
    let decisions = BINARY_POSITIVE.with(|b| b.get()).filter(|k| *k < classes).map(|k| (0..prob.y_eval.len()).map(|i| usize::from(post.data[i * classes + k] >= 0.5)).collect());
    Ok(Scored { result, cands, predictions, decisions })
}

/// Reads Arm 1's answers for `rows`; a row with no usable answer is `None`.
pub fn read_predictions(c: &Cohort, rows: &[usize], path: &Path) -> Result<Vec<Option<usize>>> {
    let text = std::fs::read_to_string(path).map_err(|e| Refusal::new(Code::ErrIo, format!("{}: {e}", path.display()), "the arm produced no predictions"))?;
    let mut pred: HashMap<String, Option<usize>> = HashMap::new();
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let v: Value = serde_json::from_str(line).map_err(|e| Refusal::new(Code::ErrValidation, e.to_string(), "fix the prediction file"))?;
        pred.insert(v["id"].as_str().unwrap_or_default().to_owned(), v["label"].as_u64().map(|l| l as usize));
    }
    Ok(rows.iter().map(|i| pred.get(&c.atoms[*i].id).copied().flatten()).collect())
}

/// Scores Arm 1's prediction file (`{"id","label","confidence"}` per line)
/// against the labels of `rows`.
pub fn score_predictions(c: &Cohort, rows: &[usize], path: &Path, arm: &str) -> Result<ArmResult> {
    let text = std::fs::read_to_string(path).map_err(|e| Refusal::new(Code::ErrIo, format!("{}: {e}", path.display()), "the arm produced no predictions"))?;
    let mut pred: HashMap<String, (Option<usize>, Option<f64>)> = HashMap::new();
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let v: Value = serde_json::from_str(line).map_err(|e| Refusal::new(Code::ErrValidation, e.to_string(), "fix the prediction file"))?;
        pred.insert(v["id"].as_str().unwrap_or_default().to_owned(), (v["label"].as_u64().map(|l| l as usize), v["confidence"].as_f64()));
    }
    let (mut hits, mut groups, mut conf, mut ok, mut answered) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), 0usize);
    for &i in rows {
        let (label, confidence) = pred.get(&c.atoms[i].id).copied().unwrap_or((None, None));
        let right = label == Some(c.y[i]);
        hits.push(f64::from(u8::from(right)));
        groups.push(c.group[i]);
        if label.is_some() {
            answered += 1;
            if let Some(p) = confidence {
                conf.push(p.clamp(0.0, 1.0));
                ok.push(right);
            }
        }
    }
    Ok(ArmResult {
        arm: arm.into(),
        panel: vec![],
        panel_sha256: vec![],
        admitted_senses: 0,
        rows: rows.len(),
        coverage: answered as f64 / rows.len().max(1) as f64,
        accuracy: Some(interval(&hits, &groups)?),
        ece: ece(&conf, &ok),
        sufficiency: None,
        gate: json!("none: this arm has no gate"),
        served: true,
        binary: Some(Value::Null),
        runtime_gate: Value::Null,
        decision_gate: None,
        selective: None,
        notes: vec![format!("{} of {} answered rows gave a confidence", conf.len(), answered)],
    })
}

/// Wire format of a sealed verdict.
///
/// * absent (format 1): the root is over each arm re-serialised through the
///   current `ArmResult` struct (`merkle_root`). A field added to the struct
///   later changes that serialisation; keys absent when written stay absent
///   when read back (d202db0), which is the only reason old verdicts still verify.
/// * 2: the root is over each arm's JSON value exactly as stored, keys sorted,
///   floats round-tripped (`merkle_root_values`). The Rust struct plays no
///   part, so no later change to it can move a stored root.
pub const WIRE_FORMAT: u64 = 2;

fn tree(mut level: Vec<Vec<u8>>) -> String {
    if level.is_empty() {
        return hex::encode(Sha256::digest(b""));
    }
    while level.len() > 1 {
        level = level.chunks(2).map(|p| Sha256::digest([p[0].as_slice(), p.get(1).unwrap_or(&p[0]).as_slice()].concat()).to_vec()).collect();
    }
    hex::encode(&level[0])
}

/// Format 2: SHA-256 Merkle root over each stored arm value, in arm-name order.
pub fn merkle_root_values(arms: &[Value]) -> String {
    let mut sorted: Vec<&Value> = arms.iter().collect();
    sorted.sort_by(|a, b| a["arm"].as_str().unwrap_or("").cmp(b["arm"].as_str().unwrap_or("")));
    tree(sorted.iter().map(|v| Sha256::digest(serde_json::to_vec(v).expect("serialisable")).to_vec()).collect())
}

/// Format 1 (legacy): SHA-256 Merkle root over the JSON of each result, in arm-name order.
pub fn merkle_root(results: &[ArmResult]) -> String {
    let mut sorted: Vec<&ArmResult> = results.iter().collect();
    sorted.sort_by(|a, b| a.arm.cmp(&b.arm));
    tree(sorted.iter().map(|r| Sha256::digest(serde_json::to_vec(r).expect("serialisable")).to_vec()).collect())
}
