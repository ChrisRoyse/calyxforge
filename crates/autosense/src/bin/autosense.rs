//! Writer CLI. Refusals go to stderr as JSON with exit status 2.

use autosense::error::{Code, Refusal, Result};
use autosense::ledger::Ledger;
use autosense::sealed::{open_sealed, persist_seal, read_split};
use autosense::split::{AtomRef, Split, seal_held_out};
use autosense::train_gate::{GateInput, train_gate_bounded};
use autosense::{Role, Store};
use clap::{Parser, Subcommand, ValueEnum};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "autosense", about = "AutoSense harness (writer)")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Clone, Copy, ValueEnum)]
enum RoleArg {
    Proposer,
    Selector,
    Certifier,
}

#[derive(Subcommand)]
enum Cmd {
    /// Assign atoms to the four splits by lineage group and seal them.
    SealSplits {
        #[arg(long)]
        store: PathBuf,
        #[arg(long)]
        dataset: String,
        /// JSON lines: {"id": "...", "group": "..."}
        #[arg(long)]
        atoms: PathBuf,
        #[arg(long)]
        seed: String,
        /// Packages whose every function goes to Sealed-Final (comma-separated, sorted). The seed must end
        /// with `|held-out=<this list>`.
        #[arg(long, value_delimiter = ',')]
        held_out: Vec<String>,
    },
    /// Judge a raw oracle record (repeatability, base suites, and with
    /// --mutation-check whether each function's suite notices a broken body)
    /// and persist one audit per atom in dj_oracle_audits.
    AuditOracle {
        #[arg(long)]
        store: PathBuf,
        #[arg(long)]
        dataset: String,
        /// Directory written by code/oracle.py.
        #[arg(long)]
        runs: PathBuf,
        #[arg(long, default_value_t = 3)]
        docker_repeats: usize,
        #[arg(long)]
        mutation_check: bool,
        /// Per-atom audits as JSON lines.
        #[arg(long)]
        out: PathBuf,
    },
    /// List the atom ids of one split, if the role may read it.
    ReadSplit {
        #[arg(long)]
        store: PathBuf,
        #[arg(long)]
        dataset: String,
        #[arg(long, value_enum)]
        role: RoleArg,
        #[arg(long)]
        split: String,
    },
    /// Spend one Eval-Certify shot for a candidate.
    ReserveEvalShot {
        #[arg(long)]
        store: PathBuf,
        #[arg(long)]
        candidate: String,
    },
    /// Open Sealed-Final. Irreversible.
    OpenSealedTest {
        #[arg(long)]
        store: PathBuf,
        #[arg(long)]
        dataset: String,
        #[arg(long)]
        atoms: PathBuf,
        #[arg(long)]
        confirm_single_use: bool,
    },
    /// Refuse to start a run unless the declared VRAM is free.
    GpuPreflight {
        #[arg(long)]
        need_mib: u64,
    },
    /// Evaluate the training gate. Fails closed.
    TrainGated {
        #[arg(long)]
        admitted_senses: usize,
        #[arg(long)]
        certified_bits: f64,
        #[arg(long)]
        anchor_entropy: f64,
        #[arg(long)]
        classes: usize,
        /// Source of the anchor; blank means ungrounded.
        #[arg(long, default_value = "")]
        anchor_source: String,
        #[arg(long, default_value_t = f64::NAN)]
        anchor_confidence: f64,
        /// Enter the bounded-error regime: the largest error probability
        /// accepted. Without it the gate is strict.
        #[arg(long)]
        accept_error_ceiling: Option<f64>,
    },
}

fn read_atoms(path: &Path) -> Result<Vec<AtomRef>> {
    let text = std::fs::read_to_string(path).map_err(|e| {
        Refusal::new(Code::ErrIo, format!("read {}: {e}", path.display()), "check the atoms path")
    })?;
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .enumerate()
        .map(|(i, l)| {
            serde_json::from_str(l).map_err(|e| {
                Refusal::new(
                    Code::ErrValidation,
                    format!("atoms line {}: {e}", i + 1),
                    "each line must be {\"id\": ..., \"group\": ...}",
                )
            })
        })
        .collect()
}

