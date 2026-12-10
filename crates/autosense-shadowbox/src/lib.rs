//! ShadowBox.v1: a synthetic world with known ground truth.
//!
//! Each trajectory carries five hidden constants `k1..k5`, with `k_j` in
//! `Z_{MODULI[j]}` = `Z_2, Z_3, Z_2, Z_3, Z_2`. Every atom of the trajectory
//! re-encodes each constant as a sum (or difference) of two observable values
//! in `Z_6`, one of which is a fresh uniform mask. Each observable is therefore
//! uniform on `Z_6` and independent of every hidden constant on its own; a
//! constant is readable only by combining two specific observables and
//! reducing by the right modulus.
//!
//! | constant | observable pair                       | relation                    |
//! |----------|---------------------------------------|-----------------------------|
//! | k1       | table `a0`, graph `deg`               | `(a0 + deg) mod 2`          |
//! | k2       | table `a1`, graph `cyc`               | `(a1 + cyc) mod 3`          |
//! | k3       | text word A (group), table `a2`       | `(groupA + a2) mod 2`       |
//! | k4       | text word B (group), graph `tri`      | `(groupB + tri) mod 3`      |
//! | k5       | table `a3`, table `a4`                | `(a3 - a4) mod 2`           |
//!
//! Outcome: `y = 3 * ((k1 + k3) mod 2) + ((k2 + k4) mod 3)`, uniform on six
//! classes. `k5` carries nothing about `y` and bits about trajectory identity.
//!
//! The moduli were fixed on simulated worlds before any estimator read any
//! cohort (`scripts/shadowbox_power.py --designs`, then the `id_design` study
//! of the full gate): with all five constants in `Z_6` the constant admitted
//! last adds about 0.15 bits about identity among the ~250 trajectories of one
//! split, and with `k5` in `Z_6` the gate lost sight of its weak planted
//! control by the fifth admission in one of two simulated worlds.

use rand::Rng;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

pub const M: u64 = 6;
pub const MODULI: [u64; 5] = [2, 3, 2, 3, 2];

/// A value `p` in `Z_6` with `(r + p) mod m == k`, uniform over the `6 / m`
/// such values. Uniform on `Z_6` and independent of `k` when `r` is uniform.
fn partner(rng: &mut ChaCha8Rng, k: u64, r: u64, m: u64) -> u64 {
    (k + m - r % m) % m + m * rng.random_range(0..M / m)
}

/// A value `p` in `Z_6` with `(r - p) mod m == k`, uniform over its lifts.
fn subtrahend(rng: &mut ChaCha8Rng, k: u64, r: u64, m: u64) -> u64 {
    (r % m + m - k) % m + m * rng.random_range(0..M / m)
}
pub const ATOMS_PER_TRAJECTORY: usize = 10;

/// Surface aliases: `WORDS_A[g]` are three interchangeable words for group `g`.
pub const WORDS_A: [[&str; 3]; 6] = [
    ["valve", "gate", "shutter"],
    ["rotor", "spindle", "impeller"],
    ["sensor", "probe", "gauge"],
    ["relay", "switch", "breaker"],
    ["pump", "compressor", "blower"],
    ["filter", "screen", "strainer"],
];
pub const WORDS_B: [[&str; 3]; 6] = [
    ["amber", "ochre", "saffron"],
    ["cobalt", "azure", "indigo"],
    ["crimson", "scarlet", "vermilion"],
    ["emerald", "jade", "viridian"],
    ["ivory", "pearl", "alabaster"],
    ["slate", "graphite", "charcoal"],
];
pub const TEMPLATES: [&str; 4] = [
    "Unit report: the {A} registered while the {B} marker held; status nominal.",
    "Shift log entry. {B} tag observed near the {A}; no further action.",
    "Inspection note: {A} checked, {B} band recorded, crew signed off.",
    "Routine pass. The {A} cycled once and the indicator showed {B}.",
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Shadow {
    pub id: String,
    /// `a0, a1, a2, a3, a4` then three nuisance columns, each integer + noise.
    pub table: [f64; 8],
    pub text: String,
    /// `deg, cyc, tri` then one nuisance count.
    pub graph: [u64; 4],
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Truth {
    pub id: String,
    pub group: String,
    pub k: [u64; 5],
    pub y: u64,
}

pub fn outcome(k: &[u64; 5]) -> u64 {
    3 * ((k[0] + k[2]) % 2) + ((k[1] + k[3]) % 3)
}

fn normal(rng: &mut ChaCha8Rng) -> f64 {
    let u1: f64 = rng.random::<f64>().max(f64::MIN_POSITIVE);
    let u2: f64 = rng.random::<f64>();
    (-2.0 * u1.ln()).sqrt() * (std::f64::consts::TAU * u2).cos()
}

/// Generates `trajectories * ATOMS_PER_TRAJECTORY` atoms. `prefix` namespaces
/// ids and groups so that two cohorts never collide.
pub fn generate(seed: u64, prefix: &str, trajectories: usize) -> (Vec<Shadow>, Vec<Truth>) {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut shadows = Vec::with_capacity(trajectories * ATOMS_PER_TRAJECTORY);
    let mut truths = Vec::with_capacity(trajectories * ATOMS_PER_TRAJECTORY);
    for t in 0..trajectories {
        let k: [u64; 5] = std::array::from_fn(|j| rng.random_range(0..MODULI[j]));
        let group = format!("{prefix}-traj-{t:05}");
        for i in 0..ATOMS_PER_TRAJECTORY {
            let id = format!("{prefix}-a{t:05}-{i:02}");
            let r: [u64; 5] = std::array::from_fn(|_| rng.random_range(0..M));
            let a = [
                r[0],
                r[1],
                partner(&mut rng, k[2], r[2], MODULI[2]),
                r[4],
                subtrahend(&mut rng, k[4], r[4], MODULI[4]),
            ];
            let graph = [
                partner(&mut rng, k[0], r[0], MODULI[0]),
                partner(&mut rng, k[1], r[1], MODULI[1]),
                partner(&mut rng, k[3], r[3], MODULI[3]),
                rng.random_range(0..M),
            ];
            let mut table = [0.0f64; 8];
            for (j, slot) in table.iter_mut().enumerate() {
                let base = if j < 5 { a[j] } else { rng.random_range(0..M) };
                *slot = base as f64 + 0.1 * normal(&mut rng);
            }
            let word_a = WORDS_A[r[2] as usize][rng.random_range(0..3)];
            let word_b = WORDS_B[r[3] as usize][rng.random_range(0..3)];
            let text = TEMPLATES[rng.random_range(0..TEMPLATES.len())]
                .replace("{A}", word_a)
                .replace("{B}", word_b);
            shadows.push(Shadow { id: id.clone(), table, text, graph });
            truths.push(Truth { id, group: group.clone(), k, y: outcome(&k) });
        }
    }
    (shadows, truths)
}
