//! Persisting a seal, reading a split under a role, and the single-use
//! opening of Sealed-Final.

use crate::access::{Role, authorize};
use crate::error::{Code, Refusal, Result, corrupt};
use crate::ledger::{EntryKind, Ledger};
use crate::split::{AtomRef, SealManifest, Split, manifest_digest, seal};
use crate::store::{Cf, Store};
use serde_json::json;
use std::collections::BTreeMap;

fn atom_key(dataset: &str, id: &str) -> Vec<u8> {
    format!("{dataset}\x1f{id}").into_bytes()
}

fn consumed_key(dataset: &str) -> Vec<u8> {
    format!("consumed\x1f{dataset}").into_bytes()
}

/// Writes the manifest, the atom-to-split map and a ledger entry atomically.
/// A dataset can be sealed once; re-sealing would launder the split.
pub fn persist_seal(
    store: &Store,
    manifest: &SealManifest,
    assignment: &BTreeMap<String, Split>,
) -> Result<()> {
    if store.get(Cf::SplitSeals, manifest.dataset.as_bytes())?.is_some() {
        return Err(Refusal::new(
            Code::ErrValidation,
            format!("dataset '{}' is already sealed", manifest.dataset),
            "a sealed dataset is not re-split; register a new dataset id instead",
        ));
    }
    let mut batch = store.batch();
    let bytes = serde_json::to_vec(manifest).map_err(|e| corrupt("encode manifest", e))?;
    batch.put(Cf::SplitSeals, manifest.dataset.as_bytes(), &bytes)?;
    for (id, split) in assignment {
        batch.put(Cf::AtomSplits, &atom_key(&manifest.dataset, id), split.as_str().as_bytes())?;
    }
    Ledger::new(store).stage(
        &mut batch,
        EntryKind::SplitSealed,
        &manifest.dataset,
        json!({ "manifest_sha256": manifest.manifest_sha256, "n_atoms": manifest.n_atoms }),
    )?;
    batch.commit()
}

pub fn load_manifest(store: &Store, dataset: &str) -> Result<SealManifest> {
    let bytes = store.get(Cf::SplitSeals, dataset.as_bytes())?.ok_or_else(|| {
        Refusal::new(
            Code::ErrValidation,
            format!("dataset '{dataset}' has no seal"),
            "run seal-splits before any stage reads this dataset",
        )
    })?;
    let manifest: SealManifest =
        serde_json::from_slice(&bytes).map_err(|e| corrupt("decode manifest", e))?;
    if manifest_digest(&manifest)? != manifest.manifest_sha256 {
        return Err(Refusal::new(
            Code::ErrSealMismatch,
            format!("stored manifest for '{dataset}' does not hash to its own seal"),
            "the store was altered after sealing; do not use it",
        ));
    }
    Ok(manifest)
}

fn ids_in(store: &Store, dataset: &str, split: Split) -> Result<Vec<String>> {
    let prefix = format!("{dataset}\x1f");
    let mut out = Vec::new();
    for (k, v) in store.rows(Cf::AtomSplits)? {
        let key = String::from_utf8(k).map_err(|e| corrupt("atom key", e))?;
        if let Some(id) = key.strip_prefix(&prefix)
            && v == split.as_str().as_bytes()
        {
            out.push(id.to_owned());
        }
    }
    Ok(out)
}

/// The atom ids of `split`, if `role` may see them.
pub fn read_split(store: &Store, dataset: &str, role: Role, split: Split) -> Result<Vec<String>> {
    authorize(role, split)?;
    load_manifest(store, dataset)?;
    ids_in(store, dataset, split)
}

pub fn is_consumed(store: &Store, dataset: &str) -> Result<bool> {
    Ok(store.get(Cf::SealedVerdicts, &consumed_key(dataset))?.is_some())
}

/// The Sealed-Final ids of a seal that has already been spent. A seal that is
/// still closed is refused, so this can never be the first look at it.
pub fn spent_sealed_ids(store: &Store, dataset: &str) -> Result<Vec<String>> {
    load_manifest(store, dataset)?;
    if !is_consumed(store, dataset)? {
        return Err(Refusal::new(
            Code::ErrValidation,
            format!("Sealed-Final of '{dataset}' has not been opened"),
            "only open-sealed-test may open a seal; this reads a spent one",
        ));
    }
    ids_in(store, dataset, Split::SealedFinal)
}

/// Opens Sealed-Final once. The `CONSUMED` flag and its ledger entry are
/// committed before any sealed atom id is returned.
pub fn open_sealed(
    store: &Store,
    dataset: &str,
    atoms: &[AtomRef],
    confirm_single_use: bool,
) -> Result<Vec<String>> {
    if !confirm_single_use {
        return Err(Refusal::new(
            Code::ErrValidation,
            "open-sealed-test requires explicit single-use confirmation",
            "pass --confirm-single-use only when every arm is frozen",
        ));
    }
    let manifest = load_manifest(store, dataset)?;
    if is_consumed(store, dataset)? {
        return Err(Refusal::new(
            Code::ErrSealedAlreadyConsumed,
            format!("Sealed-Final of '{dataset}' was already opened"),
            "a consumed sealed split is never reused; register a fresh sealed cohort",
        ));
    }
    let (recomputed, _) = seal(dataset, &manifest.seed, atoms)?;
    if recomputed.manifest_sha256 != manifest.manifest_sha256 {
        return Err(Refusal::new(
            Code::ErrSealMismatch,
            format!("atoms presented for '{dataset}' do not reproduce the sealed manifest"),
            "present exactly the atoms that were sealed at t=0",
        ));
    }
    let mut batch = store.batch();
    batch.put(Cf::SealedVerdicts, &consumed_key(dataset), manifest.manifest_sha256.as_bytes())?;
    Ledger::new(store).stage(
        &mut batch,
        EntryKind::SealedOpened,
        dataset,
        json!({ "manifest_sha256": manifest.manifest_sha256 }),
    )?;
    batch.commit()?;
    ids_in(store, dataset, Split::SealedFinal)
}
