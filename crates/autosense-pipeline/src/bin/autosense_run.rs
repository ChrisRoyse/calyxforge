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
use autosense_pipeline::sleep::{Cand, ScreenOrder, Truths, screen_ordered, sufficiency};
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
    /// Module 5: kernel fraction of the design corpus at the recall gate, for
    /// a frozen panel file or a directory of instruments. Spends no shot.
    MeasureKernel {
        #[command(flatten)]
        common: Common,
        /// A panel file written by assay-sleep, or a directory of proposals.
        #[arg(long)]
        panel: PathBuf,
        #[arg(long, default_value_t = 0.95)]
        recall_gate: f64,
        #[arg(long, default_value_t = 8)]
        knn: usize,
        #[arg(long, default_value_t = 10)]
        top_k: usize,
        /// `concatenated` (the v1-v3 stand-in) or `rank-fused` (per-instrument rankings fused by reciprocal rank).
        #[arg(long, default_value = "concatenated")]
        graph: String,
        #[arg(long)]
        report: PathBuf,
    },
    /// Module 1: mine panel collisions on Design-Train (or refuse another split).
    MineCollisions {
        #[command(flatten)]
        common: Common,
        /// Directory of the frozen panel's instruments.
        #[arg(long)]
        panel: PathBuf,
        #[arg(long, default_value = "design-train")]
        split: String,
        #[arg(long, default_value_t = 50)]
        keep: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Describe what a proposer may be told about Design-Train: the input
    /// schema and the word fields. No labels.
    DescribeInputs {
        #[command(flatten)]
        common: Common,
    },
    /// Import raw candidates written by the local model (one JSON object per
    /// line) as frozen specs; rejects are logged with their reason.
    ImportLlm {
        #[command(flatten)]
        common: Common,
        #[arg(long)]
        raw: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long)]
        generation: u32,
        #[arg(long)]
        model_sha256: String,
        #[arg(long)]
        prompt_sha256: String,
    },
    /// Read-only verification of a finished run: re-derives the data hashes,
    /// the split seal, the ledger chain, the shot count, every frozen panel
    /// and the sealed verdict's Merkle root. Opens the store read-only and
    /// writes nothing. Exits non-zero if any check fails.
    VerifyFsv {
        #[command(flatten)]
        common: Common,
        /// The run directory (panel/, sealed/).
        #[arg(long)]
        run: PathBuf,
    },
    /// Fit the two-tier runtime gate for a panel on the design splits and
    /// show both tiers on Design-Select: honest, mislabelled and tampered
    /// records. Reads no evaluation split and spends no shot.
    GateProbe {
        #[command(flatten)]
        common: Common,
        /// `name=path`, as for dry-run-arms.
        #[arg(long)]
        arm: String,
        #[arg(long)]
        report: PathBuf,
    },
    /// Score panel arms on Eval-Certify with models fitted on the design
    /// splits. A dry run of the sealed evaluation; opens nothing.
    DryRunArms {
        #[command(flatten)]
        common: Common,
        /// `name=path` (admitted panel file) or `name=path:unadmitted` (a
        /// directory of instruments that was never admitted).
        #[arg(long, value_delimiter = ',')]
        arms: Vec<String>,
        #[arg(long)]
        accept_error_ceiling: Option<f64>,
        #[arg(long)]
        report: PathBuf,
        /// Arms whose ledger D22 certificate is applied (on Eval-Certify: a rehearsal, not a result).
        #[arg(long, value_delimiter = ',')]
        selective: Vec<String>,
    },
    /// D22 on design splits only: the threshold grid, then the sequence tested on
    /// Design-Select with the predictor fitted on Design-Train. Spends no shot.
    SelectiveProbe {
        #[command(flatten)]
        common: Common,
        /// `name=path` of an admitted panel.
        #[arg(long)]
        arm: String,
        #[arg(long)]
        report: PathBuf,
        /// Exercise the without-replacement arithmetic with the population and order the seal would give
        /// (an arithmetic exercise for the judges: Design-Select is not drawn from that population).
        #[arg(long)]
        sealed_draw_arithmetic: bool,
    },
    /// D22 calibration, once per arm: the grid from design splits, then
    /// CALIBRATION_SHOTS Eval-Certify shots and the fixed-sequence test there.
    SelectiveCalibrate {
        #[command(flatten)]
        common: Common,
        #[arg(long)]
        arm: String,
        #[arg(long)]
        report: PathBuf,
    },
    /// Scores a prediction file on a seal that is already spent. The result
    /// is a post-seal supplement: it never enters the sealed verdict.
    ScorePostSeal {
        #[command(flatten)]
        common: Common,
        #[arg(long)]
        arm: String,
        #[arg(long)]
        predictions: PathBuf,
        #[arg(long)]
        report: PathBuf,
    },
    OpenSealedTest {
        #[command(flatten)]
        common: Common,
        #[arg(long, value_delimiter = ',')]
        arms: Vec<String>,
        /// Shell command for Arm 1; it reads $QUERIES (sealed shadows, no
        /// labels) and writes predictions to $OUT.
        #[arg(long)]
        arm1_cmd: Option<String>,
        #[arg(long)]
        accept_error_ceiling: Option<f64>,
        #[arg(long)]
        out: PathBuf,
        #[arg(long)]
        confirm_single_use: bool,
        /// Open the seal without the Ward guard. Without this flag a binary built without the `ward` feature refuses.
        #[arg(long)]
        no_runtime_gate: bool,
        /// `arm=calibration.json`: apply that arm's certified D22 threshold to the sealed rows.
        #[arg(long, value_delimiter = ',')]
        selective: Vec<String>,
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
        /// Which eligible candidate the Design-Select screen seats next.
        #[arg(long, value_enum, default_value = "strongest-first")]
        order: ScreenOrder,
        /// Certify at most this many candidates (screen order); the rest are reported uncertified.
        #[arg(long)]
        max_shots: Option<usize>,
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

fn assay_sleep(common: &Common, proposals: &Path, panel_path: &Path, planted: &Path, report_path: &Path, screen_order: ScreenOrder, max_shots: Option<usize>) -> Result<Value> {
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
        let rows = screen_ordered(&c, &readings(&seated_sources, &c, panel_base)?, &readings(&sources, &c, proposals)?, screen_order)?;
        for r in &rows {
            ledger.append(EntryKind::DesignScreen, &r.name, json!({ "result": r, "screen_order": screen_order }))?;
        }
        rows
    };
    let mut order: Vec<(usize, usize)> = screen_rows.iter().enumerate().filter_map(|(i, r)| r.order.map(|o| (o, i))).collect();
    order.sort();
    let mut order: Vec<usize> = order.into_iter().map(|(_, i)| i).collect();
    // A predeclared share of the shot budget: candidates past it, in screen order, are not certified.
    let uncertified: Vec<String> = match max_shots {
        Some(n) if order.len() > n => order.split_off(n).iter().map(|i| screen_rows[*i].name.clone()).collect(),
        _ => Vec::new(),
    };
    if !uncertified.is_empty() {
        ledger.append(EntryKind::Note, "shot-cap", json!({ "max_shots": max_shots, "left_uncertified": uncertified }))?;
    }

    // Certification, as the Certifier.
    let c = Cohort::load(&common.data, &store, &common.dataset, Role::Certifier, &[Split::DesignTrain, Split::DesignSelect, Split::EvalCertify])?;
    let t = read_json(planted)?;
    let truths = Truths { outcome: truth(&t["outcome"])?, identity: truth(&t["identity"])?, identity_alternatives: t["identity"]["alternatives"].as_u64().unwrap_or(0) as usize };
    let seated = readings(&seated_sources, &c, panel_base)?;
    let cands = readings(&sources, &c, proposals)?;
    let (cert_rows, admitted, panel_readings) = autosense_pipeline::sleep::certify_with_readings(&c, &ledger, &seated, &cands, &order, &truths)?;
    let panel: Vec<&Cand> = seated.iter().chain(admitted.iter().map(|i| &cands[*i])).collect();
    // certify read every panel instrument through the problem sufficiency builds; those readings are reused.
    let suff_splits = [Split::DesignTrain, Split::DesignSelect];
    let joint: Vec<&[autosense_assay::stack::Reading]> = panel_readings.iter().map(Vec::as_slice).collect();
    let before = autosense_pipeline::sleep::sufficiency_with(&c, &seated.iter().collect::<Vec<_>>(), &joint[..seated.len()], &suff_splits, Split::DesignSelect, Split::EvalCertify)?;
    let after = autosense_pipeline::sleep::sufficiency_with(&c, &panel, &joint, &suff_splits, Split::DesignSelect, Split::EvalCertify)?;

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
    // A newly admitted instrument's reading files move in beside the panel, so the panel loads on its own.
    for i in &admitted {
        if let Source::Embedding { file, ids_file, .. } = &cands[*i].source {
            for f in [file, ids_file] {
                let (from, to) = (proposals.join(f), panel_base.join(f));
                if from != to && !to.exists() {
                    std::fs::copy(&from, &to).map_err(io)?;
                }
            }
        }
    }
    let panel_json = json!({ "dataset": common.dataset, "panel": panel_sources, "sha256": panel_sources.iter().map(Source::sha256).collect::<Vec<_>>(), "counts": counts });
    std::fs::write(panel_path, serde_json::to_vec_pretty(&panel_json).map_err(io)?).map_err(io)?;
    ledger.append(EntryKind::Note, "panel-frozen", json!({ "panel": panel_json["sha256"], "counts": counts, "sufficiency_before": before, "sufficiency_after": after, "eval_shots_used": ledger.eval_shots_used()? }))?;

    let report = json!({
        "status": "assayed",
        "dataset": common.dataset,
        "sandbox_rejected": rejected,
        "design_screen": screen_rows,
        "screen_order": screen_order,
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

fn parse_arms(arms: &[String]) -> Result<Vec<autosense_pipeline::sealed_test::PanelArm>> {
    arms.iter()
        .map(|a| {
            let (name, rest) = a.split_once('=').ok_or_else(|| Refusal::new(Code::ErrValidation, format!("arm '{a}' is not name=path"), "use name=path"))?;
            let (path, admitted) = match rest.strip_suffix(":unadmitted") {
                Some(p) => (p, false),
                None => (rest, true),
            };
            Ok(autosense_pipeline::sealed_test::PanelArm { name: name.into(), path: path.into(), admitted })
        })
        .collect()
}

/// The runtime gate for one scored arm: fitted on the design splits, judged on `rows`.
/// `answers` defaults to the arm's own predictions.
#[cfg(feature = "ward")]
fn fit_gate(c: &Cohort, dataset: &str, s: &autosense_pipeline::sealed_test::Scored) -> std::result::Result<autosense_pipeline::ward_gate::WardGate, Value> {
    if !s.result.served {
        return Err(json!({ "status": "not built", "reason": "the training gate refuses this arm, so it serves nothing to guard" }));
    }
    autosense_pipeline::ward_gate::WardGate::fit(c, &s.cands, dataset).map_err(|e| json!({ "status": "refused", "refusal": e }))
}

#[cfg(feature = "ward")]
fn judge(c: &Cohort, gate: &autosense_pipeline::ward_gate::WardGate, cands: &[Cand], rows: &[usize], answers: &[Option<usize>]) -> Value {
    match gate.evaluate(c, cands, rows, answers) {
        Ok(v) => json!({ "status": "evaluated", "guard": gate.report, "result": v }),
        Err(e) => json!({ "status": "refused", "refusal": e }),
    }
}

#[cfg(feature = "ward")]
fn attach_gates(c: &Cohort, dataset: &str, scored: &mut [autosense_pipeline::sealed_test::Scored], rows: &[usize], arm1: Option<(&mut autosense_pipeline::sealed_test::ArmResult, Vec<Option<usize>>)>) {
    // Two guards per arm. `runtime_gate` guards the full diagnostic label; `decision_gate` guards the
    // decision anchor Y_bin (PRD 5.3), the claim a deployment acts on. Each is fitted on the design
    // splits with its own labels and judged on `rows`.
    let positive = autosense_pipeline::sealed_test::BINARY_POSITIVE.with(|b| b.get());
    let decision = positive.map(|k| (k, c.decision(k), format!("{dataset}#y_bin")));
    let mut first: Option<usize> = None;
    let mut first_d: Option<usize> = None;
    let mut gates = Vec::new();
    let mut gates_d = Vec::new();
    for (i, s) in scored.iter_mut().enumerate() {
        let gate = fit_gate(c, dataset, s);
        s.result.runtime_gate = match &gate {
            Ok(g) => judge(c, g, &s.cands, rows, &s.predictions.iter().map(|p| Some(*p)).collect::<Vec<_>>()),
            Err(v) => v.clone(),
        };
        if gate.is_ok() && first.is_none() {
            first = Some(i);
        }
        gates.push(gate.ok());
        if let Some((_, cb, name)) = &decision {
            let gate = fit_gate(cb, name, s);
            s.result.decision_gate = Some(match (&gate, &s.decisions) {
                (Ok(g), Some(d)) => judge(cb, g, &s.cands, rows, &d.iter().map(|p| Some(*p)).collect::<Vec<_>>()),
                (Ok(_), None) => json!({ "status": "not built", "reason": "the arm gave no decision answers" }),
                (Err(v), _) => v.clone(),
            });
            if gate.is_ok() && first_d.is_none() {
                first_d = Some(i);
            }
            gates_d.push(gate.ok());
        }
    }
    if let Some((result, answers)) = arm1 {
        result.runtime_gate = match first {
            Some(i) => {
                let mut v = judge(c, gates[i].as_ref().expect("fitted"), &scored[i].cands, rows, &answers);
                v["judged_through_panel_of"] = json!(scored[i].result.arm);
                v
            }
            None => json!({ "status": "not built", "reason": "no arm has a panel the gate can be built on" }),
        };
        if let Some((k, cb, _)) = &decision {
            result.decision_gate = Some(match first_d {
                Some(i) => {
                    let binary: Vec<Option<usize>> = answers.iter().map(|a| a.map(|l| usize::from(l == *k))).collect();
                    let mut v = judge(cb, gates_d[i].as_ref().expect("fitted"), &scored[i].cands, rows, &binary);
                    v["judged_through_panel_of"] = json!(scored[i].result.arm);
                    v
                }
                None => json!({ "status": "not built", "reason": "no arm has a panel the decision gate can be built on" }),
            });
        }
    }
}

#[cfg(not(feature = "ward"))]
fn attach_gates(_: &Cohort, _: &str, scored: &mut [autosense_pipeline::sealed_test::Scored], _: &[usize], arm1: Option<(&mut autosense_pipeline::sealed_test::ArmResult, Vec<Option<usize>>)>) {
    let off = json!({ "status": "not built", "reason": "this binary was built without the `ward` feature" });
    scored.iter_mut().for_each(|s| s.result.runtime_gate = off.clone());
    if let Some((r, _)) = arm1 {
        r.runtime_gate = off;
    }
}

#[cfg(feature = "ward")]
fn gate_probe(common: &Common, arm: &str, report: &Path) -> Result<Value> {
    let store = Store::open_ro(&common.store)?;
    let c = Cohort::load(&common.data, &store, &common.dataset, Role::Selector, &[Split::DesignTrain, Split::DesignSelect])?;
    let arm = parse_arms(&[arm.to_string()])?.remove(0);
    let (sources, base) = autosense_pipeline::sealed_test::load_arm(&arm)?;
    let cands = readings(&sources, &c, &base)?;
    let one = |c: &Cohort, name: &str| -> Value {
        match autosense_pipeline::ward_gate::WardGate::fit(c, &cands, name).and_then(|g| Ok(json!({ "status": "fitted", "guard": g.report, "probe": g.probe(c, &cands, &c.rows(Split::DesignSelect))? }))) {
            Ok(v) => v,
            Err(e) => json!({ "status": "refused", "refusal": e }),
        }
    };
    let diagnostic = one(&c, &common.dataset);
    let decision = match autosense_pipeline::sealed_test::binary_positive_class(&common.data) {
        Some(k) => one(&c.decision(k), &format!("{}#y_bin", common.dataset)),
        None => json!({ "status": "not built", "reason": "the cohort names no decision anchor" }),
    };
    let body = json!({ "status": "gate-probe", "dataset": common.dataset, "arm": arm.name, "split": "design-select", "diagnostic_label": diagnostic, "decision_anchor": decision });
    std::fs::write(report, serde_json::to_vec_pretty(&body).map_err(io)?).map_err(io)?;
    Ok(body)
}

#[cfg(not(feature = "ward"))]
fn gate_probe(_: &Common, _: &str, _: &Path) -> Result<Value> {
    Err(Refusal::new(Code::ErrValidation, "this binary was built without the `ward` feature", "build with --features ward on a host with the Calyx tree"))
}

fn sha256_of(path: &Path) -> Result<String> {
    use sha2::Digest;
    Ok(hex::encode(sha2::Sha256::digest(std::fs::read(path).map_err(io)?)))
}

fn verify_fsv(common: &Common, run: &Path) -> Result<Value> {
    use autosense_pipeline::sealed_test::{ArmResult, merkle_root, merkle_root_values};
    let store = Store::open_ro(&common.store)?;
    let mut checks: Vec<Value> = Vec::new();
    let mut check = |name: &str, ok: bool, detail: Value| checks.push(json!({ "check": name, "ok": ok, "detail": detail }));
    // 1. Data files against the cohort manifest.
    let manifest = read_json(&common.data.join("manifest.json"))?;
    let mut bad = Vec::new();
    let files = manifest["sha256"].as_object().cloned().unwrap_or_default();
    for (file, want) in &files {
        if sha256_of(&common.data.join(file)).ok().as_deref() != want.as_str() {
            bad.push(file.clone());
        }
    }
    check("data files match the cohort manifest", !files.is_empty() && bad.is_empty(), json!({ "files": files.len(), "mismatched": bad }));
    // 2. The split seal, recomputed from the atoms.
    let atoms: Vec<autosense::split::AtomRef> =
        std::fs::read_to_string(common.data.join("atoms.jsonl")).map_err(io)?.lines().filter(|l| !l.trim().is_empty()).map(|l| serde_json::from_str(l).map_err(io)).collect::<Result<_>>()?;
    let stored = autosense::sealed::load_manifest(&store, &common.dataset)?;
    let (recomputed, _) = autosense::split::seal(&common.dataset, &stored.seed, &atoms)?;
    check("split seal recomputed from atoms equals the stored seal", recomputed == stored, json!({ "manifest_sha256": stored.manifest_sha256 }));
    // 3. Ledger chain and the shot budget.
    let ledger = Ledger::new(&store);
    let chain = ledger.verify_chain();
    check("ledger hash chain is unbroken", chain.is_ok(), json!({ "entries": chain.as_ref().ok(), "error": chain.as_ref().err() }));
    let entries = ledger.entries()?;
    let shots = ledger.eval_shots_used()?;
    check("Eval-Certify shots are within the budget", shots <= autosense::contract::M_MAX, json!({ "used": shots, "budget": autosense::contract::M_MAX }));
    let reserved: std::collections::BTreeSet<&str> = entries.iter().filter(|e| e.kind == EntryKind::EvalCertifyShot).map(|e| e.subject.as_str()).collect();
    let unreserved: Vec<&str> = entries.iter().filter(|e| e.kind == EntryKind::EvalCertifyResult && !reserved.contains(e.subject.as_str())).map(|e| e.subject.as_str()).collect();
    check("every Eval-Certify result has a shot reserved for its candidate", unreserved.is_empty(), json!({ "results_without_reservation": unreserved }));
    let order_ok = entries.iter().filter(|e| e.kind == EntryKind::EvalCertifyResult).all(|r| entries.iter().any(|s| s.kind == EntryKind::EvalCertifyShot && s.subject == r.subject && s.seq < r.seq));
    check("each shot was reserved before its result was written", order_ok, json!(null));
    // 4. Frozen panels against the ledger.
    let frozen: Vec<Value> = entries.iter().filter(|e| e.subject == "panel-frozen").map(|e| e.payload["panel"].clone()).collect();
    let mut panels = Vec::new();
    // Every directory of the run whose name starts with `panel` (panel/, panel_b/, ...).
    let mut panel_dirs: Vec<PathBuf> = std::fs::read_dir(run).map_err(io)?.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.is_dir() && p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("panel"))).collect();
    panel_dirs.sort();
    for dir in panel_dirs {
        let mut files: Vec<PathBuf> = std::fs::read_dir(&dir).map_err(io)?.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "json")).collect();
        files.sort();
        for f in files {
            let v = read_json(&f)?;
            let sources: Vec<Source> = serde_json::from_value(v["panel"].clone()).map_err(io)?;
            let hashes: Vec<String> = sources.iter().map(Source::sha256).collect();
            let listed = json!(hashes) == v["sha256"];
            let in_ledger = frozen.contains(&json!(hashes));
            // A sense computed outside this binary is pinned by the hash of its reading file; re-hash the file beside the panel.
            let mut reading_files = 0usize;
            let mut bad_files: Vec<String> = Vec::new();
            for s in &sources {
                if let Source::Embedding { file, sha256, ids_file, ids_sha256, .. } = s {
                    reading_files += 1;
                    if sha256_of(&dir.join(file)).ok().as_deref() != Some(sha256.as_str()) {
                        bad_files.push(file.clone());
                    }
                    if ids_sha256.as_ref().is_some_and(|h| sha256_of(&dir.join(ids_file)).ok().as_deref() != Some(h.as_str())) {
                        bad_files.push(ids_file.clone());
                    }
                }
            }
            panels.push(json!({ "file": f.strip_prefix(run).unwrap_or(&f).to_string_lossy().replace('\\', "/"), "senses": hashes.len(), "hashes_match_contents": listed, "recorded_in_ledger": in_ledger, "reading_files": reading_files, "reading_files_mismatched": bad_files }));
        }
    }
    check("every panel file hashes to its listed senses, was recorded in the ledger, and its reading files match their pinned hashes", !panels.is_empty() && panels.iter().all(|p| p["hashes_match_contents"] == true && p["recorded_in_ledger"] == true && p["reading_files_mismatched"] == json!([])), json!(panels));
    // 5. The sealed verdict.
    let consumed = autosense::sealed::is_consumed(&store, &common.dataset)?;
    let verdict_path = run.join("sealed").join("sealed_verdict.json");
    if consumed {
        let bytes = std::fs::read(&verdict_path).map_err(io)?;
        let v: Value = serde_json::from_slice(&bytes).map_err(io)?;
        let root = match v.get("wire_format").and_then(Value::as_u64) {
            None => merkle_root(&serde_json::from_value::<Vec<ArmResult>>(v["arms"].clone()).map_err(io)?),
            Some(2) => merkle_root_values(v["arms"].as_array().map(Vec::as_slice).unwrap_or(&[])),
            Some(other) => format!("unknown wire format {other}"),
        };
        let in_store = store.get(Cf::SealedVerdicts, format!("{}\x1fverdict", common.dataset).as_bytes())?;
        let in_ledger = entries.iter().filter(|e| e.subject == "sealed-verdict").map(|e| e.payload["merkle_root"].clone()).collect::<Vec<_>>();
        check("sealed verdict's Merkle root recomputed from its arms equals the stated root", json!(root) == v["merkle_root"], json!({ "recomputed": root, "stated": v["merkle_root"] }));
        check("sealed verdict file is byte-identical to the copy in the store", in_store.as_deref() == Some(bytes.as_slice()), json!(null));
        check("the ledger records exactly one sealed verdict, with this root", in_ledger == vec![json!(root)], json!({ "ledger_roots": in_ledger }));
        check("the ledger records exactly one opening of the sealed split", entries.iter().filter(|e| e.kind == EntryKind::SealedOpened).count() == 1, json!(null));
    } else {
        check("sealed split is unopened and no verdict exists", !verdict_path.exists() && !entries.iter().any(|e| e.kind == EntryKind::SealedOpened), json!(null));
    }
    let failed = checks.iter().filter(|c| c["ok"] != true).count();
    let body = json!({ "status": if failed == 0 { "verified" } else { "FAILED" }, "dataset": common.dataset, "sealed_consumed": consumed, "checks": checks.len(), "failed": failed, "results": checks, "store_opened": "read-only" });
    if failed > 0 {
        return Err(Refusal::new(Code::ErrSealMismatch, body.to_string(), "the bundle does not reproduce; do not rely on it"));
    }
    Ok(body)
}

