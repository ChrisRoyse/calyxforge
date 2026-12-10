//! Track B: zero-LLM symbolic search over the transform language.
//!
//! Runs as the Proposer on Design-Train only. It scores candidates with cheap
//! plug-in statistics, which are biased and are NOT measurements: they only
//! rank what to send to the gate. Every proposal is judged later by the
//! assay on rows this search never saw.
//!
//! Level 1: `(x op y) mod m` over numeric leaves, and `(lut(field) +/- x) mod
//! m` where `field` is a set of mutually exclusive words found from the texts
//! and the lookup table is fitted by within-trajectory voting. Ranked by how
//! much of `log2 m` the value carries about the lineage group.
//! Level 2: `(e_i +/- e_j) mod m` over the best level-1 expressions, ranked by
//! plug-in bits about the outcome.

use crate::cohort::Atom;
use crate::dsl::{Expr, Spec, words};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};

pub const MODULI: [i64; 3] = [2, 3, 6];
pub const LEVEL2_POOL: usize = 12;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Proposal {
    pub spec: Spec,
    pub sha256: String,
    pub show: String,
    /// Plug-in bits about the lineage group on Design-Train, bias-corrected.
    pub design_identity_bits: f64,
    /// Plug-in bits about the outcome on Design-Train, bias-corrected.
    pub design_outcome_bits: f64,
    pub proposed_for: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchReport {
    pub considered_level1: usize,
    pub considered_level2: usize,
    pub word_fields: Vec<Vec<String>>,
    pub proposals: Vec<Proposal>,
}

/// Plug-in mutual information in bits minus the first-order bias
/// `(|A|-1)(|B|-1) / (2 n ln 2)`.
pub fn plugin_bits(a: &[usize], b: &[usize]) -> f64 {
    let n = a.len() as f64;
    let (mut ca, mut cb, mut cab): (HashMap<usize, f64>, HashMap<usize, f64>, HashMap<(usize, usize), f64>) = Default::default();
    for (x, y) in a.iter().zip(b) {
        *ca.entry(*x).or_default() += 1.0;
        *cb.entry(*y).or_default() += 1.0;
        *cab.entry((*x, *y)).or_default() += 1.0;
    }
    let mut terms: Vec<f64> = cab.iter().map(|((x, y), c)| c / n * (c * n / (ca[x] * cb[y])).log2()).collect();
    terms.sort_by(f64::total_cmp);
    terms.iter().sum::<f64>() - (ca.len() as f64 - 1.0) * (cb.len() as f64 - 1.0) / (2.0 * n * std::f64::consts::LN_2)
}

/// Sets of words of which every text contains exactly one. Words with the
/// same set of texts are one bundle, represented by its first word.
pub fn word_fields(atoms: &[Atom]) -> Vec<Vec<String>> {
    let mut docs: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
    for (i, a) in atoms.iter().enumerate() {
        for w in words(&a.text) {
            docs.entry(w).or_default().insert(i);
        }
    }
    let mut bundles: BTreeMap<BTreeSet<usize>, String> = BTreeMap::new();
    for (w, d) in &docs {
        bundles.entry(d.clone()).or_insert_with(|| w.clone());
    }
    let mut items: Vec<(String, BTreeSet<usize>)> = bundles.into_iter().map(|(d, w)| (w, d)).collect();
    items.sort();
    let mut used = vec![false; items.len()];
    let mut fields = Vec::new();
    for i in 0..items.len() {
        if used[i] {
            continue;
        }
        let mut members = vec![i];
        let mut covered = items[i].1.clone();
        for j in 0..items.len() {
            if j != i && !used[j] && items[j].1.is_disjoint(&covered) {
                members.push(j);
                covered.extend(items[j].1.iter().copied());
            }
        }
        if members.len() >= 2 && covered.len() == atoms.len() {
            members.iter().for_each(|m| used[*m] = true);
            fields.push(members.iter().map(|m| items[*m].0.clone()).collect());
        }
    }
    fields
}

/// Fits `table` so that `(table[field] + sign * x) mod m` is as constant as
/// possible within each lineage group: every pair of atoms of one group votes
/// for the difference of their two words' entries, and entries are assigned
/// along the strongest votes.
pub fn fit_lut(field: &[usize], x: &[i64], sign: i64, m: i64, group: &[usize], size: usize) -> Vec<i64> {
    let mu = m as usize;
    let mut votes = vec![0u32; size * size * mu];
    let mut by: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    (0..group.len()).for_each(|i| by.entry(group[i]).or_default().push(i));
    for rows in by.values() {
        for (a, p) in rows.iter().enumerate() {
            for q in &rows[a + 1..] {
                let (wp, wq) = (field[*p], field[*q]);
                if wp >= size || wq >= size || wp == wq {
                    continue;
                }
                // table[wp] - table[wq] == sign * (x_q - x_p)  (mod m)
                let d = (sign * (x[*q] - x[*p])).rem_euclid(m) as usize;
                votes[(wp * size + wq) * mu + d] += 1;
                votes[(wq * size + wp) * mu + (mu - d) % mu] += 1;
            }
        }
    }
    let mut table = vec![0i64; size];
    let mut done = vec![false; size];
    done[0] = true;
    for _ in 1..size {
        let mut best: Option<(u32, usize, i64)> = None;
        for w in (0..size).filter(|w| !done[*w]) {
            for u in (0..size).filter(|u| done[*u]) {
                for d in 0..mu {
                    let v = votes[(w * size + u) * mu + d];
                    if best.is_none_or(|b| v > b.0) {
                        best = Some((v, w, (table[u] + d as i64).rem_euclid(m)));
                    }
                }
            }
        }
        let (_, w, value) = best.expect("an unassigned word remains");
        table[w] = value;
        done[w] = true;
    }
    table
}

struct Scored {
    expr: Expr,
    m: i64,
    values: Vec<usize>,
    identity: f64,
}

fn boxed(e: &Expr) -> Box<Expr> {
    Box::new(e.clone())
}

/// Searches on `atoms` (Design-Train rows) and returns at most `budget`
/// proposals: half ranked for identity, half for the outcome.
pub fn track_b(atoms: &[Atom], y: &[usize], group: &[usize], budget: usize) -> SearchReport {
    let leaves: Vec<Expr> = (0..8).map(|col| Expr::Table { col }).chain((0..4).map(|col| Expr::Graph { col })).collect();
    let leaf_vals: Vec<Vec<i64>> = leaves.iter().map(|e| atoms.iter().map(|a| e.eval(a)).collect()).collect();
    let fields = word_fields(atoms);
    let mut level1: Vec<Scored> = Vec::new();
    let push = |expr: Expr, m: i64, level1: &mut Vec<Scored>| {
        let values: Vec<usize> = atoms.iter().map(|a| expr.eval(a).rem_euclid(m) as usize).collect();
        let identity = plugin_bits(&values, group);
        level1.push(Scored { expr, m, values, identity });
    };
    for &m in &MODULI {
        for (i, a) in leaves.iter().enumerate() {
            for (j, b) in leaves.iter().enumerate() {
                if i == j {
                    continue;
                }
                push(Expr::Sub { a: boxed(a), b: boxed(b) }, m, &mut level1);
                if i < j {
                    push(Expr::Add { a: boxed(a), b: boxed(b) }, m, &mut level1);
                    push(Expr::Mul { a: boxed(a), b: boxed(b) }, m, &mut level1);
                    push(Expr::AbsDiff { a: boxed(a), b: boxed(b) }, m, &mut level1);
                    push(Expr::Xor { a: boxed(a), b: boxed(b) }, m, &mut level1);
                }
            }
        }
        for f in &fields {
            let field = Expr::WordField { words: f.clone() };
            let idx: Vec<usize> = atoms.iter().map(|a| field.eval(a) as usize).collect();
            for (j, x) in leaves.iter().enumerate() {
                for sign in [1i64, -1] {
                    let table = fit_lut(&idx, &leaf_vals[j], sign, m, group, f.len());
                    let lut = Expr::Lut { of: boxed(&field), table };
                    let expr = if sign == 1 { Expr::Add { a: Box::new(lut), b: boxed(x) } } else { Expr::Sub { a: Box::new(lut), b: boxed(x) } };
                    push(expr, m, &mut level1);
                }
            }
        }
    }
    let considered_level1 = level1.len();
    // Purity: the share of log2 m that is about the group. A constant-within-
    // group value scores 1; a value with a random part scores less.
    let purity = |s: &Scored| s.identity / (s.m as f64).log2();
    level1.sort_by(|a, b| purity(b).total_cmp(&purity(a)).then(a.m.cmp(&b.m)));
    let mut seen: BTreeSet<Vec<usize>> = BTreeSet::new();
    level1.retain(|s| s.identity >= 0.05 && seen.insert(s.values.clone()));

    let mut level2: Vec<(Expr, i64, Vec<usize>, f64)> = Vec::new();
    let pool = &level1[..level1.len().min(LEVEL2_POOL)];
    for (i, a) in pool.iter().enumerate() {
        for b in &pool[i + 1..] {
            for &m in &MODULI {
                for add in [true, false] {
                    let (ea, eb) = (Box::new(Expr::Mod { of: boxed(&a.expr), m: a.m }), Box::new(Expr::Mod { of: boxed(&b.expr), m: b.m }));
                    let expr = if add { Expr::Add { a: ea, b: eb } } else { Expr::Sub { a: ea, b: eb } };
                    let values: Vec<usize> = atoms.iter().map(|x| expr.eval(x).rem_euclid(m) as usize).collect();
                    let bits = plugin_bits(&values, y);
                    level2.push((expr, m, values, bits));
                }
            }
        }
    }
    let considered_level2 = level2.len();
    level2.sort_by(|a, b| b.3.total_cmp(&a.3).then(a.1.cmp(&b.1)));
    level2.retain(|s| s.3 >= 0.05 && seen.insert(s.2.clone()));

    let proposal = |expr: &Expr, m: i64, values: &[usize], why: &str| {
        let spec = Spec::new("symbolic", expr.clone(), m as usize);
        Proposal {
            sha256: spec.sha256(),
            show: spec.expr.show(),
            design_identity_bits: plugin_bits(values, group),
            design_outcome_bits: plugin_bits(values, y),
            proposed_for: why.into(),
            spec,
        }
    };
    let half = budget / 2;
    let outcome: Vec<Proposal> = level2.iter().take(half).map(|s| proposal(&s.0, s.1, &s.2, "outcome")).collect();
    let identity: Vec<Proposal> = level1.iter().take(budget - outcome.len()).map(|s| proposal(&s.expr, s.m, &s.values, "identity")).collect();
    SearchReport { considered_level1, considered_level2, word_fields: fields, proposals: identity.into_iter().chain(outcome).collect() }
}
