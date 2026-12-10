//! AutoSense pipeline CLI: wake (propose), probe, sleep (screen + certify).

use autosense::access::Role;
use autosense::error::{Code, Refusal, Result};
use autosense::ledger::{EntryKind, Ledger};
use autosense::split::Split;
use autosense::store::{Cf, Store};
use autosense_pipeline::candidates::{Source, probe_digest};
use autosense_pipeline::cohort::Cohort;
use autosense_pipeline::gate::{PlantedTruth, Verdict};
use autosense_pipeline::search::track_b;
use autosense_pipeline::sleep::{Cand, Truths, certify, screen, sufficiency};
use clap::{Parser, Subcommand};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

#[derive(Parser)]
#[command(name = "autosense-run")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(clap::Args, Clone)]
struct Common {
    #[arg(long)]
    store: PathBuf,
    #[arg(long)]
    data: PathBuf,
    #[arg(long)]
    dataset: String,
}

#[derive(Subcommand)]
enum Cmd {
    /// Wake: search for candidate transforms on Design-Train only.
    ProposeWake {
        #[command(flatten)]
        common: Common,
        #[arg(long)]
        arm: String,
        #[arg(long, default_value_t = 32)]
        budget: usize,
        #[arg(long)]
        out: PathBuf,
        /// Role to load data as. Anything but `proposer` on a split beyond
        /// Design-Train is refused; the flag exists so that refusal can be shown.
        #[arg(long, default_value = "design-train")]
        split: String,
    },
    /// Print the determinism digest of one proposal (run twice, compare).
    Probe {
        #[command(flatten)]
        common: Common,
        #[arg(long)]
        proposal: PathBuf,
    },
    /// Arm 2: what a fixed panel of instruments carries, on Design-Select.
    /// Spends no Eval-Certify shot and seats nothing.
    BaselineVerdict {
        #[command(flatten)]
        common: Common,
        #[arg(long)]
        proposals: PathBuf,
        #[arg(long)]
        report: PathBuf,
    },
    /// Sleep: sandbox checks, Design-Select screen, Eval-Certify certification.
    AssaySleep {
        #[command(flatten)]
        common: Common,
        #[arg(long)]
        proposals: PathBuf,
        /// Panel file; created if absent, extended if present.
        #[arg(long)]
        panel: PathBuf,
        /// JSON with `outcome` and `identity` outputs of scripts/planted_truth.py.
        #[arg(long)]
        planted_truth: PathBuf,
        #[arg(long)]
        report: PathBuf,
    },
}

fn io(e: impl std::fmt::Display) -> Refusal {
    Refusal::new(Code::ErrIo, e.to_string(), "inspect the path and retry")
}

fn read_json(path: &Path) -> Result<Value> {
    serde_json::from_slice(&std::fs::read(path).map_err(io)?).map_err(|e| Refusal::new(Code::ErrValidation, format!("{}: {e}", path.display()), "fix the file"))
}

fn load_sources(dir: &Path) -> Result<Vec<Source>> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir).map_err(io)?.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "json")).collect();
    files.sort();
    files
        .iter()
        .map(|f| serde_json::from_value(read_json(f)?["source"].clone()).map_err(|e| Refusal::new(Code::ErrSyntaxOrSandbox, format!("{}: {e}", f.display()), "re-emit the proposal")))
        .collect()
}

fn truth(v: &Value) -> Result<PlantedTruth> {
    let f = |k: &str| v[k].as_f64().ok_or_else(|| Refusal::new(Code::ErrValidation, format!("planted truth lacks {k}"), "run scripts/planted_truth.py"));
    Ok(PlantedTruth { weak_bits: f("weak_bits")?, strong_bits: f("strong_bits")? })
}

