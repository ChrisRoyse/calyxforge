//! The partial-sufficiency tier on the decision anchor Y_bin (ruling D22).
//!
//! 1. Grid (design only): the panel's Y_bin predictor fitted on Design-Train
//!    scores Design-Select; each coverage in `COVERAGE_GRID` gives a confidence
//!    threshold, and the sequence starts at the coverage with the most expected
//!    evidence `coverage * (r - design risk)`, loosening from there.
//! 2. Calibration (one use of Eval-Certify, `CALIBRATION_SHOTS` shots): the
//!    predictor fitted on Design-Train + Design-Select scores Eval-Certify; each
//!    threshold in the sequence is tested in order by the betting test over
//!    functions; the certified threshold is the last rejected.
//! 3. Sealed scoring: the SAME predictor (fitted on Design-Train + Design-Select,
//!    so the certificate applies to it) and the certified threshold are applied
//!    to Sealed-Final. Served rows are scored; refused rows get a typed refusal.

use crate::anchors::{Outcome, interval};
use crate::cohort::Cohort;
use crate::sealed_test::binary_readout;
use crate::sleep::Cand;
use autosense::error::{Code, Refusal, Result};
use autosense::selective::{
    COVERAGE_GRID, GroupShare, MIN_COVERAGE, SERVED_RISK, calibration_alpha, clopper_pearson_upper, fixed_sequence, permutation, served_risk_pvalue, start_index,
};
use autosense::split::Split;
use autosense::train_gate::SelectiveCertificate;
use autosense_assay::stack::{Reading, StackOpts, Task, posteriors};
use rayon::prelude::*;
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// Seed of the order the betting test reads functions in on design data (the probe), where no seal seed applies.
pub const BET_SEED: u64 = 0xD22;

/// XORed into the seal-derived order seed for the sealed rows' reading order (a different order from the calibration's).
pub const SEALED_ORDER: u64 = 0x5EA1_ED00_0000_0001;

/// How the calibration's functions were drawn, for the betting test.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Draw {
    /// Some(N): the calibration functions are a draw without replacement from N functions (Eval-Certify and
    /// Sealed-Final together: the functions the design-fitted predictor never saw), and the certificate is
    /// about that finite population. None: treated as independent draws.
    pub population: Option<usize>,
    /// Seed of the reading order. For the finite-population test it must be random and fixed by the seal.
    pub order_seed: u64,
    /// Which certified threshold serves (v4: the loosest; v5: the margin rule).
    pub serve: autosense::selective::ServeRule,
}

impl Draw {
    /// The calibration's draw on a sealed dataset: population from the seal manifest, order from the seal seed.
    pub fn sealed(manifest: &autosense::split::SealManifest) -> Result<Self> {
        Self::sealed_excluding(manifest, 0)
    }

    /// As `sealed`, for a seal that put whole packages in Sealed-Final (`split::seal_held_out`). Those `held_out`
    /// functions could never have been drawn into Eval-Certify, so they are not part of the population the
    /// calibration samples without replacement: the hash-split unseen functions are.
    pub fn sealed_excluding(manifest: &autosense::split::SealManifest, held_out: usize) -> Result<Self> {
        let n = |s: Split| manifest.splits.get(s.as_str()).map(|x| x.n_groups as usize).ok_or_else(|| Refusal::new(Code::ErrValidation, format!("seal has no {} split", s.as_str()), "re-seal the dataset"));
        if held_out > n(Split::SealedFinal)? {
            return Err(Refusal::new(Code::ErrValidation, format!("{held_out} held-out functions but only {} sealed ones", n(Split::SealedFinal)?), "count the held-out functions of this cohort"));
        }
        let population = n(Split::EvalCertify)? + n(Split::SealedFinal)? - held_out;
        let d = <sha2::Sha256 as sha2::Digest>::digest(format!("autosense.d22.order\x1f{}", manifest.seed).as_bytes());
        let mut b = [0u8; 8];
        b.copy_from_slice(&d[..8]);
        Ok(Self { population: Some(population), order_seed: u64::from_be_bytes(b), serve: autosense::selective::ServeRule::Loosest })
    }

