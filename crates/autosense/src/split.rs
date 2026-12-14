//! Lineage-grouped four-way split and its SHA-256 seal.
//!
//! A group (trajectory, repo+issue, generator seed) never straddles splits:
//! the split is a pure function of `(seed, group)`.

use crate::contract::MIN_SAMPLES;
use crate::error::{Code, Refusal, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Split {
    DesignTrain,
    DesignSelect,
    EvalCertify,
    SealedFinal,
}

impl Split {
    pub const ALL: [Split; 4] =
        [Split::DesignTrain, Split::DesignSelect, Split::EvalCertify, Split::SealedFinal];

    pub fn as_str(self) -> &'static str {
        match self {
            Split::DesignTrain => "design-train",
            Split::DesignSelect => "design-select",
            Split::EvalCertify => "eval-certify",
            Split::SealedFinal => "sealed-final",
        }
    }

    pub fn parse(s: &str) -> Result<Split> {
        Split::ALL.into_iter().find(|v| v.as_str() == s).ok_or_else(|| {
            Refusal::new(
                Code::ErrValidation,
                format!("unknown split '{s}'"),
                "use design-train, design-select, eval-certify or sealed-final",
            )
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AtomRef {
    pub id: String,
    pub group: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SplitSeal {
    pub n_atoms: u64,
    pub n_groups: u64,
    /// SHA-256 over the sorted atom ids of this split, each followed by `\n`.
    pub ids_sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SealManifest {
    pub dataset: String,
    pub seed: String,
    pub n_atoms: u64,
    pub n_groups: u64,
    pub splits: BTreeMap<String, SplitSeal>,
    /// SHA-256 of this manifest serialised with this field empty.
    pub manifest_sha256: String,
}

/// 40% / 20% / 20% / 20% of groups, by hash. Deterministic in `(seed, group)`.
pub fn assign(seed: &str, group: &str) -> Split {
    let mut h = Sha256::new();
    h.update(b"autosense.split.v1\x1f");
    h.update(seed.as_bytes());
    h.update([0x1f]);
    h.update(group.as_bytes());
    let d = h.finalize();
    let mut first = [0u8; 8];
    first.copy_from_slice(&d[..8]);
    match u64::from_be_bytes(first) % 10_000 {
        0..4_000 => Split::DesignTrain,
        4_000..6_000 => Split::DesignSelect,
        6_000..8_000 => Split::EvalCertify,
        _ => Split::SealedFinal,
    }
}

fn invalid(message: String, remediation: &str) -> Refusal {
    Refusal::new(Code::ErrValidation, message, remediation)
}

pub(crate) fn manifest_digest(m: &SealManifest) -> Result<String> {
    let mut blank = m.clone();
    blank.manifest_sha256 = String::new();
    let bytes = serde_json::to_vec(&blank)
        .map_err(|e| invalid(format!("manifest not serialisable: {e}"), "report this defect"))?;
    Ok(hex::encode(Sha256::digest(&bytes)))
}

/// Assigns every atom to a split and seals the result.
pub fn seal(
    dataset: &str,
    seed: &str,
    atoms: &[AtomRef],
) -> Result<(SealManifest, BTreeMap<String, Split>)> {
    seal_held_out(dataset, seed, atoms, &[])
}

/// The suffix a seed must carry when packages are held out, so the manifest records them.
pub fn held_out_suffix(packages: &[String]) -> String {
    format!("|held-out={}", packages.join(","))
}

/// As `seal`, but every lineage group of a held-out package (a group named `package::...`) goes to
/// Sealed-Final whatever its hash. No design or calibration split then holds any row of those packages.
/// The seed must end with `held_out_suffix(packages)`: the manifest stores the seed, so it stores the list.
pub fn seal_held_out(
    dataset: &str,
    seed: &str,
    atoms: &[AtomRef],
    held_out: &[String],
) -> Result<(SealManifest, BTreeMap<String, Split>)> {
    if !held_out.is_empty() {
        let mut sorted = held_out.to_vec();
        sorted.sort();
        sorted.dedup();
        if sorted != held_out || held_out.iter().any(|p| p.trim().is_empty() || p.contains(',') || p.contains("::")) {
            return Err(invalid("held-out packages must be sorted, unique, non-blank names".into(), "pass them sorted"));
        }
        if !seed.ends_with(&held_out_suffix(held_out)) {
            return Err(invalid("the seed does not name the held-out packages".into(), "end the seed with |held-out=<the same comma-separated list>"));
        }
    }
    let forced = |group: &str| held_out.iter().any(|p| group.strip_prefix(p.as_str()).is_some_and(|rest| rest.starts_with("::")));
    if dataset.trim().is_empty() || seed.trim().is_empty() {
        return Err(invalid("dataset and seed must be non-blank".into(), "name both"));
    }
    let mut assignment = BTreeMap::new();
    let mut ids: BTreeMap<Split, BTreeSet<&str>> = BTreeMap::new();
    let mut groups: BTreeMap<Split, BTreeSet<&str>> = BTreeMap::new();
    for a in atoms {
        if a.id.trim().is_empty() || a.group.trim().is_empty() {
            return Err(invalid(
                format!("atom '{}' has a blank id or lineage group", a.id),
                "every atom needs an id and the lineage group it must stay with",
            ));
        }
        let s = if forced(&a.group) { Split::SealedFinal } else { assign(seed, &a.group) };
        if assignment.insert(a.id.clone(), s).is_some() {
            return Err(invalid(
                format!("duplicate atom id '{}'", a.id),
                "atom ids must be unique within a dataset",
            ));
        }
        ids.entry(s).or_default().insert(&a.id);
        groups.entry(s).or_default().insert(&a.group);
    }
    let mut splits = BTreeMap::new();
    let mut all_groups = BTreeSet::new();
    for s in Split::ALL {
        let split_ids = ids.remove(&s).unwrap_or_default();
        let split_groups = groups.remove(&s).unwrap_or_default();
        if split_ids.len() < MIN_SAMPLES {
            return Err(invalid(
                format!(
                    "split {} has {} atoms, below the {MIN_SAMPLES}-sample floor",
                    s.as_str(),
                    split_ids.len()
                ),
                "collect more lineage groups; a split below the floor supports no estimator",
            ));
        }
        let mut h = Sha256::new();
        for id in &split_ids {
            h.update(id.as_bytes());
            h.update(b"\n");
        }
        for g in &split_groups {
            if !all_groups.insert(*g) {
                return Err(invalid(
                    format!("lineage group '{g}' straddles splits"),
                    "report this defect; assignment must be a function of the group",
                ));
            }
        }
        splits.insert(
            s.as_str().to_owned(),
            SplitSeal {
                n_atoms: split_ids.len() as u64,
                n_groups: split_groups.len() as u64,
                ids_sha256: hex::encode(h.finalize()),
            },
        );
    }
    let mut manifest = SealManifest {
        dataset: dataset.to_owned(),
        seed: seed.to_owned(),
        n_atoms: atoms.len() as u64,
        n_groups: all_groups.len() as u64,
        splits,
        manifest_sha256: String::new(),
    };
    manifest.manifest_sha256 = manifest_digest(&manifest)?;
    Ok((manifest, assignment))
}