fn propose_wake(common: &Common, arm: &str, budget: usize, out: &Path, split: &str) -> Result<Value> {
    let split = Split::parse(split)?;
    let store = Store::open_rw(&common.store)?;
    // The proposer's role decides what it may read; asking for more is refused.
    let c = Cohort::load(&common.data, &store, &common.dataset, Role::Proposer, &[split])?;
    if arm != "symbolic" {
        return Err(Refusal::new(Code::ErrValidation, format!("arm '{arm}' is not run by this binary"), "use the Python bridge for residual and local-llm arms"));
    }
    let report = track_b(&c.atoms, &c.y, &c.group, budget);
    std::fs::create_dir_all(out).map_err(io)?;
    let mut batch = store.batch();
    for p in &report.proposals {
        let body = json!({ "arm": arm, "source": Source::Dsl { spec: p.spec.clone() }, "show": p.show, "design_identity_bits": p.design_identity_bits, "design_outcome_bits": p.design_outcome_bits, "proposed_for": p.proposed_for });
        let bytes = serde_json::to_vec_pretty(&body).map_err(io)?;
        std::fs::write(out.join(format!("{}.json", p.sha256)), &bytes).map_err(io)?;
        batch.put(Cf::Proposals, format!("{}\x1f{}", common.dataset, p.sha256).as_bytes(), &bytes)?;
    }
    batch.commit()?;
    Ledger::new(&store).append(
        EntryKind::Note,
        "propose-wake",
        json!({ "arm": arm, "dataset": common.dataset, "considered_level1": report.considered_level1, "considered_level2": report.considered_level2, "proposals": report.proposals.iter().map(|p| &p.sha256).collect::<Vec<_>>() }),
    )?;
    Ok(json!({ "status": "proposed", "arm": arm, "considered_level1": report.considered_level1, "considered_level2": report.considered_level2, "word_fields": report.word_fields.iter().map(Vec::len).collect::<Vec<_>>(), "proposals": report.proposals.iter().map(|p| json!({"sha256": p.sha256, "show": p.show, "for": p.proposed_for})).collect::<Vec<_>>() }))
}

fn probe(common: &Common, proposal: &Path) -> Result<Value> {
    let store = Store::open_ro(&common.store)?;
    let c = Cohort::load(&common.data, &store, &common.dataset, Role::Proposer, &[Split::DesignTrain])?;
    let source: Source = serde_json::from_value(read_json(proposal)?["source"].clone()).map_err(io)?;
    Ok(json!({ "digest": probe_digest(&source, &c, proposal.parent().unwrap_or(Path::new("."))) ? }))
}

/// Runs the probe in two fresh processes and requires identical digests.
fn determinism(common: &Common, file: &Path) -> Result<String> {
    let run = || -> Result<String> {
        let out = Command::new(std::env::current_exe().map_err(io)?)
            .args(["probe", "--store"]).arg(&common.store).arg("--data").arg(&common.data).args(["--dataset", &common.dataset, "--proposal"]).arg(file)
            .output().map_err(io)?;
        if !out.status.success() {
            return Err(Refusal::new(Code::ErrSyntaxOrSandbox, format!("probe failed: {}", String::from_utf8_lossy(&out.stderr)), "re-emit the proposal"));
        }
        let v: Value = serde_json::from_slice(&out.stdout).map_err(io)?;
        Ok(v["digest"].as_str().unwrap_or_default().to_owned())
    };
    let (a, b) = (run()?, run()?);
    if a != b || a.is_empty() {
        return Err(Refusal::new(Code::ErrNondeterministicTransform, format!("two runs of {} differ", file.display()), "a transform must be a pure function of the atom"));
    }
    Ok(a)
}

fn readings(sources: &[Source], c: &Cohort, base: &Path) -> Result<Vec<Cand>> {
    sources.iter().map(|s| Ok(Cand { reading: s.reading(c, base)?, source: s.clone() })).collect()
}

