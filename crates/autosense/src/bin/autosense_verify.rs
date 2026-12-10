//! Read-only verifier. A separate binary from the writer; it opens stores
//! read-only and can never create or repair one.

use autosense::error::{Code, Refusal, Result};
use autosense::ledger::Ledger;
use autosense::sealed::{is_consumed, load_manifest};
use autosense::split::{AtomRef, seal};
use autosense::{Cf, Store};
use clap::{Parser, Subcommand};
use serde_json::{Map, Value, json};
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "autosense-verify", about = "AutoSense read-only verifier")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Row counts per column family.
    Counts {
        #[arg(long)]
        store: PathBuf,
        /// Report db_exists=false with zero counts for a store that is absent.
        #[arg(long)]
        allow_missing: bool,
    },
    /// Re-walk the ledger hash chain.
    VerifyChain {
        #[arg(long)]
        store: PathBuf,
    },
    /// Print every ledger entry, oldest first, after verifying the chain.
    Ledger {
        #[arg(long)]
        store: PathBuf,
    },
    /// Recompute a dataset's seal from its atoms and compare.
    VerifySeal {
        #[arg(long)]
        store: PathBuf,
        #[arg(long)]
        dataset: String,
        #[arg(long)]
        atoms: PathBuf,
    },
}

fn run(cli: Cli) -> Result<Value> {
    match cli.cmd {
        Cmd::Counts { store, allow_missing } => {
            let opened = match Store::open_ro(&store) {
                Ok(s) => Some(s),
                Err(r) if allow_missing && r.code == Code::ErrStoreMissing => None,
                Err(r) => return Err(r),
            };
            let mut counts = Map::new();
            for cf in Cf::ALL {
                let n = match &opened {
                    Some(s) => s.count(cf)?,
                    None => 0,
                };
                counts.insert(cf.name().to_owned(), json!(n));
            }
            Ok(json!({ "db_exists": opened.is_some(), "counts": counts }))
        }
        Cmd::VerifyChain { store } => {
            let store = Store::open_ro(&store)?;
            let ledger = Ledger::new(&store);
            let n = ledger.verify_chain()?;
            let (_, head) = ledger.head()?;
            Ok(json!({
                "status": "unbroken",
                "entries": n,
                "head": head,
                "eval_shots_used": ledger.eval_shots_used()?,
            }))
        }
        Cmd::Ledger { store } => {
            let store = Store::open_ro(&store)?;
            let ledger = autosense::Ledger::new(&store);
            ledger.verify_chain()?;
            Ok(json!({ "status": "unbroken", "entries": ledger.entries()? }))
        }
        Cmd::VerifySeal { store, dataset, atoms } => {
            let text = std::fs::read_to_string(&atoms).map_err(|e| {
                Refusal::new(Code::ErrIo, format!("read {}: {e}", atoms.display()), "check the path")
            })?;
            let atoms: Vec<AtomRef> = text
                .lines()
                .filter(|l| !l.trim().is_empty())
                .map(serde_json::from_str)
                .collect::<std::result::Result<_, _>>()
                .map_err(|e| Refusal::new(Code::ErrValidation, format!("atoms: {e}"), "fix the file"))?;
            let store = Store::open_ro(&store)?;
            let stored = load_manifest(&store, &dataset)?;
            let (recomputed, _) = seal(&dataset, &stored.seed, &atoms)?;
            if recomputed != stored {
                return Err(Refusal::new(
                    Code::ErrSealMismatch,
                    format!("recomputed seal {} differs from stored {}", recomputed.manifest_sha256, stored.manifest_sha256),
                    "the atoms or the store changed after sealing",
                ));
            }
            Ok(json!({
                "status": "seal_matches",
                "manifest_sha256": stored.manifest_sha256,
                "sealed_consumed": is_consumed(&store, &dataset)?,
                "splits": stored.splits,
            }))
        }
    }
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(v) => {
            println!("{v}");
            ExitCode::SUCCESS
        }
        Err(r) => {
            eprintln!("{}", serde_json::to_string(&r).unwrap_or_else(|_| r.to_string()));
            ExitCode::from(2)
        }
    }
}