fn dry_run_arms(common: &Common, arms: &[String], accept: Option<f64>, report: &Path, selective: &[String]) -> Result<Value> {
    let store = Store::open_ro(&common.store)?;
    let c = Cohort::load(&common.data, &store, &common.dataset, Role::Certifier, &[Split::DesignTrain, Split::DesignSelect, Split::EvalCertify])?;
    let mut scored = parse_arms(arms)?
        .iter()
        .map(|a| autosense_pipeline::sealed_test::score_panel_arm_full(&c, a, &[Split::DesignTrain, Split::DesignSelect], Split::DesignSelect, Split::EvalCertify, accept))
        .collect::<Result<Vec<_>>>()?;
    attach_gates(&c, &common.dataset, &mut scored, &c.rows(Split::EvalCertify), None);
    // The tier on Eval-Certify, the split it was calibrated on: a rehearsal of the sealed code path, not a result.
    attach_selective(common, &Ledger::new(&store), &c, &mut scored, selective, &c.rows(Split::EvalCertify), None)?;
    let results: Vec<_> = scored.into_iter().map(|s| s.result).collect();
    let body = json!({ "status": "dry-run", "split": "eval-certify", "arms": results });
    std::fs::write(report, serde_json::to_vec_pretty(&body).map_err(io)?).map_err(io)?;
    Ok(json!({ "status": "dry-run", "arms": results.iter().map(|r| json!({"arm": r.arm, "served": r.served, "accuracy": r.accuracy.as_ref().map(|a| a.mean), "ece": r.ece, "runtime_gate": r.runtime_gate["result"], "decision_gate": r.decision_gate.as_ref().map(|g| if g["status"] == "evaluated" { g["result"].clone() } else { g.clone() })})).collect::<Vec<_>>() }))
}