    /// Design data (the probe): independent draws, the fixed seed.
    pub fn design() -> Self {
        Self { population: None, order_seed: BET_SEED, serve: autosense::selective::ServeRule::Loosest }
    }
}
/// Seed of the one-row-per-function draw behind the exact binomial figure reported beside it.
pub const PICK_SEED: u64 = 0xD22_0001;

/// P(Y_bin = 1) on `eval` rows, from the panel fitted on `train` rows. `cb` is the decision cohort.
pub fn binary_scores(cb: &Cohort, cands: &[Cand], train: Vec<usize>, eval: Vec<usize>) -> Result<(Vec<f64>, usize)> {
    if cands.is_empty() {
        return Err(Refusal::new(Code::ErrValidation, "the tier needs a panel", "seat instruments first"));
    }
    let prob = Outcome::new(2, &cb.y, &cb.group, train, eval, StackOpts::default());
    let readings: Vec<Vec<Reading>> = cands.par_iter().map(|k| prob.read(&k.reading)).collect();
    let joint: Vec<&[Reading]> = readings.iter().map(Vec::as_slice).collect();
    let task = Task { classes: 2, y_train: &prob.y_train, g_train: &prob.g_train, y_eval: &prob.y_eval };
    let (post, unconverged) = posteriors(&task, &joint, &prob.opts);
    Ok(((0..prob.y_eval.len()).map(|i| post.row(i)[1]).collect(), unconverged))
}

fn conf_and_wrong(p: &[f64], y: &[usize]) -> (Vec<f64>, Vec<bool>) {
    p.iter().zip(y).map(|(p, y)| (p.max(1.0 - p), usize::from(*p >= 0.5) != *y)).unzip()
}

fn shares(conf: &[f64], wrong: &[bool], groups: &[usize], lambda: f64) -> Vec<GroupShare> {
    let mut by: BTreeMap<usize, (f64, f64, f64)> = BTreeMap::new();
    for i in 0..conf.len() {
        let e = by.entry(groups[i]).or_default();
        let s = conf[i] >= lambda;
        e.0 += f64::from(u8::from(s && wrong[i]));
        e.1 += f64::from(u8::from(s));
        e.2 += 1.0;
    }
    by.values().map(|(w, s, _)| GroupShare { wrong_served: *w, served: *s }).collect()
}

/// One seeded row per function, then the exact binomial tail and Clopper-Pearson bound on the served ones.
fn one_per_function(conf: &[f64], wrong: &[bool], groups: &[usize], lambda: f64, alpha: f64) -> Value {
    let mut rows: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (i, g) in groups.iter().enumerate() {
        rows.entry(*g).or_default().push(i);
    }
    let (mut n, mut k) = (0u64, 0u64);
    for (j, (_, rs)) in rows.iter().enumerate() {
        let pick = rs[permutation(rs.len(), PICK_SEED ^ j as u64)[0]];
        if conf[pick] >= lambda {
            n += 1;
            k += u64::from(wrong[pick]);
        }
    }
    json!({ "functions": rows.len(), "served": n, "wrong": k, "p_value": autosense::selective::binomial_cdf(k, n, SERVED_RISK), "clopper_pearson_upper": clopper_pearson_upper(k, n, alpha) })
}

/// Step 1: thresholds and the start of the sequence, from design splits only.
pub fn design_grid(cb: &Cohort, cands: &[Cand]) -> Result<Value> {
    let (p, unconverged) = binary_scores(cb, cands, cb.rows(Split::DesignTrain), cb.rows(Split::DesignSelect))?;
    let y: Vec<usize> = cb.rows(Split::DesignSelect).iter().map(|i| cb.y[*i]).collect();
    let (conf, wrong) = conf_and_wrong(&p, &y);
    let mut sorted = conf.clone();
    sorted.sort_by(|a, b| b.total_cmp(a));
    let (mut thresholds, mut cov, mut risk) = (Vec::new(), Vec::new(), Vec::new());
    for c in COVERAGE_GRID {
        let at = ((c * sorted.len() as f64).ceil() as usize).clamp(1, sorted.len()) - 1;
        let lambda = sorted[at];
        let served: Vec<usize> = (0..conf.len()).filter(|i| conf[*i] >= lambda).collect();
        thresholds.push(lambda);
        cov.push(served.len() as f64 / conf.len() as f64);
        risk.push(served.iter().filter(|i| wrong[**i]).count() as f64 / served.len().max(1) as f64);
    }
    let start = start_index(&cov, &risk, SERVED_RISK);
    Ok(json!({ "fitted_on": "design-train", "scored_on": "design-select", "rows": conf.len(), "unconverged_fits": unconverged,
        "coverage_grid": COVERAGE_GRID, "thresholds": thresholds, "design_coverage": cov, "design_risk": risk, "start": start,
        "sequence": thresholds[start..].to_vec() }))
}

