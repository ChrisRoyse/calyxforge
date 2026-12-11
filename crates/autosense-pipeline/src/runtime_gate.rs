//! The runtime gate's two tiers, as far as they need no Calyx code.
//!
//! Tier 1, the formal verifier, is exact: a query either satisfies every
//! invariant or it is refused with the first one it breaks. It never weighs
//! evidence. Tier 2, the Ward guard, is statistical; this module only builds
//! the vectors it compares (the Calyx calls live in `autosense-ward`).
//!
//! Slot geometry. For an admitted sense `m` and a claimed label `l`:
//!   produced = the sense's reading of the query, minus the Design-Train mean;
//!   matched  = the centred reading of the Design-Train record with label `l`
//!              that lies closest to the query in this sense: the memory the
//!              claim would be matched to.
//! Ward scores the pair by cosine. (A class mean was tried first as the
//! matched vector and Calyx's calibration rejected most correct answers: one
//! label can map to several values of a sense, and their mean is none of
//! them.) A sense that reads only part of the label has the same exemplars
//! for labels it cannot tell apart, so it can never reject those;
//! `separable` records which label pairs a slot can speak to (a record of
//! one label rarely has a look-alike exemplar under the other), and
//! calibration uses a slot's known-bad scores only from pairs it can.

use crate::candidates::Source;
use crate::cohort::Atom;
use autosense_assay::mat::Mat;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;

/// A record "finds a look-alike" under another label when one of that
/// label's exemplars has cosine at least this with it.
pub const SEPARABLE_COS: f64 = 0.99;
/// A slot can tell label `a` from label `b` when fewer than this share of
/// label-`a` records find a look-alike under `b`.
pub const OVERLAP_MAX: f64 = 0.5;
/// Table entries are an integer in 0..=5 plus noise of standard deviation 0.1.
pub const TABLE_RANGE: (f64, f64) = (-1.0, 6.0);
pub const GRAPH_MAX: u64 = 5;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "code", content = "detail")]
pub enum FormalRefusal {
    /// The query's id is not an atom of the sealed corpus.
    #[serde(rename = "NOT_IN_CORPUS")]
    NotInCorpus(String),
    /// The id is known but the bytes are not the ones the corpus holds.
    #[serde(rename = "CONTENT_ADDRESS_MISMATCH")]
    ContentMismatch(String),
    /// A field is missing, non-finite or outside its declared range.
    #[serde(rename = "SCHEMA_INVALID")]
    Schema(String),
    /// The claimed answer is not a member of the label set.
    #[serde(rename = "OUT_OF_SCOPE")]
    OutOfScope(String),
    /// A sense read the same query twice and disagreed with itself.
    #[serde(rename = "ERR_NONDETERMINISTIC_TRANSFORM")]
    Nondeterministic(String),
}

/// SHA-256 over an unambiguous encoding of the atom: every field is length-
/// or width-delimited, floats by their bit patterns.
pub fn content_address(a: &Atom) -> String {
    let mut h = Sha256::new();
    h.update((a.id.len() as u64).to_le_bytes());
    h.update(a.id.as_bytes());
    a.table.iter().for_each(|v| h.update(v.to_bits().to_le_bytes()));
    a.graph.iter().for_each(|v| h.update(v.to_le_bytes()));
    h.update((a.text.len() as u64).to_le_bytes());
    h.update(a.text.as_bytes());
    hex::encode(h.finalize())
}

pub struct FormalIndex {
    address: HashMap<String, String>,
    pub classes: usize,
}

impl FormalIndex {
    pub fn build(atoms: &[Atom], classes: usize) -> Self {
        Self { address: atoms.iter().map(|a| (a.id.clone(), content_address(a))).collect(), classes }
    }