fn open_sealed_test(common: &Common, arms: &[String], arm1_cmd: Option<&str>, accept: Option<f64>, out: &Path, confirm: bool, no_runtime_gate: bool, selective: &[String]) -> Result<Value> {
    use autosense_pipeline::sealed_test::{ArmResult, Scored, WIRE_FORMAT, load_arm, merkle_root_values, read_predictions, score_panel_arm_full, score_predictions};
    if !cfg!(feature = "ward") && !no_runtime_gate {
        return Err(Refusal::new(Code::ErrValidation, "this binary cannot run the Ward guard, and the seal can be opened once", "use the binary built with --features ward, or pass --no-runtime-gate to open without it"));
    }
    let store = Store::open_rw(&common.store)?;
    let ledger = Ledger::new(&store);
    ledger.verify_chain()?;
    let arms = parse_arms(arms)?;
    for name in selective {
        if !arms.iter().any(|a| &a.name == name && a.admitted) {
            return Err(Refusal::new(Code::ErrValidation, format!("--selective names '{name}', which is not an admitted arm of this test"), "name an admitted arm"));
        }
    }
    // 1. Every arm must load on the non-sealed splits before the seal is spent.
    {
        let c = Cohort::load(&common.data, &store, &common.dataset, Role::Certifier, &[Split::DesignTrain, Split::DesignSelect, Split::EvalCertify])?;
        for a in &arms {
            let (sources, base) = load_arm(a)?;
            for s in &sources {
                if let Err(e) = s.reading(&c, &base) {
                    // A frozen instrument that refuses is recorded later; an admitted one must load.
                    if a.admitted {
                        return Err(e);
                    }
                }
            }
        }
    }
    std::fs::create_dir_all(out).map_err(io)?;
    // 2. Open. CONSUMED and its ledger entry are committed inside before any id is returned.
    let atoms: Vec<autosense::split::AtomRef> = std::fs::read_to_string(common.data.join("atoms.jsonl"))
        .map_err(io)?
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).map_err(io))
        .collect::<Result<_>>()?;
    let ids = autosense::sealed::open_sealed(&store, &common.dataset, &atoms, confirm)?;
    let c = Cohort::with_sealed(&common.data, &store, &common.dataset, ids)?;
    let sealed = c.rows(Split::SealedFinal);
    let train = [Split::DesignTrain, Split::DesignSelect, Split::EvalCertify];
    // 3. Score. A failure from here on is recorded in the verdict, not retried.
    let mut scored: Vec<Scored> = Vec::new();
    let mut failures = Vec::new();
    for a in &arms {
        match score_panel_arm_full(&c, a, &train, Split::EvalCertify, Split::SealedFinal, accept) {
            Ok(r) => scored.push(r),
            Err(e) => failures.push(json!({ "arm": a.name, "refusal": e })),
        }
    }
    let mut arm1: Option<(ArmResult, Vec<Option<usize>>)> = None;
    if let Some(cmd) = arm1_cmd {
        let queries = out.join("sealed_queries.jsonl");
        let preds = out.join("arm1_predictions.jsonl");
        let body: String = sealed.iter().map(|i| { let a = &c.atoms[*i]; json!({ "id": a.id, "table": a.table, "text": a.text, "graph": a.graph }).to_string() + "\n" }).collect();
        std::fs::write(&queries, body).map_err(io)?;
        let status = Command::new("sh").arg("-c").arg(cmd).env("QUERIES", &queries).env("OUT", &preds).status().map_err(io)?;
        match if status.success() { score_predictions(&c, &sealed, &preds, "arm1").and_then(|r| Ok((r, read_predictions(&c, &sealed, &preds)?))) } else { Err(Refusal::new(Code::ErrIo, format!("arm 1 command exited with {status}"), "none: the seal is spent")) } {
            Ok(r) => arm1 = Some(r),
            Err(e) => failures.push(json!({ "arm": "arm1", "refusal": e })),
        }
    }
    // The runtime gate is fitted on Design-Train and Design-Select only; the sealed rows are what it judges.
    if no_runtime_gate {
        let off = json!({ "status": "not run", "reason": "--no-runtime-gate" });
        scored.iter_mut().for_each(|s| s.result.runtime_gate = off.clone());
        if let Some((r, _)) = &mut arm1 {
            r.runtime_gate = off;
        }
    } else {
        let (r, answers) = match &mut arm1 {
            Some((r, a)) => (Some(r), std::mem::take(a)),
            None => (None, Vec::new()),
        };
        attach_gates(&c, &common.dataset, &mut scored, &sealed, r.map(|r| (r, answers)));
    }
    if let Err(e) = attach_selective(common, &ledger, &c, &mut scored, selective, &sealed, Some(out)) {
        failures.push(json!({ "arm": "selective", "refusal": e }));
    }
    let mut results: Vec<ArmResult> = scored.into_iter().map(|s| s.result).collect();
    results.extend(arm1.map(|a| a.0));
    // 4. One verdict.
    let arm_values: Vec<Value> = results.iter().map(serde_json::to_value).collect::<std::result::Result<_, _>>().map_err(io)?;
    let root = merkle_root_values(&arm_values);
    let verdict = json!({ "dataset": common.dataset, "split": "sealed-final", "wire_format": WIRE_FORMAT, "rows": sealed.len(), "accept_error_ceiling": accept, "arms": arm_values, "failures": failures, "merkle_root": root, "sealed_consumed": true });
    let bytes = serde_json::to_vec_pretty(&verdict).map_err(io)?;
    std::fs::write(out.join("sealed_verdict.json"), &bytes).map_err(io)?;
    let mut batch = store.batch();
    batch.put(Cf::SealedVerdicts, format!("{}\x1fverdict", common.dataset).as_bytes(), &bytes)?;
    batch.commit()?;
    ledger.append(EntryKind::Note, "sealed-verdict", json!({ "merkle_root": root, "arms": results.iter().map(|r| &r.arm).collect::<Vec<_>>(), "failures": failures.len() }))?;
    Ok(json!({ "status": "sealed-evaluated", "merkle_root": root, "failures": failures,
        "arms": results.iter().map(|r| json!({"arm": r.arm, "served": r.served, "coverage": r.coverage, "accuracy": r.accuracy.as_ref().map(|a| [a.lower, a.mean, a.upper]), "ece": r.ece,
            "certified_bits": r.sufficiency.as_ref().map(|s| s.certified_bits), "entropy": r.sufficiency.as_ref().map(|s| s.eval_entropy_bits),
            "runtime_gate": if r.runtime_gate["status"] == "evaluated" { r.runtime_gate["result"].clone() } else { r.runtime_gate.clone() },
            "decision_gate": r.decision_gate.as_ref().map(|g| if g["status"] == "evaluated" { g["result"].clone() } else { g.clone() }),
            "selective": r.selective.as_ref().map(|v| json!({ "status": v["status"], "coverage": v["coverage"], "risk_served": v["risk_served"], "verified": v["verified"] }))})).collect::<Vec<_>>() }))
}

