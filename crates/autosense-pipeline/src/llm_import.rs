//! Turns raw candidates emitted by the local model into frozen specs.
//!
//! The model writes structure only. Its grammar is the transform language
//! with one extra leaf, `{"op":"word_lut","field":k}`: a lookup over word
//! field `k` whose table the importer fits on Design-Train by within-group
//! voting, against the numeric expression it is added to or subtracted from.
//! Anything that does not parse, names a missing column or field, nests too
//! deep, or leaves a lookup with nothing to be fitted against is rejected
//! here with a reason, before any evaluation split is read.

use crate::cohort::Atom;
use crate::dsl::{Expr, Spec};
use crate::search::fit_lut;
use serde_json::Value;

pub const MAX_DEPTH: usize = 6;
pub const MAX_LEVELS: i64 = 12;

pub struct Ctx<'a> {
    pub atoms: &'a [Atom],
    pub group: &'a [usize],
    pub fields: &'a [Vec<String>],
}

fn index(v: &Value, key: &str, bound: usize) -> Result<usize, String> {
    let i = v[key].as_u64().ok_or_else(|| format!("'{key}' must be a non-negative integer"))? as usize;
    if i >= bound { Err(format!("'{key}' = {i} is out of range (0..{bound})")) } else { Ok(i) }
}

fn is_lut(v: &Value) -> bool {
    v["op"].as_str() == Some("word_lut")
}

fn convert(v: &Value, m: i64, depth: usize, ctx: &Ctx) -> Result<Expr, String> {
    if depth > MAX_DEPTH {
        return Err(format!("expression nests deeper than {MAX_DEPTH}"));
    }
    let op = v["op"].as_str().ok_or("every node needs a string 'op'")?;
    let pair = |m: i64| -> Result<(Box<Expr>, Box<Expr>), String> { Ok((Box::new(convert(&v["a"], m, depth + 1, ctx)?), Box::new(convert(&v["b"], m, depth + 1, ctx)?))) };
    match op {
        "table" => Ok(Expr::Table { col: index(v, "col", 8)? }),
        "graph" => Ok(Expr::Graph { col: index(v, "col", 4)? }),
        "word_lut" => Err("a word_lut must be added to or subtracted from a numeric expression, so its table can be fitted".into()),
        "add" | "sub" if is_lut(&v["a"]) != is_lut(&v["b"]) => {
            let (lut, other, lut_first) = if is_lut(&v["a"]) { (&v["a"], &v["b"], true) } else { (&v["b"], &v["a"], false) };
            let words = ctx.fields[index(lut, "field", ctx.fields.len())?].clone();
            let other = convert(other, m, depth + 1, ctx)?;
            let field = Expr::WordField { words: words.clone() };
            let idx: Vec<usize> = ctx.atoms.iter().map(|a| field.eval(a) as usize).collect();
            let x: Vec<i64> = ctx.atoms.iter().map(|a| other.eval(a)).collect();
            // The fitted value is (table[word] + sign * x) mod m.
            let sign = if op == "add" { 1 } else { -1 };
            let table = fit_lut(&idx, &x, sign, m, ctx.group, words.len());
            let lut = Box::new(Expr::Lut { of: Box::new(field), table });
            Ok(match (op, lut_first) {
                ("add", _) => Expr::Add { a: lut, b: Box::new(other) },
                (_, true) => Expr::Sub { a: lut, b: Box::new(other) },
                // x - lut = -(lut - x): the same table, the other order.
                (_, false) => Expr::Sub { a: Box::new(other), b: lut },
            })
        }
        "add" => pair(m).map(|(a, b)| Expr::Add { a, b }),
        "sub" => pair(m).map(|(a, b)| Expr::Sub { a, b }),
        "mul" => pair(m).map(|(a, b)| Expr::Mul { a, b }),
        "abs_diff" => pair(m).map(|(a, b)| Expr::AbsDiff { a, b }),
        "xor" => pair(m).map(|(a, b)| Expr::Xor { a, b }),
        "mod" => {
            let inner = v["m"].as_i64().filter(|m| (2..=MAX_LEVELS).contains(m)).ok_or_else(|| format!("'m' must be an integer in 2..={MAX_LEVELS}"))?;
            Ok(Expr::Mod { of: Box::new(convert(&v["of"], inner, depth + 1, ctx)?), m: inner })
        }
        other => Err(format!("unknown op '{other}'")),
    }
}

/// One raw candidate `{"levels": m, "expr": {...}}` to a spec, or the reason
/// it is rejected.
pub fn import(raw: &Value, track: &str, ctx: &Ctx) -> Result<Spec, String> {
    let levels = raw["levels"].as_i64().filter(|m| (2..=MAX_LEVELS).contains(m)).ok_or_else(|| format!("'levels' must be an integer in 2..={MAX_LEVELS}"))?;
    let expr = convert(&raw["expr"], levels, 0, ctx)?;
    let spec = Spec::new(track, expr, levels as usize);
    let values = spec.values(ctx.atoms);
    if values.iter().all(|v| *v == values[0]) {
        return Err("DEGENERATE_OUTPUT: constant on Design-Train".into());
    }
    Ok(spec)
}
