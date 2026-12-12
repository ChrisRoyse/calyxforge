//! The training gate: nothing downstream trains until the panel is grounded,
//! has five admitted senses and is certified sufficient.

use crate::contract::MIN_SENSES;
use crate::error::{Code, Refusal, Result};

#[derive(Debug, Clone, Copy)]
pub struct GateInput {
    pub anchor_grounded: bool,
    pub admitted_senses: usize,
    /// Chain-rule certificate: the sum of certified conditional lower bounds.
    pub certified_bits_lower: f64,
    pub anchor_entropy_bits: f64,
    pub n_classes: usize,
}

fn binary_entropy(p: f64) -> f64 {
    if p <= 0.0 || p >= 1.0 { 0.0 } else { -p * p.log2() - (1.0 - p) * (1.0 - p).log2() }
}

/// Smallest error probability any rule can reach when the panel is short of
/// the anchor's entropy by `deficit` bits (Fano): solves
/// `H_b(p) + p log2(n - 1) = deficit` on `[0, 1 - 1/n]`.
pub fn fano_error_floor(deficit_bits: f64, n_classes: usize) -> f64 {
    if deficit_bits <= 0.0 || n_classes < 2 {
        return 0.0;
    }
    let n = n_classes as f64;
    let f = |p: f64| binary_entropy(p) + p * (n - 1.0).log2();
    let (mut lo, mut hi) = (0.0f64, 1.0 - 1.0 / n);
    if deficit_bits >= f(hi) {
        return hi;
    }
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if f(mid) < deficit_bits { lo = mid } else { hi = mid }
    }
    0.5 * (lo + hi)
}

/// Largest error probability of the optimal rule (Hellman-Raviv).
pub fn hellman_raviv_ceiling(deficit_bits: f64, n_classes: usize) -> f64 {
    if n_classes < 2 {
        return 0.0;
    }
    (deficit_bits.max(0.0) / 2.0).min(1.0 - 1.0 / n_classes as f64)
}

/// What the gate unlocked, and on what terms.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct GateOutcome {
    /// `SUFFICIENT` or `BOUNDED_ERROR`.
    pub regime: &'static str,
    pub deficit_bits: f64,
    pub fano_error_floor: f64,
    pub hellman_raviv_error_ceiling: f64,
    pub accepted_error_ceiling: Option<f64>,
}

/// The gate with the PRD's bounded-error regime. A held-out certificate never
/// equals `H(Y)` exactly, so the caller may declare, explicitly, the largest
/// error probability it accepts; training unlocks only if the Hellman-Raviv
/// ceiling implied by the deficit is at or below it, and the floor and ceiling
/// are returned to be printed. With `None` the gate is the strict one. The
/// grounding and five-sense conditions are never relaxed.
pub fn train_gate_bounded(input: GateInput, accept_error_ceiling: Option<f64>) -> Result<GateOutcome> {
    let deficit = (input.anchor_entropy_bits - input.certified_bits_lower).max(0.0);
    let outcome = |regime| GateOutcome {
        regime,
        deficit_bits: deficit,
        fano_error_floor: fano_error_floor(deficit, input.n_classes),
        hellman_raviv_error_ceiling: hellman_raviv_ceiling(deficit, input.n_classes),
        accepted_error_ceiling: accept_error_ceiling,
    };
    match train_gate(input) {
        Ok(()) => Ok(outcome("SUFFICIENT")),
        Err(r) if r.code == Code::ErrInsufficientBits => match accept_error_ceiling {
            Some(tol) if tol.is_finite() && tol > 0.0 && tol < 1.0 && hellman_raviv_ceiling(deficit, input.n_classes) <= tol => Ok(outcome("BOUNDED_ERROR")),
            _ => Err(r),
        },
        Err(r) => Err(r),
    }
}

/// What the calibration certified for the partial-sufficiency tier (D22).
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SelectiveCertificate {
    /// Serve when the predictor's confidence is at least this.
    pub threshold: f64,
    /// Served share of Eval-Certify rows at that threshold.
    pub coverage: f64,
    /// p-value of "risk among served >= SERVED_RISK" at that threshold.
    pub p_value: f64,
    pub alpha: f64,
}

