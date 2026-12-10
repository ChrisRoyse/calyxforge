//! Tier 2 of the runtime gate: Calyx Ward's per-slot conformal guard.
//!
//! Nothing here decides anything. Which slots are load-bearing, where each
//! tau sits, and whether a produced/matched pair passes are all Calyx's
//! answers (`derive_required_slots_for_observations`, `calibrate`, `guard`);
//! this crate converts types and turns `WardError` into text with its code.

use calyx_core::{AnchorKind, FixedClock, SlotId, dense_cosine};
use calyx_ward::{
    CalibrationInput, GuardPolicy, NoveltyAction, RequiredSlotDerivation, RequiredSlotObservation, SlotKind, WardError, calibrate, derive_required_slots_for_observations, guard,
    validate_non_inert_profile,
};
pub use calyx_ward::{GuardProfile, GuardVerdict, LOAD_BEARING_MIN_BITS, MIN_BAD_SCORES};
use std::collections::BTreeMap;

/// PRD §6, Module 6: per-slot tau at a false-accept target of 0.03.
pub const TARGET_FAR: f32 = 0.03;
/// Calyx accepts a tau only if, were the true false-accept rate at the
/// target, seeing this few accepted known-bad scores had probability at most
/// this.
pub const ALPHA: f32 = 0.05;

fn text(e: WardError) -> String {
    format!("{}: {e}", e.code())
}

/// The cosine Ward's guard computes, with the guard's own fallback for a
/// pair it cannot score. Calyx's calibration accepts scores in [-1, 1] only,
/// and `dense_cosine` of two identical f32 vectors can come out one ulp
/// above 1, so the value is clamped to that range.
pub fn cosine(a: &[f32], b: &[f32]) -> f32 {
    dense_cosine(a, b).unwrap_or(0.0).clamp(-1.0, 1.0)
}

/// Slots whose bits about the label reach Calyx's load-bearing threshold.
pub fn load_bearing(bits: &[(u16, f32)], label_axis: &str) -> Result<Vec<u16>, String> {
    let obs: Vec<RequiredSlotObservation> = bits.iter().map(|(s, b)| RequiredSlotObservation { slot: SlotId::new(*s), bits: *b, observed: true }).collect();
    derive_required_slots_for_observations(&obs, &RequiredSlotDerivation::assay_bits(AnchorKind::Label(label_axis.into()))).map(|v| v.into_iter().map(|e| e.slot.0).collect()).map_err(text)
}

pub struct SlotScores {
    pub slot: u16,
    pub good: Vec<f32>,
    pub bad: Vec<f32>,
}

fn template(guard_uuid: &str, domain: &str, panel_version: u64) -> Result<GuardProfile, String> {
    Ok(GuardProfile {
        guard_id: guard_uuid.parse().map_err(|e| format!("guard id: {e}"))?,
        panel_version,
        domain: domain.into(),
        tau: BTreeMap::new(),
        required_slots: Vec::new(),
        policy: GuardPolicy::AllRequired,
        calibration: None,
        novelty_action: NoveltyAction::RejectClosed,
    })
}

/// A profile with every given slot required, each tau calibrated by Calyx.
/// With no slots, returns Calyx's own refusal of an inert profile.
pub fn calibrate_profile(guard_uuid: &str, domain: &str, panel_version: u64, scores: Vec<SlotScores>, ts: u64) -> Result<GuardProfile, String> {
    let template = template(guard_uuid, domain, panel_version)?;
    if scores.is_empty() {
        validate_non_inert_profile(&template).map_err(text)?;
    }
    let inputs = scores.into_iter().map(|s| CalibrationInput { slot: SlotId::new(s.slot), good_scores: s.good, bad_scores: s.bad, slot_kind: SlotKind::Content, target_far: TARGET_FAR }).collect();
    calibrate(template, inputs, ALPHA, &FixedClock::new(ts)).map_err(text)
}

/// One guarded decision, as a high-stakes call: an uncalibrated slot is an error.
pub fn check(profile: &GuardProfile, produced: Vec<(u16, Vec<f32>)>, matched: Vec<(u16, Vec<f32>)>) -> Result<GuardVerdict, String> {
    let map = |v: Vec<(u16, Vec<f32>)>| v.into_iter().map(|(s, x)| (SlotId::new(s), x)).collect::<BTreeMap<_, _>>();
    guard(profile, &map(produced), &map(matched), true).map_err(text)
}

