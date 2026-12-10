//! Assay gate built on the Calyx `calyx-assay` estimators.
//!
//! This crate composes Calyx; it does not reimplement an estimator that
//! Calyx already ships.

pub mod synth;

pub use calyx_assay::{MiEstimate, ksg_mi_continuous_discrete};