fn assay_sleep(common: &Common, proposals: &Path, panel_path: &Path, planted: &Path, report_path: &Path) -> Result<Value> {
    let store = Store::open_rw(&common.store)?;
    let ledger = Ledger::new(&store);
    let panel_base = panel_path.parent().unwrap_or(Path::new("."));
    let seated_sources: Vec<Source> = if panel_path.exists() { serde_json::from_value(read_json(panel_path)?["panel"].clone()).map_err(io)? } else { Vec::new() };
    let seen: Vec<String> = seated_sources.iter().map(Source::sha256).collect();

    // Module 3: sandbox and determinism, before any evaluation split is read.
    let mut rejected = Vec::new();
    let mut sources = Vec::new();
    let mut files: Vec<PathBuf> = std::fs::read_dir(proposals).map_err(io)?.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "json")).collect();
    files.sort();
    for (f, s) in files.iter().zip(load_sources(proposals)?) {
        if seen.contains(&s.sha256()) {
            continue;
        }
        match determinism(common, f) {
            Ok(_) => sources.push(s),
            Err(e) => {
                ledger.append(EntryKind::Note, s.name(), json!({ "stage": "sandbox", "status": "COMPILE_REJECTED", "refusal": e }))?;
                rejected.push(json!({ "name": s.name(), "refusal": e }));
            }
        }
    }

    // Design-Select screen, as the Selector.
    let screen_rows = {
        let c = Cohort::load(&common.data, &store, &common.dataset, Role::Selector, &[Split::DesignTrain, Split::DesignSelect])?;
        let rows = screen(&c, &readings(&seated_sources, &c, panel_base)?, &readings(&sources, &c, proposals)?)?;
        for r in &rows {
            ledger.append(EntryKind::DesignScreen, &r.name, json!({ "result": r }))?;
        }
        rows
    };
    let mut order: Vec<(usize, usize)> = screen_rows.iter().enumerate().filter_map(|(i, r)| r.order.map(|o| (o, i))).collect();
    order.sort();
    let order: Vec<usize> = order.into_iter().map(|(_, i)| i).collect();

    // Certification, as the Certifier.
    let c = Cohort::load(&common.data, &store, &common.dataset, Role::Certifier, &[Split::DesignTrain, Split::DesignSelect, Split::EvalCertify])?;
    let t = read_json(planted)?;
    let truths = Truths { outcome: truth(&t["outcome"])?, identity: truth(&t["identity"])?, identity_alternatives: t["identity"]["alternatives"].as_u64().unwrap_or(0) as usize };
    let seated = readings(&seated_sources, &c, panel_base)?;
    let cands = readings(&sources, &c, proposals)?;
    let before = sufficiency(&c, &seated.iter().collect::<Vec<_>>(), &[Split::DesignTrain, Split::DesignSelect], Split::DesignSelect, Split::EvalCertify)?;
    let (cert_rows, admitted) = certify(&c, &ledger, &seated, &cands, &order, &truths)?;
    let panel: Vec<&Cand> = seated.iter().chain(admitted.iter().map(|i| &cands[*i])).collect();
    let after = sufficiency(&c, &panel, &[Split::DesignTrain, Split::DesignSelect], Split::DesignSelect, Split::EvalCertify)?;

    // Freeze the panel. Embedding files are referenced relative to the panel.
    let panel_sources: Vec<Source> = panel.iter().map(|k| k.source.clone()).collect();
    let counts = json!({
        "admitted_total": panel_sources.len(),
        "admitted_learned_encoder": panel_sources.iter().filter(|s| s.signal_kind() == "learned_encoder").count(),
        "admitted_deterministic_transform": panel_sources.iter().filter(|s| s.signal_kind() == "deterministic_transform").count(),
    });
    if let Some(dir) = panel_path.parent() {
        std::fs::create_dir_all(dir).map_err(io)?;
    }
    let panel_json = json!({ "dataset": common.dataset, "panel": panel_sources, "sha256": panel_sources.iter().map(Source::sha256).collect::<Vec<_>>(), "counts": counts });
    std::fs::write(panel_path, serde_json::to_vec_pretty(&panel_json).map_err(io)?).map_err(io)?;
    ledger.append(EntryKind::Note, "panel-frozen", json!({ "panel": panel_json["sha256"], "counts": counts, "sufficiency_before": before, "sufficiency_after": after, "eval_shots_used": ledger.eval_shots_used()? }))?;

    let report = json!({
        "status": "assayed",
        "dataset": common.dataset,
        "sandbox_rejected": rejected,
        "design_screen": screen_rows,
        "certification": cert_rows,
        "admitted": cert_rows.iter().filter(|r| r.verdict == Verdict::Admitted).map(|r| &r.name).collect::<Vec<_>>(),
        "counts": counts,
        "sufficiency_before": before,
        "sufficiency_after": after,
        "eval_shots_used": ledger.eval_shots_used()?,
        "ledger_head": ledger.head()?.1,
    });
    std::fs::write(report_path, serde_json::to_vec_pretty(&report).map_err(io)?).map_err(io)?;
    Ok(json!({ "status": "assayed", "report": report_path, "admitted": report["admitted"], "counts": counts, "eval_shots_used": report["eval_shots_used"],
        "certified_bits_before": before.certified_bits, "certified_bits_after": after.certified_bits, "eval_entropy_bits": after.eval_entropy_bits }))
}