/// Per-slot `(slot, tau, far, frr)` as Calyx recorded them at calibration.
pub fn slot_table(profile: &GuardProfile) -> Vec<(u16, f32, f32, f32)> {
    let Some(cal) = &profile.calibration else { return Vec::new() };
    cal.per_slot.iter().map(|(s, m)| (s.0, profile.tau_for(s).unwrap_or(f32::NAN), m.far, m.frr)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    const ID: &str = "018f48a4-9a79-74d2-8a5c-9ad7f6b8c101";

    #[test]
    fn calyx_refuses_a_profile_with_no_slot_and_a_slot_with_too_few_known_bad_scores() {
        assert!(calibrate_profile(ID, "t", 1, vec![], 0).unwrap_err().starts_with("CALYX_GUARD_INERT_PROFILE"));
        let few = SlotScores { slot: 0, good: vec![1.0; 100], bad: vec![0.0; MIN_BAD_SCORES - 1] };
        let e = calibrate_profile(ID, "t", 1, vec![few], 0).unwrap_err();
        assert!(e.contains("50"), "{e}");
    }

    #[test]
    fn a_separating_slot_gets_a_tau_between_the_two_populations_and_guards_accordingly() {
        let s = SlotScores { slot: 3, good: vec![1.0; 200], bad: vec![-0.5; 200] };
        let p = calibrate_profile(ID, "t", 1, vec![s], 0).unwrap();
        let (slot, tau, far, frr) = slot_table(&p)[0];
        assert_eq!(slot, 3);
        assert!(tau > -0.5 && tau <= 1.0, "{tau}");
        assert_eq!((far, frr), (0.0, 0.0));
        let ok = check(&p, vec![(3, vec![1.0, 0.0])], vec![(3, vec![1.0, 0.0])]).unwrap();
        assert!(ok.overall_pass && !ok.provisional);
        let no = check(&p, vec![(3, vec![1.0, 0.0])], vec![(3, vec![-1.0, 0.0])]).unwrap();
        assert!(!no.overall_pass);
        // A required slot that is absent is an error, not a pass.
        assert!(check(&p, vec![], vec![]).is_err());
    }

    #[test]
    fn a_slot_that_cannot_separate_is_given_a_tau_that_rejects_its_good_scores_too() {
        // Known-bad scores as high as the good ones: Calyx must not find a tau that keeps the good.
        let s = SlotScores { slot: 0, good: vec![1.0; 200], bad: vec![1.0; 200] };
        let p = calibrate_profile(ID, "t", 1, vec![s], 0).unwrap();
        let (_, _, far, frr) = slot_table(&p)[0];
        assert_eq!(far, 0.0);
        assert_eq!(frr, 1.0);
    }

    #[test]
    fn a_cosine_one_ulp_above_one_is_still_a_valid_calibration_score() {
        // Found on a rehearsal cohort: these two identical vectors give 1.0000001 from Calyx's dense_cosine.
        let v = vec![0.6593f32, -0.1741, -0.1634, -0.3218, 0.0, 0.0];
        let hot: Vec<Vec<f32>> = (0..400).map(|i| (0..6).map(|j| v[j] * (1.0 + i as f32 * 1e-3)).collect()).collect();
        assert!(hot.iter().all(|x| (-1.0..=1.0).contains(&cosine(x, x))));
        let raw_above = hot.iter().filter(|x| calyx_core::dense_cosine(x, x).unwrap() > 1.0).count();
        println!("{raw_above} of 400 self-cosines exceed 1.0 before clamping");
        let s = SlotScores { slot: 0, good: hot.iter().map(|x| cosine(x, x)).collect(), bad: vec![-0.3; 200] };
        assert!(calibrate_profile(ID, "t", 1, vec![s], 0).is_ok());
    }

    #[test]
    fn load_bearing_uses_the_calyx_threshold() {
        assert_eq!(LOAD_BEARING_MIN_BITS, 0.05);
        assert_eq!(load_bearing(&[(0, 0.049), (1, 0.05), (2, 1.5)], "y").unwrap(), vec![1, 2]);
    }
}