/// The partial-sufficiency gate (D22): grounding and the five-sense floor are
/// unchanged; in place of "certified bits >= H(Y) on every query" it requires
/// a Learn-then-Test certificate that risk among served queries is at most
/// `SERVED_RISK`, with Eval-Certify coverage at least `MIN_COVERAGE`. The strict
/// gate is still computed and reported beside it by every caller.
pub fn train_gate_selective(anchor_grounded: bool, admitted_senses: usize, certificate: Option<SelectiveCertificate>) -> Result<SelectiveCertificate> {
    use crate::selective::{MIN_COVERAGE, SERVED_RISK};
    if !anchor_grounded {
        return Err(Refusal::new(Code::ErrProvisionalAnchor, "the anchor is not grounded", "ground the anchor"));
    }
    if admitted_senses < MIN_SENSES {
        return Err(Refusal::new(
            Code::ErrSensoryGap,
            format!("{admitted_senses} admitted senses, below the floor of {MIN_SENSES}"),
            "commission an instrument on different associations; serve nothing",
        ));
    }
    let Some(c) = certificate else {
        return Err(Refusal::new(
            Code::ErrInsufficientBits,
            format!("no threshold certified risk <= {SERVED_RISK} among served queries"),
            "serve nothing; widen what the panel sees, then calibrate on a fresh cohort",
        ));
    };
    if !(c.coverage.is_finite() && c.threshold.is_finite() && c.p_value <= c.alpha) {
        return Err(Refusal::new(Code::ErrValidation, "the certificate is not a rejection at its own level", "recompute the calibration"));
    }
    if c.coverage < MIN_COVERAGE {
        return Err(Refusal::new(
            Code::ErrInsufficientBits,
            format!("certified threshold serves {:.4} of Eval-Certify, below {MIN_COVERAGE}", c.coverage),
            "serve nothing under the tier; the certificate is reported, not used",
        ));
    }
    Ok(c)
}

pub fn train_gate(input: GateInput) -> Result<()> {
    if !input.anchor_grounded {
        return Err(Refusal::new(
            Code::ErrProvisionalAnchor,
            "the anchor is not grounded, so every bits figure against it is provisional",
            "ground the anchor: a non-blank source and a finite confidence in (0, 1]",
        ));
    }
    if input.admitted_senses < MIN_SENSES {
        return Err(Refusal::new(
            Code::ErrSensoryGap,
            format!("{} admitted senses, below the floor of {MIN_SENSES}", input.admitted_senses),
            "commission an instrument on different associations; serve nothing",
        ));
    }
    let ok = input.certified_bits_lower.is_finite()
        && input.anchor_entropy_bits.is_finite()
        && input.anchor_entropy_bits > 0.0;
    if !ok {
        return Err(Refusal::new(
            Code::ErrValidation,
            "certified bits and anchor entropy must be finite, and the entropy positive",
            "recompute both on the same population",
        ));
    }
    let deficit = input.anchor_entropy_bits - input.certified_bits_lower;
    if deficit > 0.0 {
        return Err(Refusal::new(
            Code::ErrInsufficientBits,
            format!(
                "certified {:.4} bits against H(Y) = {:.4}; deficit {:.4} bits; \
                 error floor (Fano) {:.4}, error ceiling (Hellman-Raviv) {:.4}",
                input.certified_bits_lower,
                input.anchor_entropy_bits,
                deficit,
                fano_error_floor(deficit, input.n_classes),
                hellman_raviv_ceiling(deficit, input.n_classes),
            ),
            "propose a lens for the weakest slots, or add anchors; nothing is trained",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod selective_gate_tests {
    use super::*;

    fn cert(coverage: f64, p_value: f64) -> SelectiveCertificate {
        SelectiveCertificate { threshold: 0.9, coverage, p_value, alpha: 0.01 }
    }

    #[test]
    fn the_partial_gate_unlocks_only_a_real_certificate_with_enough_coverage() {
        assert!(train_gate_selective(true, 5, Some(cert(0.45, 0.004))).is_ok());
        assert_eq!(train_gate_selective(true, 5, Some(cert(0.39, 0.004))).unwrap_err().code, Code::ErrInsufficientBits);
        assert_eq!(train_gate_selective(true, 5, Some(cert(0.45, 0.02))).unwrap_err().code, Code::ErrValidation);
        assert_eq!(train_gate_selective(true, 5, None).unwrap_err().code, Code::ErrInsufficientBits);
        assert_eq!(train_gate_selective(true, 4, Some(cert(0.9, 0.0001))).unwrap_err().code, Code::ErrSensoryGap);
        assert_eq!(train_gate_selective(false, 9, Some(cert(0.9, 0.0001))).unwrap_err().code, Code::ErrProvisionalAnchor);
    }
}
