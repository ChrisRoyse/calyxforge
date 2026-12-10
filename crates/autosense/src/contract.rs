//! Constants of the differentiation contract and of this harness.
//!
//! Sources: Bits of Grounded Information (10 Nov 2026) Appendix B; the
//! AutoSense PRD sections 3.1 and 6 (Module 4). None is tuned per run.

/// Admission floor, applied to the lower bound of a conditional gain (bits).
pub const DELTA_BITS: f64 = 0.05;
/// Redundancy ceiling.
pub const RHO_MAX: f64 = 0.6;
/// Minimum admitted senses before a meaning is asserted (a floor).
pub const MIN_SENSES: usize = 5;
/// Minimum anchored samples for any estimator.
pub const MIN_SAMPLES: usize = 50;
/// Held-out kernel recall gate.
pub const KERNEL_RECALL_GATE: f64 = 0.95;
/// Pre-allocated Eval-Certify shots.
pub const M_MAX: u64 = 50;
/// Family-wise error budget divided over the pre-allocated shots.
pub const FAMILY_ALPHA: f64 = 0.05;

/// Bonferroni-adjusted one-sided level for one Eval-Certify shot.
pub fn alpha_adj() -> f64 {
    FAMILY_ALPHA / M_MAX as f64
}

/// Free VRAM required at run start (owner ruling T1, issue #3: the GPU is
/// exclusive during runs; the owner stops other tenants, this code never does).
pub const MIN_FREE_VRAM_MIB: u64 = 30 * 1024;
