//! Assay gate built on the Calyx `calyx-assay` estimators.
//!
//! This crate composes Calyx; it does not reimplement an estimator that
//! Calyx already ships.

pub mod boot;
pub mod identity;
pub mod mat;
pub mod softmax;
pub mod stack;
pub mod synth;

pub use calyx_assay::{MiEstimate, ksg_mi_continuous_discrete};