fn run(cli: Cli) -> Result<Value> {
    match cli.cmd {
        Cmd::AuditOracle { store, dataset, runs, docker_repeats, mutation_check, out } => {
            let (audits, summary) = autosense::oracle::audit(&runs, docker_repeats, mutation_check)?;
            let store = Store::open_rw(&store)?;
            autosense::oracle::persist(&store, &dataset, &audits)?;
            let body: String = audits.iter().map(|a| serde_json::to_string(a).unwrap_or_default() + "
").collect();
            std::fs::write(&out, body).map_err(|e| Refusal::new(Code::ErrIo, format!("write {}: {e}", out.display()), "check the path"))?;
            Ledger::new(&store).append(autosense::EntryKind::Note, "audit-oracle", json!({ "dataset": dataset, "summary": summary }))?;
            Ok(json!({ "status": "audited", "dataset": dataset, "summary": summary, "audits": out }))
        }
        Cmd::SealSplits { store, dataset, atoms, seed, held_out } => {
            // An atom that names an oracle is sealed only with a valid audit on record.
            let declared = std::fs::read_to_string(&atoms).unwrap_or_default().lines().any(|l| serde_json::from_str::<Value>(l).is_ok_and(|v| v["oracle"].is_string()));
            let atoms = read_atoms(&atoms)?;
            let store = Store::open_rw(&store)?;
            // Before anything else: an anchor from a bad oracle is refused whatever the cohort's size.
            if declared {
                autosense::oracle::require_valid(&store, &dataset, &atoms.iter().map(|a| a.id.clone()).collect::<Vec<_>>())?;
            }
            let (manifest, assignment) = seal_held_out(&dataset, &seed, &atoms, &held_out)?;
            persist_seal(&store, &manifest, &assignment)?;
            Ok(json!({ "status": "sealed", "manifest": manifest }))
        }
        Cmd::ReadSplit { store, dataset, role, split } => {
            let role = match role {
                RoleArg::Proposer => Role::Proposer,
                RoleArg::Selector => Role::Selector,
                RoleArg::Certifier => Role::Certifier,
            };
            let split = Split::parse(&split)?;
            autosense::authorize(role, split)?;
            let store = Store::open_ro(&store)?;
            let ids = read_split(&store, &dataset, role, split)?;
            Ok(json!({ "split": split.as_str(), "n_atoms": ids.len(), "ids": ids }))
        }
        Cmd::ReserveEvalShot { store, candidate } => {
            let store = Store::open_rw(&store)?;
            let entry = Ledger::new(&store).reserve_eval_shot(&candidate)?;
            Ok(json!({ "status": "reserved", "entry": entry }))
        }
        Cmd::OpenSealedTest { store, dataset, atoms, confirm_single_use } => {
            let atoms = read_atoms(&atoms)?;
            let store = Store::open_rw(&store)?;
            let ids = open_sealed(&store, &dataset, &atoms, confirm_single_use)?;
            Ok(json!({ "status": "consumed", "n_atoms": ids.len(), "ids": ids }))
        }
        Cmd::GpuPreflight { need_mib } => {
            let snap = autosense::gpu::snapshot()?;
            autosense::gpu::require_free(&snap, need_mib)?;
            Ok(json!({ "status": "fits", "need_mib": need_mib, "free_mib": snap.free_mib(), "gpu": snap }))
        }
        Cmd::TrainGated {
            admitted_senses,
            certified_bits,
            anchor_entropy,
            classes,
            anchor_source,
            anchor_confidence,
            accept_error_ceiling,
        } => {
            let grounded = !anchor_source.trim().is_empty()
                && anchor_confidence.is_finite()
                && anchor_confidence > 0.0
                && anchor_confidence <= 1.0;
            let outcome = train_gate_bounded(
                GateInput {
                    anchor_grounded: grounded,
                    admitted_senses,
                    certified_bits_lower: certified_bits,
                    anchor_entropy_bits: anchor_entropy,
                    n_classes: classes,
                },
                accept_error_ceiling,
            )?;
            Ok(json!({ "status": "unlocked", "gate": outcome }))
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
