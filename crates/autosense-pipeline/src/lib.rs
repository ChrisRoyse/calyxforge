//! The AutoSense pipeline: readings, anchors and gates over sealed splits.

pub mod anchors;
pub mod gate;
pub mod redundancy;
pub mod cohort;
pub mod dsl;
pub mod search;
pub mod candidates;
pub mod sleep;
pub mod collisions;
pub mod llm_import;
pub mod sealed_test;
pub mod selective_tier;
pub mod runtime_gate;
#[cfg(feature = "ward")]
pub mod ward_gate;