    /// Every invariant, in a fixed order; the first broken one is returned.
    pub fn check(&self, atom: &Atom, label: Option<usize>, senses: &[&Source]) -> Result<(), FormalRefusal> {
        if let Some((j, v)) = atom.table.iter().enumerate().find(|(_, v)| !v.is_finite() || **v < TABLE_RANGE.0 || **v > TABLE_RANGE.1) {
            return Err(FormalRefusal::Schema(format!("table[{j}] = {v} is not a finite number in [{}, {}]", TABLE_RANGE.0, TABLE_RANGE.1)));
        }
        if let Some((j, v)) = atom.graph.iter().enumerate().find(|(_, v)| **v > GRAPH_MAX) {
            return Err(FormalRefusal::Schema(format!("graph[{j}] = {v} exceeds {GRAPH_MAX}")));
        }
        if atom.text.trim().is_empty() {
            return Err(FormalRefusal::Schema("text is empty".into()));
        }
        match label {
            Some(l) if l < self.classes => {}
            Some(l) => return Err(FormalRefusal::OutOfScope(format!("label {l} is not in 0..{}", self.classes))),
            None => return Err(FormalRefusal::OutOfScope("no label was given".into())),
        }
        match self.address.get(&atom.id) {
            None => return Err(FormalRefusal::NotInCorpus(atom.id.clone())),
            Some(want) if *want != content_address(atom) => return Err(FormalRefusal::ContentMismatch(atom.id.clone())),
            Some(_) => {}
        }
        for s in senses {
            if let Source::Dsl { spec } = s {
                let one = std::slice::from_ref(atom);
                if spec.values(one) != spec.values(one) {
                    return Err(FormalRefusal::Nondeterministic(spec.name.clone()));
                }
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SlotModel {
    pub name: String,
    pub mean: Vec<f64>,
    /// The distinct centred readings of each label's Design-Train records.
    pub exemplars: Vec<Vec<Vec<f32>>>,
    /// `separable[a][b]`: the slot can tell label `a` from label `b`.
    pub separable: Vec<Vec<bool>>,
}

fn cosine(a: &[f32], b: &[f32]) -> Option<f64> {
    let (mut dot, mut na, mut nb) = (0.0f64, 0.0f64, 0.0f64);
    for (x, y) in a.iter().zip(b) {
        dot += f64::from(*x) * f64::from(*y);
        na += f64::from(*x) * f64::from(*x);
        nb += f64::from(*y) * f64::from(*y);
    }
    (na > 0.0 && nb > 0.0 && a.len() == b.len()).then(|| dot / (na.sqrt() * nb.sqrt()))
}

impl SlotModel {
    /// Fits on `rows` of `reading` (Design-Train).
    pub fn fit(name: &str, reading: &Mat, rows: &[usize], y: &[usize], classes: usize) -> Self {
        let d = reading.cols;
        let mut mean = vec![0.0; d];
        rows.iter().for_each(|i| reading.row(*i).iter().zip(&mut mean).for_each(|(v, m)| *m += v));
        mean.iter_mut().for_each(|m| *m /= rows.len().max(1) as f64);
        let mut model = Self { name: name.into(), mean, exemplars: vec![Vec::new(); classes], separable: vec![vec![false; classes]; classes] };
        let mut seen = std::collections::HashSet::new();
        let produced: Vec<Vec<f32>> = rows.iter().map(|i| model.produced(reading.row(*i))).collect();
        for (v, &i) in produced.iter().zip(rows) {
            if seen.insert((y[i], v.iter().map(|x| x.to_bits()).collect::<Vec<_>>())) {
                model.exemplars[y[i]].push(v.clone());
            }
        }
        // overlap[a][b]: share of label-a records that find a look-alike among label b's exemplars.
        let mut hits = vec![vec![0usize; classes]; classes];
        let mut counts = vec![0usize; classes];
        for (v, &i) in produced.iter().zip(rows) {
            counts[y[i]] += 1;
            for b in 0..classes {
                if b != y[i] && model.exemplars[b].iter().any(|e| cosine(v, e).is_some_and(|c| c >= SEPARABLE_COS)) {
                    hits[y[i]][b] += 1;
                }
            }
        }
        for a in 0..classes {
            for b in 0..classes {
                model.separable[a][b] = a != b && counts[a] > 0 && !model.exemplars[b].is_empty() && (hits[a][b] as f64) < OVERLAP_MAX * counts[a] as f64;
            }
        }
        model
    }

    pub fn produced(&self, reading_row: &[f64]) -> Vec<f32> {
        reading_row.iter().zip(&self.mean).map(|(v, m)| (v - m) as f32).collect()
    }

    /// The exemplar of `label` nearest to `produced`; empty if the label has none.
    pub fn matched(&self, label: usize, produced: &[f32]) -> Vec<f32> {
        self.exemplars
            .get(label)
            .and_then(|e| e.iter().max_by(|a, b| cosine(produced, a).unwrap_or(-2.0).total_cmp(&cosine(produced, b).unwrap_or(-2.0))))
            .cloned()
            .unwrap_or_default()
    }
}

/// The true labels a claim of `claimed` could be hiding: those no slot can
/// tell from it. A guard may serve the claim only when this is empty.
pub fn uncovered_for(slots: &[&SlotModel], classes: usize, claimed: usize) -> Vec<usize> {
    (0..classes).filter(|a| *a != claimed && !slots.iter().any(|s| s.separable[*a][claimed])).collect()
}

/// Label pairs `(true, claimed)` that no slot can tell apart. A guard over
/// these slots would accept such a wrong claim every time.
pub fn uncovered_pairs(slots: &[&SlotModel], classes: usize) -> Vec<(usize, usize)> {
    (0..classes).flat_map(|a| (0..classes).map(move |b| (a, b))).filter(|(a, b)| a != b && !slots.iter().any(|s| s.separable[*a][*b])).collect()
}
