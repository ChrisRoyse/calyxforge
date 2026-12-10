//! Writes a ShadowBox.v1 cohort to a directory.
//!
//! `shadows.jsonl` and `atoms.jsonl` are what a proposer may be shown.
//! `truth/` holds the hidden constants and is never an input to any transform.

use autosense_shadowbox::{Truth, generate};
use clap::Parser;
use rand::Rng;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Parser)]
#[command(name = "shadowbox-gen")]
struct Cli {
    #[arg(long)]
    out: PathBuf,
    #[arg(long, default_value_t = 20261210)]
    seed: u64,
    #[arg(long, default_value_t = 1200)]
    trajectories: usize,
    /// Trajectories of the decoy cohort, whose label is independent noise.
    #[arg(long, default_value_t = 100)]
    decoy_trajectories: usize,
}

fn write_lines<T: serde::Serialize>(path: &Path, rows: &[T]) -> std::io::Result<String> {
    let mut body = String::new();
    for r in rows {
        body.push_str(&serde_json::to_string(r).expect("serialisable"));
        body.push('\n');
    }
    fs::write(path, &body)?;
    Ok(hex::encode(Sha256::digest(body.as_bytes())))
}

fn anchors(truths: &[Truth], labels: impl Fn(&Truth) -> u64, source: &str) -> Vec<serde_json::Value> {
    truths
        .iter()
        .map(|t| json!({ "id": t.id, "y": labels(t), "source": source, "confidence": 1.0 }))
        .collect()
}

fn main() -> std::io::Result<()> {
    let cli = Cli::parse();
    if cli.out.exists() {
        eprintln!("refusing to write into existing path {}", cli.out.display());
        std::process::exit(2);
    }
    fs::create_dir_all(cli.out.join("truth"))?;
    fs::create_dir_all(cli.out.join("decoy/truth"))?;
    let mut hashes = BTreeMap::new();

    let (shadows, truths) = generate(cli.seed, "sb1", cli.trajectories);
    let atoms: Vec<_> = truths.iter().map(|t| json!({ "id": t.id, "group": t.group })).collect();
    hashes.insert("atoms.jsonl", write_lines(&cli.out.join("atoms.jsonl"), &atoms)?);
    hashes.insert("shadows.jsonl", write_lines(&cli.out.join("shadows.jsonl"), &shadows)?);
    hashes.insert(
        "anchors.jsonl",
        write_lines(&cli.out.join("anchors.jsonl"), &anchors(&truths, |t| t.y, "shadowbox.v1 generator"))?,
    );
    hashes.insert("truth/truth.jsonl", write_lines(&cli.out.join("truth/truth.jsonl"), &truths)?);

    // Decoy: same world, label drawn independently of everything, per trajectory.
    let (d_shadows, d_truths) = generate(cli.seed ^ 0xDEC0_DEC0, "sb1decoy", cli.decoy_trajectories);
    let mut rng = ChaCha8Rng::seed_from_u64(cli.seed ^ 0x0015_E0FF);
    let mut noise: BTreeMap<String, u64> = BTreeMap::new();
    for t in &d_truths {
        noise.entry(t.group.clone()).or_insert_with(|| rng.random_range(0..6));
    }
    let d_atoms: Vec<_> = d_truths.iter().map(|t| json!({ "id": t.id, "group": t.group })).collect();
    hashes.insert("decoy/atoms.jsonl", write_lines(&cli.out.join("decoy/atoms.jsonl"), &d_atoms)?);
    hashes.insert("decoy/shadows.jsonl", write_lines(&cli.out.join("decoy/shadows.jsonl"), &d_shadows)?);
    hashes.insert(
        "decoy/anchors.jsonl",
        write_lines(
            &cli.out.join("decoy/anchors.jsonl"),
            &anchors(&d_truths, |t| noise[&t.group], "shadowbox.v1 generator (independent noise label)"),
        )?,
    );
    hashes.insert(
        "decoy/truth/truth.jsonl",
        write_lines(&cli.out.join("decoy/truth/truth.jsonl"), &d_truths)?,
    );

    let manifest = json!({
        "dataset": "shadowbox.v1",
        "seed": cli.seed,
        "trajectories": cli.trajectories,
        "decoy_trajectories": cli.decoy_trajectories,
        "atoms": truths.len(),
        "decoy_atoms": d_truths.len(),
        "sha256": hashes,
    });
    fs::write(cli.out.join("manifest.json"), serde_json::to_string_pretty(&manifest).expect("json"))?;
    println!("{manifest}");
    Ok(())
}