/// The decision cohort and an admitted arm's readings over every row of `c`.
fn selective_inputs(common: &Common, c: &Cohort, arm: &str) -> Result<(Cohort, Vec<Cand>, String)> {
    let a = parse_arms(&[arm.to_string()])?.remove(0);
    if !a.admitted {
        return Err(Refusal::new(Code::ErrValidation, "the tier is calibrated only for an admitted panel", "pass name=panel.json"));
    }
    let k = autosense_pipeline::sealed_test::binary_positive_class(&common.data)
        .ok_or_else(|| Refusal::new(Code::ErrValidation, "the cohort names no decision anchor", "add y_bin_positive_class to the manifest"))?;
    let (sources, base) = autosense_pipeline::sealed_test::load_arm(&a)?;
    Ok((c.decision(k), readings(&sources, c, &base)?, a.name))
}

fn selective_probe(common: &Common, arm: &str, report: &Path, sealed_draw_arithmetic: bool) -> Result<Value> {
    use autosense_pipeline::selective_tier::{alpha, calibrate, design_grid};
    let store = Store::open_ro(&common.store)?;
    let c = Cohort::load(&common.data, &store, &common.dataset, Role::Selector, &[Split::DesignTrain, Split::DesignSelect])?;
    let (cb, cands, name) = selective_inputs(common, &c, arm)?;
    let grid = design_grid(&cb, &cands)?;
    let mut draw = if sealed_draw_arithmetic {
        let mut d = calibration_draw(common, &store)?;
        // Design-Select may hold more functions than the unseen splits; the exercise needs N >= n.
        let n = cb.rows(Split::DesignSelect).iter().map(|i| cb.group[*i]).collect::<std::collections::BTreeSet<_>>().len();
        d.population = d.population.map(|p| p.max(n));
        d
    } else {
        autosense_pipeline::selective_tier::Draw::design()
    };
    draw.serve = serve_rule_from_env()?;
    let (mut cal, cert) = calibrate(&cb, &cands, &grid, cb.rows(Split::DesignTrain), cb.rows(Split::DesignSelect), alpha(), draw)?;
    std::fs::write(report.with_extension("rows.jsonl"), cal["rows_jsonl"].as_str().unwrap_or_default()).map_err(io)?;
    cal.as_object_mut().map(|o| o.remove("rows_jsonl"));
    let gate = autosense::train_gate::train_gate_selective(true, cands.len(), cert);
    let body = json!({ "status": "selective-probe", "note": "design splits only: the 'calibration' here is on Design-Select, the split the grid was chosen on, so it is optimistic and certifies nothing",
        "dataset": common.dataset, "arm": name, "grid": grid, "calibration_on_design_select": cal, "gate_if_this_were_eval_certify": match gate { Ok(g) => json!(g), Err(r) => json!(r) } });
    std::fs::write(report, serde_json::to_vec_pretty(&body).map_err(io)?).map_err(io)?;
    Ok(json!({ "status": "selective-probe", "arm": body["arm"], "start": body["grid"]["start"], "certified": body["calibration_on_design_select"]["certified"], "gate": body["gate_if_this_were_eval_certify"] }))
}

