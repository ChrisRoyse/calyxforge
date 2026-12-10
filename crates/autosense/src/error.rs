//! Typed refusals. Every failure is `{code, message, remediation}`.

use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Code {
    ErrSplitIsolationViolation,
    ErrSealedAlreadyConsumed,
    ErrSealMismatch,
    ErrMultiplicityBudgetExhausted,
    ErrSensoryGap,
    ErrInsufficientBits,
    ErrProvisionalAnchor,
    ErrOracleInvalid,
    ErrNondeterministicTransform,
    ErrFailedKnownZero,
    ErrFingerprintKeyDetected,
    ErrSyntaxOrSandbox,
    ErrGpuNotExclusive,
    ErrStoreMissing,
    ErrStoreCorrupt,
    ErrLedgerChainBroken,
    /// The runtime guard cannot be built or calibrated for this panel.
    ErrGuardRefused,
    ErrValidation,
    ErrIo,
}

impl Code {
    pub fn as_str(self) -> String {
        serde_json::to_value(self)
            .ok()
            .and_then(|v| v.as_str().map(str::to_owned))
            .unwrap_or_else(|| format!("{self:?}"))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Refusal {
    pub code: Code,
    pub message: String,
    pub remediation: String,
}

impl Refusal {
    pub fn new(code: Code, message: impl Into<String>, remediation: impl Into<String>) -> Self {
        Self { code, message: message.into(), remediation: remediation.into() }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {} (remediation: {})", self.code.as_str(), self.message, self.remediation)
    }
}

impl std::error::Error for Refusal {}

pub type Result<T> = std::result::Result<T, Refusal>;

pub(crate) fn io(context: &str, err: impl fmt::Display) -> Refusal {
    Refusal::new(Code::ErrIo, format!("{context}: {err}"), "inspect the path and retry")
}

pub(crate) fn corrupt(context: &str, err: impl fmt::Display) -> Refusal {
    Refusal::new(
        Code::ErrStoreCorrupt,
        format!("{context}: {err}"),
        "do not repair in place; restore the store from its ledger-verified copy",
    )
}
