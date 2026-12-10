//! The typed transform language of Track B.
//!
//! An expression maps one atom's shadows to an integer. It has no access to
//! the atom's id, its row position, its lineage group, its label or any other
//! atom, so a transform cannot be a key lookup. A spec is an expression whose
//! root reduces modulo `levels`; its reading is the one-hot of that value.
//! Specs are plain data: frozen by the SHA-256 of their canonical JSON.

use crate::cohort::Atom;
use autosense_assay::mat::Mat;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Expr {
    /// Table column rounded to the nearest integer.
    Table { col: usize },
    /// Graph count.
    Graph { col: usize },
    /// Index of the one listed word present in the text; `words.len()` if
    /// none or several are.
    WordField { words: Vec<String> },
    /// `table[of]`, or 0 when out of range.
    Lut { of: Box<Expr>, table: Vec<i64> },
    Add { a: Box<Expr>, b: Box<Expr> },
    Sub { a: Box<Expr>, b: Box<Expr> },
    Mul { a: Box<Expr>, b: Box<Expr> },
    AbsDiff { a: Box<Expr>, b: Box<Expr> },
    Xor { a: Box<Expr>, b: Box<Expr> },
    Mod { of: Box<Expr>, m: i64 },
}

pub fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_lowercase).collect()
}

impl Expr {
    pub fn eval(&self, atom: &Atom) -> i64 {
        match self {
            Expr::Table { col } => atom.table.get(*col).map_or(0, |v| v.round() as i64),
            Expr::Graph { col } => atom.graph.get(*col).map_or(0, |v| *v as i64),
            Expr::WordField { words: field } => {
                let present = words(&atom.text);
                let hits: Vec<usize> = (0..field.len()).filter(|i| present.contains(&field[*i])).collect();
                if hits.len() == 1 { hits[0] as i64 } else { field.len() as i64 }
            }
            Expr::Lut { of, table } => usize::try_from(of.eval(atom)).ok().and_then(|i| table.get(i)).copied().unwrap_or(0),
            Expr::Add { a, b } => a.eval(atom).wrapping_add(b.eval(atom)),
            Expr::Sub { a, b } => a.eval(atom).wrapping_sub(b.eval(atom)),
            Expr::Mul { a, b } => a.eval(atom).wrapping_mul(b.eval(atom)),
            Expr::AbsDiff { a, b } => a.eval(atom).wrapping_sub(b.eval(atom)).wrapping_abs(),
            Expr::Xor { a, b } => a.eval(atom) ^ b.eval(atom),
            Expr::Mod { of, m } => of.eval(atom).rem_euclid((*m).max(1)),
        }
    }

    /// A short human-readable form.
    pub fn show(&self) -> String {
        let bin = |s: &str, a: &Expr, b: &Expr| format!("({} {s} {})", a.show(), b.show());
        match self {
            Expr::Table { col } => format!("table[{col}]"),
            Expr::Graph { col } => format!("graph[{col}]"),
            Expr::WordField { words } => format!("word{{{}..x{}}}", words.first().map_or("", String::as_str), words.len()),
            Expr::Lut { of, .. } => format!("lut({})", of.show()),
            Expr::Add { a, b } => bin("+", a, b),
            Expr::Sub { a, b } => bin("-", a, b),
            Expr::Mul { a, b } => bin("*", a, b),
            Expr::AbsDiff { a, b } => bin("absdiff", a, b),
            Expr::Xor { a, b } => bin("xor", a, b),
            Expr::Mod { of, m } => format!("{} mod {m}", of.show()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Spec {
    pub name: String,
    /// `symbolic`, `local-llm` or `residual`.
    pub track: String,
    pub levels: usize,
    pub expr: Expr,
}

impl Spec {
    pub fn new(track: &str, expr: Expr, levels: usize) -> Self {
        let expr = Expr::Mod { of: Box::new(expr), m: levels as i64 };
        let mut s = Self { name: String::new(), track: track.into(), levels, expr };
        s.name = format!("{}:{}", track, &s.sha256()[..12]);
        s
    }

    /// SHA-256 of the canonical JSON of `(track, levels, expr)`.
    pub fn sha256(&self) -> String {
        let body = serde_json::to_vec(&(&self.track, self.levels, &self.expr)).expect("spec is serialisable");
        hex::encode(Sha256::digest(&body))
    }

    pub fn values(&self, atoms: &[Atom]) -> Vec<usize> {
        atoms.iter().map(|a| self.expr.eval(a).rem_euclid(self.levels.max(1) as i64) as usize).collect()
    }

    pub fn reading(&self, atoms: &[Atom]) -> Mat {
        Mat::one_hot(&self.values(atoms), self.levels)
    }
}
