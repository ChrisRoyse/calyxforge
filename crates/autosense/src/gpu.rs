//! GPU exclusivity preflight.
//!
//! Owner ruling T1 (issue #3): the GPU is exclusive during runs. The owner
//! stops other tenants; this code only observes and refuses. It never stops,
//! signals or restarts a process.

use crate::contract::MIN_FREE_VRAM_MIB;
use crate::error::{Code, Refusal, Result};
use serde::{Deserialize, Serialize};
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tenant {
    pub pid: u32,
    pub name: String,
    pub used_mib: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GpuSnapshot {
    pub total_mib: u64,
    pub used_mib: u64,
    pub tenants: Vec<Tenant>,
}

impl GpuSnapshot {
    pub fn free_mib(&self) -> u64 {
        self.total_mib.saturating_sub(self.used_mib)
    }
}

fn bad(what: &str, detail: impl std::fmt::Display) -> Refusal {
    Refusal::new(
        Code::ErrGpuNotExclusive,
        format!("{what}: {detail}"),
        "nvidia-smi must be present and report one GPU; no CPU fallback is taken",
    )
}

/// Parses `memory.total, memory.used` (one line) and zero or more
/// `pid, process_name, used_memory` lines, both `csv,noheader,nounits`.
pub fn parse(gpu_csv: &str, apps_csv: &str) -> Result<GpuSnapshot> {
    let lines: Vec<&str> = gpu_csv.lines().filter(|l| !l.trim().is_empty()).collect();
    if lines.len() != 1 {
        return Err(bad("expected exactly one GPU", lines.len()));
    }
    let nums: Vec<&str> = lines[0].split(',').map(str::trim).collect();
    if nums.len() != 2 {
        return Err(bad("unreadable GPU memory line", lines[0]));
    }
    let total_mib: u64 = nums[0].parse().map_err(|e| bad("memory.total", e))?;
    let used_mib: u64 = nums[1].parse().map_err(|e| bad("memory.used", e))?;
    let mut tenants = Vec::new();
    for line in apps_csv.lines().filter(|l| !l.trim().is_empty()) {
        let f: Vec<&str> = line.split(',').map(str::trim).collect();
        if f.len() != 3 {
            return Err(bad("unreadable compute-apps line", line));
        }
        tenants.push(Tenant {
            pid: f[0].parse().map_err(|e| bad("pid", e))?,
            name: f[1].to_owned(),
            used_mib: f[2].parse().map_err(|e| bad("used_memory", e))?,
        });
    }
    Ok(GpuSnapshot { total_mib, used_mib, tenants })
}

fn smi(args: &[&str]) -> Result<String> {
    let out = Command::new("nvidia-smi").args(args).output().map_err(|e| bad("run nvidia-smi", e))?;
    if !out.status.success() {
        return Err(bad("nvidia-smi failed", String::from_utf8_lossy(&out.stderr)));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

pub fn snapshot() -> Result<GpuSnapshot> {
    let gpu = smi(&["--query-gpu=memory.total,memory.used", "--format=csv,noheader,nounits"])?;
    let apps =
        smi(&["--query-compute-apps=pid,process_name,used_memory", "--format=csv,noheader,nounits"])?;
    parse(&gpu, &apps)
}

/// Refuses unless at least [`MIN_FREE_VRAM_MIB`] is free.
pub fn require_exclusive(snap: &GpuSnapshot) -> Result<()> {
    if snap.free_mib() >= MIN_FREE_VRAM_MIB {
        return Ok(());
    }
    let who: Vec<String> =
        snap.tenants.iter().map(|t| format!("pid {} {} {} MiB", t.pid, t.name, t.used_mib)).collect();
    Err(Refusal::new(
        Code::ErrGpuNotExclusive,
        format!(
            "{} MiB free of {}, below the {MIN_FREE_VRAM_MIB} MiB a run requires; tenants: [{}]",
            snap.free_mib(),
            snap.total_mib,
            who.join("; ")
        ),
        "the owner frees the GPU before a run; AutoSense does not stop other tenants",
    ))
}