fn baseline_verdict(common: &Common, proposals: &Path, report_path: &Path) -> Result<Value> {
    let store = Store::open_rw(&common.store)?;
    let ledger = Ledger::new(&store);
    let c = Cohort::load(&common.data, &store, &common.dataset, Role::Selector, &[Split::DesignTrain, Split::DesignSelect])?;
    let mut usable = Vec::new();
    let mut refused = Vec::new();
    for s in load_sources(proposals)? {
        match s.reading(&c, proposals) {
            Ok(reading) => usable.push(Cand { source: s, reading }),
            Err(e) => refused.push(json!({ "name": s.name(), "refusal": e })),
        }
    }
    let train = [Split::DesignTrain];
    let mut singles = Vec::new();
    for k in &usable {
        let s = sufficiency(&c, &[k], &train, Split::DesignTrain, Split::DesignSelect)?;
        singles.push(json!({ "name": k.source.name(), "signal_kind": k.source.signal_kind(), "sha256": k.source.sha256(),
            "outcome_bits_certified": s.certified_bits, "outcome_log_loss_bits": s.log_loss_bits, "identity_bits": s.identity_bits, "unconverged_fits": s.unconverged_fits }));
    }
    let joint = sufficiency(&c, &usable.iter().collect::<Vec<_>>(), &train, Split::DesignTrain, Split::DesignSelect)?;
    let sufficient = joint.certified_bits >= joint.eval_entropy_bits;
    let verdict = if sufficient { "SUFFICIENT" } else { "INSUFFICIENT" };
    let report = json!({ "status": "baseline", "dataset": common.dataset, "split": "design-select", "instruments": singles, "refused": refused,
        "joint": joint, "verdict": verdict, "deficit_bits": (joint.eval_entropy_bits - joint.certified_bits).max(0.0) });
    std::fs::write(report_path, serde_json::to_vec_pretty(&report).map_err(io)?).map_err(io)?;
    ledger.append(EntryKind::DesignScreen, "baseline-verdict", report.clone())?;
    Ok(json!({ "status": "baseline", "verdict": verdict, "instruments": usable.len(), "refused": refused.len(),
        "eval_entropy_bits": joint.eval_entropy_bits, "certified_bits": joint.certified_bits, "report": report_path }))
}

fn main() -> ExitCode {
    let out = match Cli::parse().cmd {
        Cmd::ProposeWake { common, arm, budget, out, split } => propose_wake(&common, &arm, budget, &out, &split),
        Cmd::Probe { common, proposal } => probe(&common, &proposal),
        Cmd::BaselineVerdict { common, proposals, report } => baseline_verdict(&common, &proposals, &report),
        Cmd::AssaySleep { common, proposals, panel, planted_truth, report } => assay_sleep(&common, &proposals, &panel, &planted_truth, &report),
    };
    match out {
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
