//! Split isolation. A role may read only the splits its stage is allowed to see.

use crate::error::{Code, Refusal, Result};
use crate::split::Split;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Role {
    /// Wake phase: collision mining and proposal. Design-Train only.
    Proposer,
    /// Sleep phase screen. Design-Train and Design-Select.
    Selector,
    /// Certification under the multiplicity ledger. Adds Eval-Certify.
    Certifier,
    /// The single-use sealed evaluation. Reaches Sealed-Final only through
    /// `sealed::open_sealed`, never through this function.
    SealedExecutor,
}

/// Returns `Ok(())` when `role` may read `split`.
pub fn authorize(role: Role, split: Split) -> Result<()> {
    let allowed = match (role, split) {
        (_, Split::SealedFinal) => false,
        (Role::Proposer, Split::DesignTrain) => true,
        (Role::Proposer, _) => false,
        (Role::Selector, Split::DesignTrain | Split::DesignSelect) => true,
        (Role::Selector, _) => false,
        (Role::Certifier | Role::SealedExecutor, _) => true,
    };
    if allowed {
        return Ok(());
    }
    Err(Refusal::new(
        Code::ErrSplitIsolationViolation,
        format!("role {role:?} may not read split {}", split.as_str()),
        "run this stage on its own split; Sealed-Final is reachable only by open-sealed-test",
    ))
}
