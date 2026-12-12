//! Append-only, hash-chained assay ledger and the Eval-Certify shot budget.
//!
//! Every test that touches Eval-Certify is reserved here *before* it runs, so
//! a crashed or abandoned test still counts toward the family.

use crate::contract::{M_MAX, alpha_adj};
use crate::error::{Code, Refusal, Result, corrupt};
use crate::store::{Batch, Cf, Store};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

pub const GENESIS: &str = "0000000000000000000000000000000000000000000000000000000000000000";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntryKind {
    SplitSealed,
    DesignScreen,
    EvalCertifyShot,
    EvalCertifyResult,
    SealedOpened,
    Note,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LedgerEntry {
    pub seq: u64,
    pub prev_hash: String,
    pub kind: EntryKind,
    pub subject: String,
    pub payload: Value,
    pub hash: String,
}

fn entry_hash(seq: u64, prev: &str, kind: EntryKind, subject: &str, payload: &Value) -> Result<String> {
    let body = serde_json::to_vec(&(seq, prev, kind, subject, payload))
        .map_err(|e| corrupt("ledger entry not serialisable", e))?;
    Ok(hex::encode(Sha256::digest(&body)))
}

pub struct Ledger<'a> {
    store: &'a Store,
}

impl<'a> Ledger<'a> {
    /// The store this ledger writes to (for reads that go with a ledger step, such as the seal manifest).
    pub fn store(&self) -> &'a Store {
        self.store
    }

    pub fn new(store: &'a Store) -> Self {
        Self { store }
    }

    /// `(next sequence number, hash of the current head)`.
    pub fn head(&self) -> Result<(u64, String)> {
        match self.store.last(Cf::AssayLedger)? {
            None => Ok((0, GENESIS.to_owned())),
            Some((_, v)) => {
                let e: LedgerEntry =
                    serde_json::from_slice(&v).map_err(|e| corrupt("decode ledger head", e))?;
                Ok((e.seq + 1, e.hash))
            }
        }
    }

    /// Stages one entry into `batch`. The caller commits.
    pub fn stage(
        &self,
        batch: &mut Batch<'_>,
        kind: EntryKind,
        subject: &str,
        payload: Value,
    ) -> Result<LedgerEntry> {
        let (seq, prev_hash) = self.head()?;
        let hash = entry_hash(seq, &prev_hash, kind, subject, &payload)?;
        let entry =
            LedgerEntry { seq, prev_hash, kind, subject: subject.to_owned(), payload, hash };
        let bytes = serde_json::to_vec(&entry).map_err(|e| corrupt("encode ledger entry", e))?;
        batch.put(Cf::AssayLedger, &seq.to_be_bytes(), &bytes)?;
        Ok(entry)
    }

    pub fn append(&self, kind: EntryKind, subject: &str, payload: Value) -> Result<LedgerEntry> {
        let mut batch = self.store.batch();
        let entry = self.stage(&mut batch, kind, subject, payload)?;
        batch.commit()?;
        Ok(entry)
    }

    pub fn entries(&self) -> Result<Vec<LedgerEntry>> {
        self.store
            .rows(Cf::AssayLedger)?
            .into_iter()
            .map(|(_, v)| serde_json::from_slice(&v).map_err(|e| corrupt("decode ledger entry", e)))
            .collect()
    }

    /// Re-walks the chain. Returns the number of entries when unbroken.
    pub fn verify_chain(&self) -> Result<u64> {
        let mut prev = GENESIS.to_owned();
        let mut n = 0u64;
        for (key, value) in self.store.rows(Cf::AssayLedger)? {
            let e: LedgerEntry =
                serde_json::from_slice(&value).map_err(|e| corrupt("decode ledger entry", e))?;
            let expect = entry_hash(e.seq, &e.prev_hash, e.kind, &e.subject, &e.payload)?;
            if key != n.to_be_bytes() || e.seq != n || e.prev_hash != prev || e.hash != expect {
                return Err(Refusal::new(
                    Code::ErrLedgerChainBroken,
                    format!("ledger chain breaks at entry {n}"),
                    "treat every result after the break as unproven; restore the ledger",
                ));
            }
            prev = e.hash;
            n += 1;
        }
        Ok(n)
    }

    pub fn eval_shots_used(&self) -> Result<u64> {
        Ok(self.entries()?.iter().filter(|e| e.kind == EntryKind::EvalCertifyShot).count() as u64)
    }

    /// Spends one Eval-Certify shot for `candidate`, or refuses at the budget.
    pub fn reserve_eval_shot(&self, candidate: &str) -> Result<LedgerEntry> {
        let used = self.eval_shots_used()?;
        if used >= M_MAX {
            return Err(Refusal::new(
                Code::ErrMultiplicityBudgetExhausted,
                format!("{used} of {M_MAX} Eval-Certify shots are spent"),
                "report the result as it stands; the budget is not extended",
            ));
        }
        self.append(
            EntryKind::EvalCertifyShot,
            candidate,
            json!({ "shot": used + 1, "m_max": M_MAX, "alpha_adj": alpha_adj() }),
        )
    }
}
