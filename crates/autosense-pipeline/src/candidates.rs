//! Candidate transforms as frozen, hash-pinned data, and their readings.

use crate::cohort::Cohort;
use crate::dsl::Spec;
use autosense::error::{Code, Refusal, Result};
use autosense::split::Split;
use autosense_assay::mat::Mat;
use rand::Rng;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Source {
    /// A typed expression, evaluated here.
    Dsl { spec: Spec },
    /// Readings computed by a frozen model outside this process: `file` holds
    /// little-endian `f32` rows of width `cols`, in the order of `ids_file`
    /// (one atom id per line). `determinism` holds the digests of two
    /// separate inference runs.
    Embedding {
        name: String,
        track: String,
        signal_kind: String,
        file: String,
        ids_file: String,
        cols: usize,
        sha256: String,
        model_sha256: String,
        determinism: [String; 2],
        /// SHA-256 of `ids_file`. Absent in records written before 2026-12;
        /// when present, a reading whose row order file has changed is refused.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ids_sha256: Option<String>,
    },
}

pub const PROJECTION_SEED: u64 = 0x5167_4A4C;

impl Source {
    pub fn name(&self) -> &str {
        match self {
            Source::Dsl { spec } => &spec.name,
            Source::Embedding { name, .. } => name,
        }
    }

    pub fn track(&self) -> &str {
        match self {
            Source::Dsl { spec } => &spec.track,
            Source::Embedding { track, .. } => track,
        }
    }

    pub fn sha256(&self) -> String {
        match self {
            Source::Dsl { spec } => spec.sha256(),
            Source::Embedding { sha256, .. } => sha256.clone(),
        }
    }

    /// Under the papers' rule a deterministic transform of explicit fields is
    /// a ruler, not a sense; only a learned encoder counts as a sense. Both
    /// counts are reported (owner ruling T2).
    pub fn signal_kind(&self) -> &str {
        match self {
            Source::Dsl { .. } => "deterministic_transform",
            Source::Embedding { signal_kind, .. } => signal_kind,
        }
    }

    /// The reading over the cohort's rows. Only rows of the cohort are taken
    /// from an embedding file, so a role never receives another split's rows.
    pub fn reading(&self, cohort: &Cohort, base: &Path) -> Result<Mat> {
        let m = match self {
            Source::Dsl { spec } => spec.reading(&cohort.atoms),
            Source::Embedding { file, ids_file, cols, sha256, determinism, name, ids_sha256, .. } => {
                let bad = |m: String| Refusal::new(Code::ErrSyntaxOrSandbox, format!("candidate '{name}': {m}"), "re-emit the candidate");
                if determinism[0] != determinism[1] {
                    return Err(Refusal::new(
                        Code::ErrNondeterministicTransform,
                        format!("candidate '{name}': two inference runs differ"),
                        "a transform must be a pure function of the atom",
                    ));
                }
                let bytes = std::fs::read(base.join(file)).map_err(|e| bad(e.to_string()))?;
                if hex::encode(Sha256::digest(&bytes)) != *sha256 {
                    return Err(Refusal::new(Code::ErrSealMismatch, format!("candidate '{name}': reading file does not match its pinned hash"), "do not use it"));
                }
                let ids = std::fs::read_to_string(base.join(ids_file)).map_err(|e| bad(e.to_string()))?;
                if ids_sha256.as_ref().is_some_and(|h| hex::encode(Sha256::digest(ids.as_bytes())) != *h) {
                    return Err(Refusal::new(Code::ErrSealMismatch, format!("candidate '{name}': ids file does not match its pinned hash"), "do not use it"));
                }
                let at: HashMap<&str, usize> = ids.lines().enumerate().map(|(i, id)| (id.trim(), i)).collect();
                if bytes.len() != at.len() * cols * 4 {
                    return Err(bad("file size does not match ids x cols".into()));
                }
                let mut m = Mat::zeros(cohort.atoms.len(), *cols);
                for (r, a) in cohort.atoms.iter().enumerate() {
                    let i = *at.get(a.id.as_str()).ok_or_else(|| bad(format!("no reading for atom {}", a.id)))?;
                    for (j, v) in m.row_mut(r).iter_mut().enumerate() {
                        let o = (i * cols + j) * 4;
                        *v = f64::from(f32::from_le_bytes([bytes[o], bytes[o + 1], bytes[o + 2], bytes[o + 3]]));
                    }
                }
                project(&m, PROJECTION_SEED)
            }
        };
        degenerate(self.name(), &m)?;
        Ok(m)
    }
}

/// Bits paper §4.5: a dense reading is projected to
/// `d' = min(d, max(1, 2 * ceil(log2 n)))` dimensions with a seeded matrix of
/// independent signs scaled by `1 / sqrt(d')`.
pub fn project(m: &Mat, seed: u64) -> Mat {
    let target = (2 * (m.rows.max(2) as f64).log2().ceil() as usize).max(1);
    if m.cols <= target {
        return m.clone();
    }
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let scale = 1.0 / (target as f64).sqrt();
    let signs: Vec<f64> = (0..m.cols * target).map(|_| if rng.random::<bool>() { scale } else { -scale }).collect();
    let mut out = Mat::zeros(m.rows, target);
    for i in 0..m.rows {
        let r = m.row(i);
        for (j, v) in r.iter().enumerate() {
            for (t, o) in out.row_mut(i).iter_mut().enumerate() {
                *o += v * signs[j * target + t];
            }
        }
    }
    out
}

/// Refuses non-finite readings and readings in which no column varies.
pub fn degenerate(name: &str, m: &Mat) -> Result<()> {
    let refuse = |why: &str| Err(Refusal::new(Code::ErrSyntaxOrSandbox, format!("DEGENERATE_OUTPUT: candidate '{name}' {why}"), "emit a transform whose output varies and is finite"));
    if m.data.iter().any(|v| !v.is_finite()) {
        return refuse("has a non-finite value");
    }
    let varies = (0..m.cols).any(|j| (1..m.rows).any(|i| m.row(i)[j] != m.row(0)[j]));
    if !varies {
        return refuse("is constant");
    }
    Ok(())
}

/// Digest of the reading on the first 64 Design-Train rows, for the
/// determinism probe: two separate processes must print the same digest.
pub fn probe_digest(source: &Source, cohort: &Cohort, base: &Path) -> Result<String> {
    let m = source.reading(cohort, base)?;
    let mut h = Sha256::new();
    for i in cohort.rows(Split::DesignTrain).into_iter().take(64) {
        m.row(i).iter().for_each(|v| h.update(v.to_le_bytes()));
    }
    Ok(hex::encode(h.finalize()))
}
