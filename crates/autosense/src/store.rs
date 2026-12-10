//! The RocksDB store. Writers create it; readers must never create it.

use crate::error::{Code, Refusal, Result, corrupt, io};
use rocksdb::{DB, IteratorMode, Options, WriteBatch};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cf {
    SplitSeals,
    AtomSplits,
    OracleAudits,
    Collisions,
    Proposals,
    AssayLedger,
    SealedVerdicts,
}

impl Cf {
    pub const ALL: [Cf; 7] = [
        Cf::SplitSeals,
        Cf::AtomSplits,
        Cf::OracleAudits,
        Cf::Collisions,
        Cf::Proposals,
        Cf::AssayLedger,
        Cf::SealedVerdicts,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Cf::SplitSeals => "dj_split_seals",
            Cf::AtomSplits => "dj_atom_splits",
            Cf::OracleAudits => "dj_oracle_audits",
            Cf::Collisions => "dj_collisions",
            Cf::Proposals => "dj_proposals",
            Cf::AssayLedger => "dj_assay_ledger",
            Cf::SealedVerdicts => "dj_sealed_verdicts",
        }
    }
}

pub struct Store {
    db: DB,
    read_only: bool,
}

impl Store {
    /// Opens for writing, creating the store and its column families if absent.
    pub fn open_rw(path: &Path) -> Result<Self> {
        let mut opts = Options::default();
        opts.create_if_missing(true);
        opts.create_missing_column_families(true);
        let db = DB::open_cf(&opts, path, Cf::ALL.map(Cf::name))
            .map_err(|e| io("open store for writing", e))?;
        Ok(Self { db, read_only: false })
    }

    /// Opens an existing store read-only. Never creates a file or directory.
    pub fn open_ro(path: &Path) -> Result<Self> {
        if !path.join("CURRENT").is_file() {
            return Err(Refusal::new(
                Code::ErrStoreMissing,
                format!("no store at {}", path.display()),
                "point at an existing store; a read-only path does not create one",
            ));
        }
        let db = DB::open_cf_for_read_only(&Options::default(), path, Cf::ALL.map(Cf::name), false)
            .map_err(|e| corrupt("open store read-only", e))?;
        Ok(Self { db, read_only: true })
    }

    pub fn is_read_only(&self) -> bool {
        self.read_only
    }

    fn handle(&self, cf: Cf) -> Result<&rocksdb::ColumnFamily> {
        self.db
            .cf_handle(cf.name())
            .ok_or_else(|| corrupt("column family", format!("{} is absent", cf.name())))
    }

    pub fn get(&self, cf: Cf, key: &[u8]) -> Result<Option<Vec<u8>>> {
        self.db.get_cf(self.handle(cf)?, key).map_err(|e| corrupt("read", e))
    }

    pub fn batch(&self) -> Batch<'_> {
        Batch { store: self, inner: WriteBatch::default() }
    }

    /// All rows of a column family in key order.
    pub fn rows(&self, cf: Cf) -> Result<Vec<(Vec<u8>, Vec<u8>)>> {
        let mut out = Vec::new();
        for item in self.db.iterator_cf(self.handle(cf)?, IteratorMode::Start) {
            let (k, v) = item.map_err(|e| corrupt("iterate", e))?;
            out.push((k.into_vec(), v.into_vec()));
        }
        Ok(out)
    }

    pub fn last(&self, cf: Cf) -> Result<Option<(Vec<u8>, Vec<u8>)>> {
        match self.db.iterator_cf(self.handle(cf)?, IteratorMode::End).next() {
            None => Ok(None),
            Some(item) => {
                let (k, v) = item.map_err(|e| corrupt("iterate", e))?;
                Ok(Some((k.into_vec(), v.into_vec())))
            }
        }
    }

    pub fn count(&self, cf: Cf) -> Result<u64> {
        Ok(self.rows(cf)?.len() as u64)
    }
}

/// An atomic group of writes.
pub struct Batch<'a> {
    store: &'a Store,
    inner: WriteBatch,
}

impl Batch<'_> {
    pub fn put(&mut self, cf: Cf, key: &[u8], value: &[u8]) -> Result<()> {
        self.inner.put_cf(self.store.handle(cf)?, key, value);
        Ok(())
    }

    pub fn commit(self) -> Result<()> {
        if self.store.read_only {
            return Err(Refusal::new(
                Code::ErrValidation,
                "write attempted on a store opened read-only",
                "use the writer binary for mutations",
            ));
        }
        self.store.db.write(self.inner).map_err(|e| io("commit batch", e))
    }
}