/// SERVE_RULE=margin: the v5 serving rule (predeclaration v5). Unset or loosest: v4's, the loosest certified threshold.
/// The calibration's draw. If the seal held packages out (its seed ends `|held-out=a,b`), their functions are
/// counted from the cohort's atom list (names only) and left out of the sampled population.
fn calibration_draw(common: &Common, store: &Store) -> Result<autosense_pipeline::selective_tier::Draw> {
    let manifest = autosense::sealed::load_manifest(store, &common.dataset)?;
    let held: Vec<&str> = manifest.seed.rsplit_once("|held-out=").map(|(_, l)| l.split(',').filter(|p| !p.is_empty()).collect()).unwrap_or_default();
    let mut groups = std::collections::BTreeSet::new();
    if !held.is_empty() {
        let text = std::fs::read_to_string(common.data.join("atoms.jsonl")).map_err(io)?;
        for line in text.lines().filter(|l| !l.trim().is_empty()) {
            let v: Value = serde_json::from_str(line).map_err(|e| Refusal::new(Code::ErrValidation, e.to_string(), "regenerate the cohort"))?;
            let g = v["group"].as_str().unwrap_or_default();
            if held.iter().any(|p| g.strip_prefix(p).is_some_and(|r| r.starts_with("::"))) {
                groups.insert(g.to_owned());
            }
        }
    }
    autosense_pipeline::selective_tier::Draw::sealed_excluding(&manifest, groups.len())
}