/// One row as the outside judges re-read it: id, function, Y_bin, P(Y_bin = 1).
pub fn rows_jsonl(cb: &Cohort, eval: &[usize], p: &[f64]) -> String {
    eval.iter().zip(p).map(|(i, p)| json!({ "id": cb.atoms[*i].id, "group": cb.group_name.get(cb.group[*i]).cloned().unwrap_or_default(), "y_bin": cb.y[*i], "p": p }).to_string() + "
").collect()
}

/// Step 2: test the sequence on `eval` rows with the predictor fitted on `train` rows.
pub fn calibrate(cb: &Cohort, cands: &[Cand], grid: &Value, train: Vec<usize>, eval: Vec<usize>, alpha: f64, draw: Draw) -> Result<(Value, Option<SelectiveCertificate>)> {
    let seq: Vec<f64> = grid["sequence"].as_array().ok_or_else(|| Refusal::new(Code::ErrValidation, "grid has no sequence", "run the design grid first"))?.iter().filter_map(Value::as_f64).collect();
    if seq.is_empty() {
        return Err(Refusal::new(Code::ErrValidation, "empty threshold sequence", "run the design grid first"));
    }
    let y: Vec<usize> = eval.iter().map(|i| cb.y[*i]).collect();
    let groups: Vec<usize> = eval.iter().map(|i| cb.group[*i]).collect();
    let functions = groups.iter().collect::<std::collections::BTreeSet<_>>().len();
    if let Some(n) = draw.population {
        if n < functions {
            return Err(Refusal::new(Code::ErrValidation, format!("{functions} calibration functions but a population of {n}"), "take the population from this dataset's seal"));
        }
    }
    let (p, unconverged) = binary_scores(cb, cands, train, eval.clone())?;
    let (conf, wrong) = conf_and_wrong(&p, &y);
    let row_file = rows_jsonl(cb, &eval, &p);
    let mut rows = Vec::new();
    let mut pv = Vec::new();
    for lambda in &seq {
        let sh = shares(&conf, &wrong, &groups, *lambda);
        let pval = served_risk_pvalue(&sh, SERVED_RISK, draw.population, draw.order_seed)?;
        let served = conf.iter().filter(|c| **c >= *lambda).count();
        let errs = (0..conf.len()).filter(|i| conf[*i] >= *lambda && wrong[*i]).count();
        pv.push(pval);
        rows.push(json!({ "threshold": lambda, "coverage": served as f64 / conf.len() as f64, "served": served, "wrong_served": errs,
            "risk_served": errs as f64 / served.max(1) as f64, "p_value": pval, "one_row_per_function": one_per_function(&conf, &wrong, &groups, *lambda, alpha) }));
    }
    let covs: Vec<f64> = rows.iter().map(|r| r["coverage"].as_f64().unwrap_or(0.0)).collect();
    let certified_prefix = fixed_sequence(&pv, alpha).map(|j| j + 1).unwrap_or(0);
    let cert = autosense::selective::serve_index(&pv, &covs, alpha, draw.serve).map(|j| SelectiveCertificate { threshold: seq[j], coverage: rows[j]["coverage"].as_f64().unwrap_or(0.0), p_value: pv[j], alpha });
    Ok((json!({ "risk_ceiling": SERVED_RISK, "alpha": alpha, "rows": conf.len(), "functions": functions, "population_functions": draw.population, "order_seed": draw.order_seed, "unconverged_fits": unconverged,
        "tested_in_order": rows, "certified": cert, "certified_prefix": certified_prefix, "serve_rule": format!("{:?}", draw.serve), "min_coverage": MIN_COVERAGE, "rows_jsonl": row_file }), cert))
}

/// Step 3: the certified threshold on `eval` rows (Sealed-Final), the same predictor. Returns the report and,
/// per row, the answer served (`None` = refused).
pub fn evaluate(cb: &Cohort, cands: &[Cand], cert: &SelectiveCertificate, train: Vec<usize>, eval: Vec<usize>, draw: Draw) -> Result<(Value, Vec<Option<usize>>)> {
    let y: Vec<usize> = eval.iter().map(|i| cb.y[*i]).collect();
    let groups: Vec<usize> = eval.iter().map(|i| cb.group[*i]).collect();
    let (p, unconverged) = binary_scores(cb, cands, train, eval.clone())?;
    let (conf, wrong) = conf_and_wrong(&p, &y);
    let row_file = rows_jsonl(cb, &eval, &p);
    let served: Vec<usize> = (0..conf.len()).filter(|i| conf[*i] >= cert.threshold).collect();
    let answers: Vec<Option<usize>> = (0..conf.len()).map(|i| (conf[i] >= cert.threshold).then(|| usize::from(p[i] >= 0.5))).collect();
    let coverage = served.len() as f64 / conf.len().max(1) as f64;
    if served.is_empty() {
        return Ok((json!({ "status": "nothing served", "coverage": 0.0, "verified": false }), answers));
    }
    let w: Vec<f64> = served.iter().map(|i| f64::from(u8::from(wrong[*i]))).collect();
    let g: Vec<usize> = served.iter().map(|i| groups[*i]).collect();
    let risk = interval(&w, &g)?;
    let post: Vec<f64> = served.iter().flat_map(|i| [1.0 - p[*i], p[*i]]).collect();
    let ys: Vec<usize> = served.iter().map(|i| y[*i]).collect();
    let region = binary_readout(&post, 2, &ys, &g, 1).unwrap_or_else(|e| json!({ "refusal": e }));
    // With the contract's bootstrap (which has no finite-sample guarantee that far in the tail): the same
    // without-replacement betting test as the calibration, on these rows, at the sealed level. Both must hold.
    let sealed_alpha = risk.alpha;
    let finite_p = served_risk_pvalue(&shares(&conf, &wrong, &groups, cert.threshold), SERVED_RISK, draw.population, draw.order_seed ^ SEALED_ORDER);
    let finite_rejects = matches!(finite_p, Ok(p) if p <= sealed_alpha);
    let finite = match &finite_p {
        Ok(p) => json!({ "test": "aGRAPA betting test without replacement over the unseen functions (as the calibration)", "p_value": p, "alpha": sealed_alpha,
            "rejects": finite_rejects, "population_functions": draw.population }),
        Err(e) => json!({ "refusal": e }),
    };
    let verified = sealed_verified(coverage, &risk, finite_rejects);
    let refused = conf.len() - served.len();
    Ok((json!({ "status": "evaluated", "threshold": cert.threshold, "rows": conf.len(), "served": served.len(), "refused": refused, "coverage": coverage,
        "risk_served": risk, "one_row_per_function": one_per_function(&conf, &wrong, &groups, cert.threshold, risk.alpha),
        "served_region_bits": region, "unconverged_fits": unconverged, "finite_sample_check": finite,
        "refusal_for_unserved": { "code": "ERR_INSUFFICIENT_BITS", "message": format!("confidence below the certified threshold {:.6}; the panel is not certified sufficient for this query", cert.threshold) },
        "verified": verified, "criteria": { "coverage_at_least": MIN_COVERAGE, "risk_upper_at_most": SERVED_RISK, "finite_sample_test_rejects_at": risk.alpha }, "rows_jsonl": row_file }), answers))
}

/// D22's sealed confirmation: enough served, the served risk's bootstrap upper bound (not its mean) at most the
/// ceiling, and the finite-sample betting test rejecting "risk >= ceiling" at the sealed level.
pub fn sealed_verified(coverage: f64, risk: &autosense_assay::boot::Interval, finite_sample_rejects: bool) -> bool {
    coverage >= MIN_COVERAGE && risk.upper <= SERVED_RISK && finite_sample_rejects
}

/// The calibration level for D22.
pub fn alpha() -> f64 {
    calibration_alpha()
}
