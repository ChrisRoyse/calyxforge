//! AutoSense harness: typed refusals, split sealing, the multiplicity ledger,
//! the single-use sealed split and the training gate.
//!
//! Contract constants live in [`contract`] and are never tuned toward a gate.

pub mod access;
pub mod contract;
pub mod error;
pub mod gpu;
pub mod ledger;
pub mod oracle;
pub mod sealed;
pub mod selective;
pub mod split;
pub mod store;
pub mod train_gate;

pub use access::{Role, authorize};
pub use error::{Code, Refusal, Result};
pub use ledger::{EntryKind, Ledger, LedgerEntry};
pub use split::{AtomRef, SealManifest, Split, SplitSeal, assign, seal};
pub use store::{Cf, Store};