fn serve_rule_from_env() -> Result<autosense::selective::ServeRule> {
    match std::env::var("SERVE_RULE").as_deref() {
        Ok("margin") => Ok(autosense::selective::ServeRule::Margin),
        Ok("loosest") | Err(_) => Ok(autosense::selective::ServeRule::Loosest),
        Ok(other) => Err(Refusal::new(Code::ErrValidation, format!("SERVE_RULE={other}"), "use margin or loosest")),
    }
}

fn selective_subject(arm: &str) -> String {
    format!("selective:{arm}")
}

fn selective_calibrate(common: &Common, arm: &str, report: &Path) -> Result<Value> {
    use autosense::selective::CALIBRATION_SHOTS;
    use autosense_pipeline::selective_tier::{alpha, calibrate, design_grid};
    let store = Store::open_rw(&common.store)?;
    let ledger = Ledger::new(&store);
    ledger.verify_chain()?;
    // The grid is fixed on design splits before any Eval-Certify label is read.
    let design = Cohort::load(&common.data, &store, &common.dataset, Role::Selector, &[Split::DesignTrain, Split::DesignSelect])?;
    let (cbd, cands_d, name) = selective_inputs(common, &design, arm)?;
    let subject = selective_subject(&name);
    if ledger.entries()?.iter().any(|e| e.subject == subject) {
        return Err(Refusal::new(Code::ErrValidation, format!("'{subject}' was already calibrated; the calibration is single-use"), "report the calibration on record"));
    }
    let grid = design_grid(&cbd, &cands_d)?;
    ledger.append(EntryKind::Note, &format!("{subject}:grid"), json!({ "grid": grid }))?;
    for _ in 0..CALIBRATION_SHOTS {
        ledger.reserve_eval_shot(&subject)?;
    }
    let c = Cohort::load(&common.data, &store, &common.dataset, Role::Certifier, &[Split::DesignTrain, Split::DesignSelect, Split::EvalCertify])?;
    let (cb, cands, _) = selective_inputs(common, &c, arm)?;
    let train: Vec<usize> = [Split::DesignTrain, Split::DesignSelect].iter().flat_map(|s| cb.rows(*s)).collect();
    // The calibration functions are a without-replacement draw from the functions the design-fitted predictor
    // never saw (Eval-Certify and Sealed-Final), read in an order fixed by the seal seed (predeclaration v4, section 4).
    let mut draw = calibration_draw(common, &store)?;
    draw.serve = serve_rule_from_env()?;
    let (mut cal, cert) = calibrate(&cb, &cands, &grid, train, cb.rows(Split::EvalCertify), alpha(), draw)?;
    let rows_file = cal["rows_jsonl"].as_str().unwrap_or_default().to_owned();
    cal.as_object_mut().map(|o| o.remove("rows_jsonl"));
    std::fs::write(report.with_extension("rows.jsonl"), &rows_file).map_err(io)?;
    cal["rows_jsonl_sha256"] = json!(hex::encode(<sha2::Sha256 as sha2::Digest>::digest(rows_file.as_bytes())));
    let gate = autosense::train_gate::train_gate_selective(true, cands.len(), cert);
    let gate_v = match &gate { Ok(g) => json!({ "status": "UNLOCKED_PARTIAL", "certificate": g }), Err(r) => json!({ "status": "refused", "refusal": r }) };
    ledger.append(EntryKind::EvalCertifyResult, &subject, json!({ "certificate": cert, "gate": gate_v, "panel": cands.iter().map(|k| k.source.sha256()).collect::<Vec<_>>() }))?;
    let body = json!({ "status": "selective-calibration", "dataset": common.dataset, "arm": name, "shots": CALIBRATION_SHOTS, "grid": grid, "calibration": cal, "gate": gate_v });
    std::fs::write(report, serde_json::to_vec_pretty(&body).map_err(io)?).map_err(io)?;
    Ok(json!({ "status": "selective-calibration", "arm": name, "certified": cert, "gate": body["gate"]["status"] }))
}

/// The certificate the ledger holds for `arm`, if its calibration unlocked the tier.
fn selective_certificate(ledger: &Ledger, arm: &str) -> Result<std::result::Result<autosense::train_gate::SelectiveCertificate, Value>> {
    let subject = selective_subject(arm);
    let e = ledger.entries()?.into_iter().find(|e| e.kind == EntryKind::EvalCertifyResult && e.subject == subject);
    Ok(match e {
        None => Err(json!({ "status": "not calibrated", "reason": format!("no ledger result for '{subject}'") })),
        Some(e) if e.payload["gate"]["status"] == "UNLOCKED_PARTIAL" => serde_json::from_value(e.payload["gate"]["certificate"].clone()).map_err(|err| json!({ "status": "unreadable", "reason": err.to_string() })),
        Some(e) => Err(json!({ "status": "not served", "reason": "the calibration did not unlock the tier", "gate": e.payload["gate"] })),
    })
}

