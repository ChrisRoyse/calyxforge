//! Module 1: CollisionMiner. Design-Train only.
//!
//! A collision is a pair of atoms the frozen panel reads as near neighbours
//! while their anchors differ: the panel cannot tell apart two things the
//! outcome does. The miner also reports where the baseline's surprise is
//! highest. Its packets are what a proposer is shown; they never contain an
//! atom of Design-Select, Eval-Certify or Sealed-Final, because the cohort
//! handed to it holds none.

use crate::anchors::Outcome;
use crate::cohort::Cohort;
use crate::sleep::Cand;
use autosense_assay::stack::{Reading, StackOpts, group_folds};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Collision {
    pub a: String,
    pub b: String,
    pub phi_cosine: f64,
    pub y_a: usize,
    pub y_b: usize,
    pub surprise_a_bits: f64,
    pub surprise_b_bits: f64,
    pub shadows_a: Value,
    pub shadows_b: Value,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CollisionReport {
    pub rows: usize,
    pub panel: Vec<String>,
    pub mean_surprise_bits: f64,
    pub label_entropy_bits: f64,
    pub collisions_found: usize,
    pub collisions: Vec<Collision>,
    /// Top-decile surprise rows counted by anchor label.
    pub high_loss_by_label: Vec<(usize, usize)>,
}

fn shadows(c: &Cohort, i: usize) -> Value {
    let a = &c.atoms[i];
    json!({ "table": a.table.iter().map(|v| (v * 100.0).round() / 100.0).collect::<Vec<_>>(), "graph": a.graph, "text": a.text })
}

/// `c` must hold Design-Train rows only. Keeps the `keep` most similar
/// colliding pairs, at most one per atom.
pub fn mine(c: &Cohort, panel: &[Cand], keep: usize) -> autosense::error::Result<CollisionReport> {
    let n = c.atoms.len();
    let classes = c.y.iter().max().map_or(2, |m| m + 1).max(2);
    // Cross-fitted baseline surprise: each fold is scored by models fitted on the others.
    let folds = group_folds(&c.group, 5, 0xC011);
    let mut surprise = vec![0.0; n];
    for f in 0..5 {
        let eval: Vec<usize> = (0..n).filter(|i| folds[*i] == f).collect();
        let train: Vec<usize> = (0..n).filter(|i| folds[*i] != f).collect();
        let prob = Outcome::new(classes, &c.y, &c.group, train, eval.clone(), StackOpts::default());
        let readings: Vec<Vec<Reading>> = panel.par_iter().map(|k| prob.read(&k.reading)).collect();
        let joint: Vec<&[Reading]> = readings.iter().map(Vec::as_slice).collect();
        let g = autosense_assay::stack::gain_rows(
            &autosense_assay::stack::Task { classes, y_train: &prob.y_train, g_train: &prob.g_train, y_eval: &prob.y_eval },
            &[],
            &joint,
            &prob.opts,
        );
        eval.iter().zip(&g.joint_log2).for_each(|(i, lp)| surprise[*i] = -lp);
    }
    // Phi: every instrument's reading at unit norm, side by side.
    let phi: Vec<Vec<f64>> = (0..n)
        .map(|i| {
            let mut v: Vec<f64> = panel
                .iter()
                .flat_map(|k| {
                    let r = k.reading.row(i);
                    let norm = r.iter().map(|x| x * x).sum::<f64>().sqrt();
                    r.iter().map(move |x| if norm > 0.0 { x / norm } else { 0.0 }).collect::<Vec<_>>()
                })
                .collect();
            let norm = v.iter().map(|x| x * x).sum::<f64>().sqrt();
            v.iter_mut().for_each(|x| *x /= norm.max(1e-12));
            v
        })
        .collect();
    // For each atom, its most similar atom with a different anchor in another lineage group.
    let mut best: Vec<(f64, usize, usize)> = (0..n)
        .into_par_iter()
        .filter_map(|i| {
            (0..n)
                .filter(|j| c.y[*j] != c.y[i] && c.group[*j] != c.group[i])
                .map(|j| (phi[i].iter().zip(&phi[j]).map(|(a, b)| a * b).sum::<f64>(), i, j))
                .max_by(|a, b| a.0.total_cmp(&b.0))
        })
        .collect();
    let found = best.len();
    best.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut used = vec![false; n];
    let mut collisions = Vec::new();
    for (cos, i, j) in best {
        if collisions.len() >= keep {
            break;
        }
        if used[i] || used[j] {
            continue;
        }
        used[i] = true;
        used[j] = true;
        collisions.push(Collision {
            a: c.atoms[i].id.clone(),
            b: c.atoms[j].id.clone(),
            phi_cosine: cos,
            y_a: c.y[i],
            y_b: c.y[j],
            surprise_a_bits: surprise[i],
            surprise_b_bits: surprise[j],
            shadows_a: shadows(c, i),
            shadows_b: shadows(c, j),
        });
    }
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|a, b| surprise[*b].total_cmp(&surprise[*a]));
    let mut by_label = vec![0usize; classes];
    order.iter().take(n / 10).for_each(|i| by_label[c.y[*i]] += 1);
    let mut counts = vec![0.0; classes];
    c.y.iter().for_each(|y| counts[*y] += 1.0);
    Ok(CollisionReport {
        rows: n,
        panel: panel.iter().map(|k| k.source.name().to_string()).collect(),
        mean_surprise_bits: surprise.iter().sum::<f64>() / n as f64,
        label_entropy_bits: -counts.iter().filter(|v| **v > 0.0).map(|v| v / n as f64 * (v / n as f64).log2()).sum::<f64>(),
        collisions_found: found,
        collisions,
        high_loss_by_label: by_label.into_iter().enumerate().collect(),
    })
}