/// D22 on the sealed rows for each named arm: the ledger's certificate, the predictor
/// fitted on the two design splits, and the Ward guard on served answers only.
fn attach_selective(common: &Common, ledger: &Ledger, c: &Cohort, scored: &mut [autosense_pipeline::sealed_test::Scored], names: &[String], rows: &[usize], out_dir: Option<&Path>) -> Result<()> {
    let Some(k) = autosense_pipeline::sealed_test::binary_positive_class(&common.data) else { return Ok(()) };
    let cb = c.decision(k);
    let train: Vec<usize> = [Split::DesignTrain, Split::DesignSelect].iter().flat_map(|s| cb.rows(*s)).collect();
    let draw = autosense_pipeline::selective_tier::Draw::sealed(&autosense::sealed::load_manifest(ledger.store(), &common.dataset)?)?;
    for name in names {
        let Some(s) = scored.iter_mut().find(|s| &s.result.arm == name) else { continue };
        let v = match selective_certificate(ledger, name)? {
            Err(v) => v,
            Ok(cert) => match autosense_pipeline::selective_tier::evaluate(&cb, &s.cands, &cert, train.clone(), rows.to_vec(), draw) {
                Err(e) => json!({ "status": "refused", "refusal": e }),
                Ok((mut v, answers)) => {
                    v["certificate"] = json!(cert);
                    let rows_file = v["rows_jsonl"].as_str().unwrap_or_default().to_owned();
                    v.as_object_mut().map(|o| o.remove("rows_jsonl"));
                    v["rows_jsonl_sha256"] = json!(hex::encode(<sha2::Sha256 as sha2::Digest>::digest(rows_file.as_bytes())));
                    if let Some(dir) = out_dir {
                        let _ = std::fs::write(dir.join(format!("selective_{name}_rows.jsonl")), &rows_file);
                    }
                    #[cfg(feature = "ward")]
                    {
                        v["ward_on_served"] = match autosense_pipeline::ward_gate::WardGate::fit(&cb, &s.cands, &format!("{}#y_bin", common.dataset)) {
                            Ok(g) => judge(&cb, &g, &s.cands, rows, &answers),
                            Err(e) => json!({ "status": "refused", "refusal": e }),
                        };
                    }
                    #[cfg(not(feature = "ward"))]
                    {
                        let _ = &answers;
                        v["ward_on_served"] = json!({ "status": "not built", "reason": "this binary was built without the `ward` feature" });
                    }
                    v
                }
            },
        };
        s.result.selective = Some(v);
    }
    Ok(())
}

fn score_post_seal(common: &Common, arm: &str, predictions: &Path, report: &Path) -> Result<Value> {
    use autosense_pipeline::sealed_test::score_predictions;
    let store = Store::open_rw(&common.store)?;
    let ledger = Ledger::new(&store);
    ledger.verify_chain()?;
    let ids = autosense::sealed::spent_sealed_ids(&store, &common.dataset)?;
    let c = Cohort::with_sealed(&common.data, &store, &common.dataset, ids)?;
    let sealed = c.rows(Split::SealedFinal);
    let r = score_predictions(&c, &sealed, predictions, arm)?;
    let sha = sha256_of(predictions)?;
    let v = json!({ "status": "post-seal-supplement", "dataset": common.dataset, "split": "sealed-final", "rows": sealed.len(),
        "note": "scored after the seal was spent; not part of the sealed verdict", "predictions_sha256": sha, "arm": r });
    std::fs::write(report, serde_json::to_vec_pretty(&v).map_err(io)?).map_err(io)?;
    ledger.append(EntryKind::Note, "post-seal-supplement", json!({ "arm": arm, "predictions_sha256": sha }))?;
    Ok(json!({ "status": "post-seal-supplement", "arm": arm, "rows": sealed.len(), "coverage": r.coverage,
        "accuracy": r.accuracy.as_ref().map(|a| [a.lower, a.mean, a.upper]), "ece": r.ece }))
}

fn describe_inputs(common: &Common) -> Result<Value> {
    let store = Store::open_ro(&common.store)?;
    let c = Cohort::load(&common.data, &store, &common.dataset, Role::Proposer, &[Split::DesignTrain])?;
    // A few whole Design-Train groups, so a proposer can see what stays fixed inside one.
    let groups: Vec<Value> = (0..c.group_name.len())
        .step_by((c.group_name.len() / 6).max(1))
        .take(6)
        .map(|g| {
            let rows: Vec<usize> = (0..c.atoms.len()).filter(|i| c.group[*i] == g).take(4).collect();
            json!({ "label": c.y[rows[0]], "records": rows.iter().map(|i| { let a = &c.atoms[*i]; json!({ "table": a.table.iter().map(|v| v.round() as i64).collect::<Vec<_>>(), "graph": a.graph, "text": a.text }) }).collect::<Vec<_>>() })
        })
        .collect();
    Ok(json!({ "rows": c.atoms.len(), "table_columns": 8, "graph_columns": 4, "word_fields": autosense_pipeline::search::word_fields(&c.atoms), "group_samples": groups }))
}

fn import_llm(common: &Common, raw: &Path, out: &Path, generation: u32, model_sha256: &str, prompt_sha256: &str) -> Result<Value> {
    let store = Store::open_rw(&common.store)?;
    let c = Cohort::load(&common.data, &store, &common.dataset, Role::Proposer, &[Split::DesignTrain])?;
    let fields = autosense_pipeline::search::word_fields(&c.atoms);
    let ctx = autosense_pipeline::llm_import::Ctx { atoms: &c.atoms, group: &c.group, fields: &fields };
    std::fs::create_dir_all(out).map_err(io)?;
    let ledger = Ledger::new(&store);
    let (mut accepted, mut rejected, mut duplicates) = (Vec::new(), Vec::new(), 0usize);
    let mut seen = std::collections::BTreeSet::new();
    let mut batch = store.batch();
    for (n, line) in std::fs::read_to_string(raw).map_err(io)?.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let parsed: std::result::Result<Value, String> = serde_json::from_str(line).map_err(|e| format!("not JSON: {e}"));
        match parsed.and_then(|v| autosense_pipeline::llm_import::import(&v, "local-llm", &ctx)) {
            Ok(spec) => {
                // Two texts for one function are one candidate.
                if !seen.insert(spec.values(&c.atoms)) {
                    duplicates += 1;
                    continue;
                }
                let sha = spec.sha256();
                let body = json!({ "arm": "local-llm", "generation": generation, "model_sha256": model_sha256, "prompt_sha256": prompt_sha256, "show": spec.expr.show(), "source": Source::Dsl { spec } });
                let bytes = serde_json::to_vec_pretty(&body).map_err(io)?;
                std::fs::write(out.join(format!("{sha}.json")), &bytes).map_err(io)?;
                batch.put(Cf::Proposals, format!("{}\x1f{sha}", common.dataset).as_bytes(), &bytes)?;
                accepted.push(json!({ "sha256": sha, "show": body["show"] }));
            }
            Err(reason) => rejected.push(json!({ "line": n + 1, "code": "ERR_SYNTAX_OR_SANDBOX", "status": "COMPILE_REJECTED", "reason": reason, "raw": line.chars().take(300).collect::<String>() })),
        }
    }
    batch.commit()?;
    ledger.append(EntryKind::Note, "import-llm", json!({ "generation": generation, "model_sha256": model_sha256, "prompt_sha256": prompt_sha256, "accepted": accepted, "rejected": rejected, "duplicates": duplicates }))?;
    Ok(json!({ "status": "imported", "generation": generation, "accepted": accepted, "rejected": rejected, "duplicates": duplicates }))
}

fn mine_collisions(common: &Common, panel: &Path, split: &str, keep: usize, out: &Path) -> Result<Value> {
    let store = Store::open_rw(&common.store)?;
    let c = Cohort::load(&common.data, &store, &common.dataset, Role::Proposer, &[Split::parse(split)?])?;
    let cands = readings(&load_sources(panel)?, &c, panel)?;
    let report = autosense_pipeline::collisions::mine(&c, &cands, keep)?;
    let mut batch = store.batch();
    for (i, col) in report.collisions.iter().enumerate() {
        batch.put(Cf::Collisions, format!("{}\x1f{i:06}", common.dataset).as_bytes(), &serde_json::to_vec(col).map_err(io)?)?;
    }
    batch.commit()?;
    std::fs::write(out, serde_json::to_vec_pretty(&report).map_err(io)?).map_err(io)?;
    Ledger::new(&store).append(EntryKind::Note, "mine-collisions", json!({ "split": split, "rows": report.rows, "collisions_kept": report.collisions.len(), "mean_surprise_bits": report.mean_surprise_bits }))?;
    Ok(json!({ "status": "mined", "rows": report.rows, "collisions_found": report.collisions_found, "kept": report.collisions.len(),
        "mean_surprise_bits": report.mean_surprise_bits, "label_entropy_bits": report.label_entropy_bits, "high_loss_by_label": report.high_loss_by_label, "out": out }))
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

#[cfg(not(feature = "kernel"))]
fn measure_kernel(_: &Common, _: &Path, _: f64, _: usize, _: usize, _: &str, _: &Path) -> Result<Value> {
    Err(Refusal::new(Code::ErrValidation, "this binary was built without the kernel feature", "build with --features kernel"))
}

#[cfg(feature = "kernel")]
fn measure_kernel(common: &Common, panel: &Path, recall_gate: f64, knn: usize, top_k: usize, graph: &str, report_path: &Path) -> Result<Value> {
    if graph != "concatenated" && graph != "rank-fused" {
        return Err(Refusal::new(Code::ErrValidation, format!("unknown graph '{graph}'"), "use concatenated or rank-fused"));
    }
    if recall_gate < autosense::contract::KERNEL_RECALL_GATE {
        return Err(Refusal::new(Code::ErrValidation, format!("recall gate {recall_gate} is below the contract's {}", autosense::contract::KERNEL_RECALL_GATE), "the gate is a constant"));
    }
    let store = Store::open_rw(&common.store)?;
    let c = Cohort::load(&common.data, &store, &common.dataset, Role::Certifier, &[Split::DesignTrain, Split::DesignSelect, Split::EvalCertify])?;
    let (sources, base): (Vec<Source>, &Path) = if panel.is_dir() {
        (load_sources(panel)?, panel)
    } else {
        (serde_json::from_value(read_json(panel)?["panel"].clone()).map_err(io)?, panel.parent().unwrap_or(Path::new(".")))
    };
    let cands = readings(&sources, &c, base)?;
    // One vector per atom: every instrument's reading scaled to unit norm, side by side.
    let vector = |i: usize| -> Vec<f32> {
        cands.iter().flat_map(|k| {
            let r = k.reading.row(i);
            let n = r.iter().map(|v| v * v).sum::<f64>().sqrt();
            r.iter().map(move |v| if n > 0.0 { (v / n) as f32 } else { 0.0 }).collect::<Vec<_>>()
        }).collect()
    };
    let rows = |splits: &[Split]| -> Vec<(String, Vec<f32>)> { splits.iter().flat_map(|s| c.rows(*s)).map(|i| (c.atoms[i].id.clone(), vector(i))).collect() };
    let corpus = rows(&[Split::DesignTrain, Split::DesignSelect]);
    let group: Vec<usize> = [Split::DesignTrain, Split::DesignSelect].iter().flat_map(|s| c.rows(*s)).map(|i| c.group[i]).collect();
    // Every design row is a refinement query, searched against the other lineage groups.
    let design_queries: Vec<usize> = (0..corpus.len()).collect();
    let queries = rows(&[Split::EvalCertify]);
    let mut blocks = Vec::new();
    let mut at = 0usize;
    for k in &cands {
        blocks.push((at, k.reading.cols));
        at += k.reading.cols;
    }
    let report = autosense_kernel::measure_with(&corpus, &group, &design_queries, &queries, knn, top_k, recall_gate, (graph == "rank-fused").then_some(blocks.as_slice()))
        .map_err(|e| Refusal::new(Code::ErrValidation, e, "inspect the panel readings"))?;
    let body = json!({ "status": "kernel", "dataset": common.dataset, "panel": sources.iter().map(Source::name).collect::<Vec<_>>(), "panel_sha256": sources.iter().map(Source::sha256).collect::<Vec<_>>(), "kernel": report });
    std::fs::write(report_path, serde_json::to_vec_pretty(&body).map_err(io)?).map_err(io)?;
    Ledger::new(&store).append(EntryKind::Note, "measure-kernel", body.clone())?;
    Ok(json!({ "status": "kernel", "instruments": sources.len(), "corpus_rows": report.corpus_rows, "queries": report.queries, "kernel_fraction_at_gate": report.kernel_fraction_at_gate,
        "routed_fraction_at_gate": report.routed_fraction_at_gate, "routed_scanned_at_gate": report.routed_scanned_at_gate,
        "points": report.points.iter().map(|p| json!([p.support_queries, p.fraction, p.tie_aware_recall, p.calyx_id_overlap_recall, p.routed_recall, p.routed_scanned_fraction])).collect::<Vec<_>>() }))
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    if let Cmd::DryRunArms { common, .. } | Cmd::OpenSealedTest { common, .. } = &cli.cmd {
        autosense_pipeline::sealed_test::BINARY_POSITIVE.with(|b| b.set(autosense_pipeline::sealed_test::binary_positive_class(&common.data)));
    }
    let out = match cli.cmd {
        Cmd::ProposeWake { common, arm, budget, out, split } => propose_wake(&common, &arm, budget, &out, &split),
        Cmd::Probe { common, proposal } => probe(&common, &proposal),
        Cmd::BaselineVerdict { common, proposals, report } => baseline_verdict(&common, &proposals, &report),
        Cmd::MeasureKernel { common, panel, recall_gate, knn, top_k, graph, report } => measure_kernel(&common, &panel, recall_gate, knn, top_k, &graph, &report),
        Cmd::MineCollisions { common, panel, split, keep, out } => mine_collisions(&common, &panel, &split, keep, &out),
        Cmd::DescribeInputs { common } => describe_inputs(&common),
        Cmd::ImportLlm { common, raw, out, generation, model_sha256, prompt_sha256 } => import_llm(&common, &raw, &out, generation, &model_sha256, &prompt_sha256),
        Cmd::DryRunArms { common, arms, accept_error_ceiling, report, selective } => dry_run_arms(&common, &arms, accept_error_ceiling, &report, &selective),
        Cmd::SelectiveProbe { common, arm, report, sealed_draw_arithmetic } => selective_probe(&common, &arm, &report, sealed_draw_arithmetic),
        Cmd::SelectiveCalibrate { common, arm, report } => selective_calibrate(&common, &arm, &report),
        Cmd::OpenSealedTest { common, arms, arm1_cmd, accept_error_ceiling, out, confirm_single_use, no_runtime_gate, selective } => {
            open_sealed_test(&common, &arms, arm1_cmd.as_deref(), accept_error_ceiling, &out, confirm_single_use, no_runtime_gate, &selective)
        }
        Cmd::ScorePostSeal { common, arm, predictions, report } => score_post_seal(&common, &arm, &predictions, &report),
        Cmd::GateProbe { common, arm, report } => gate_probe(&common, &arm, &report),
        Cmd::VerifyFsv { common, run } => verify_fsv(&common, &run),
        Cmd::AssaySleep { common, proposals, panel, planted_truth, report, order, max_shots } => assay_sleep(&common, &proposals, &panel, &planted_truth, &report, order, max_shots),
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
