//! Loads the atoms a role is allowed to see, and nothing else.
//!
//! The split of every atom comes from the sealed store through
//! `sealed::read_split`, which enforces the role. Rows of splits the role did
//! not ask for, or may not read, are dropped while the files are streamed and
//! never reach a transform or an estimator. Truth files are never opened.

use autosense::access::Role;
use autosense::error::{Code, Refusal, Result};
use autosense::sealed;
use autosense::split::Split;
use autosense::store::Store;
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

#[derive(Debug, Clone, Deserialize)]
pub struct Atom {
    pub id: String,
    pub table: [f64; 8],
    pub text: String,
    pub graph: [u64; 4],
}

#[derive(Deserialize)]
struct AnchorRow {
    id: String,
    y: usize,
    #[serde(default)]
    source: String,
    #[serde(default = "nan")]
    confidence: f64,
    /// What the identity anchor retrieves, when it is finer than the lineage group.
    #[serde(default)]
    item: Option<String>,
}

fn nan() -> f64 {
    f64::NAN
}

#[derive(Deserialize)]
struct AtomRow {
    id: String,
    group: String,
}

pub struct Cohort {
    pub atoms: Vec<Atom>,
    pub y: Vec<usize>,
    /// Dense lineage-group index per row.
    pub group: Vec<usize>,
    pub group_name: Vec<String>,
    /// Dense identity-item index per row; the lineage group unless the
    /// anchors name an `item`.
    pub item: Vec<usize>,
    pub split: Vec<Split>,
}

fn lines<T: for<'de> Deserialize<'de>>(path: &Path, mut each: impl FnMut(T) -> Result<()>) -> Result<()> {
    let io = |e: std::io::Error| Refusal::new(Code::ErrIo, format!("{}: {e}", path.display()), "check the cohort directory");
    for line in BufReader::new(File::open(path).map_err(io)?).lines() {
        let line = line.map_err(io)?;
        if line.trim().is_empty() {
            continue;
        }
        each(serde_json::from_str(&line).map_err(|e| Refusal::new(Code::ErrValidation, format!("{}: {e}", path.display()), "regenerate the cohort"))?)?;
    }
    Ok(())
}

fn assemble(data: &Path, of: &HashMap<String, Split>) -> Result<Cohort> {
    let mut c = Cohort { atoms: vec![], y: vec![], group: vec![], group_name: vec![], item: vec![], split: vec![] };
    let mut row: HashMap<String, usize> = HashMap::new();
    let mut gid: BTreeMap<String, usize> = BTreeMap::new();
    lines(&data.join("atoms.jsonl"), |a: AtomRow| {
        if let Some(s) = of.get(&a.id) {
            let next = gid.len();
            let g = *gid.entry(a.group.clone()).or_insert(next);
            if g == c.group_name.len() {
                c.group_name.push(a.group);
            }
            row.insert(a.id, c.group.len());
            c.group.push(g);
            c.split.push(*s);
        }
        Ok(())
    })?;
    let mut atoms: Vec<Option<Atom>> = vec![None; row.len()];
    lines(&data.join("shadows.jsonl"), |a: Atom| {
        if let Some(i) = row.get(&a.id) {
            atoms[*i] = Some(a);
        }
        Ok(())
    })?;
    let mut y: Vec<Option<usize>> = vec![None; row.len()];
    let mut items: Vec<Option<String>> = vec![None; row.len()];
    lines(&data.join("anchors.jsonl"), |a: AnchorRow| {
        if let Some(i) = row.get(&a.id) {
            if a.source.trim().is_empty() || !a.confidence.is_finite() {
                return Err(Refusal::new(
                    Code::ErrProvisionalAnchor,
                    format!("anchor of atom '{}' has no source or no confidence", a.id),
                    "ground the anchor before any assay; a PROVISIONAL anchor admits nothing",
                ));
            }
            y[*i] = Some(a.y);
            items[*i] = a.item;
        }
        Ok(())
    })?;
    let missing = || Refusal::new(Code::ErrValidation, "an atom of a sealed split has no shadow or no anchor", "regenerate the cohort");
    c.atoms = atoms.into_iter().collect::<Option<Vec<_>>>().ok_or_else(missing)?;
    c.y = y.into_iter().collect::<Option<Vec<_>>>().ok_or_else(missing)?;
    let mut ids: BTreeMap<String, usize> = BTreeMap::new();
    c.item = (0..c.y.len())
        .map(|i| match &items[i] {
            // An item never spans lineage groups: it is keyed inside its group.
            Some(name) => {
                let next = ids.len();
                *ids.entry(format!("{}\x1f{name}", c.group[i])).or_insert(next)
            }
            None => {
                let next = ids.len();
                *ids.entry(format!("{}\x1f", c.group[i])).or_insert(next)
            }
        })
        .collect();
    if c.atoms.len() != of.len() {
        return Err(Refusal::new(Code::ErrSealMismatch, "cohort files do not contain every sealed atom", "restore the cohort the seal was taken over"));
    }
    Ok(c)
}

impl Cohort {
    /// Loads the rows of `splits` as `role`. Refuses if the role may not read
    /// one of them; Sealed-Final is never reachable here.
    pub fn load(data: &Path, store: &Store, dataset: &str, role: Role, splits: &[Split]) -> Result<Self> {
        let mut of: HashMap<String, Split> = HashMap::new();
        for s in splits {
            for id in sealed::read_split(store, dataset, role, *s)? {
                of.insert(id, *s);
            }
        }
        assemble(data, &of)
    }

    /// Builds a cohort from ids already released by `sealed::open_sealed`,
    /// together with the non-sealed splits needed to fit models.
    pub fn with_sealed(data: &Path, store: &Store, dataset: &str, sealed_ids: Vec<String>) -> Result<Self> {
        let mut of: HashMap<String, Split> = sealed_ids.into_iter().map(|id| (id, Split::SealedFinal)).collect();
        for s in [Split::DesignTrain, Split::DesignSelect, Split::EvalCertify] {
            for id in sealed::read_split(store, dataset, Role::SealedExecutor, s)? {
                of.insert(id, s);
            }
        }
        assemble(data, &of)
    }

    /// The same rows with the label collapsed to the decision anchor Y_bin:
    /// 1 where the label is `positive`, 0 elsewhere.
    pub fn decision(&self, positive: usize) -> Self {
        Self {
            atoms: self.atoms.clone(),
            y: self.y.iter().map(|y| usize::from(*y == positive)).collect(),
            group: self.group.clone(),
            group_name: self.group_name.clone(),
            item: self.item.clone(),
            split: self.split.clone(),
        }
    }

    pub fn rows(&self, split: Split) -> Vec<usize> {
        (0..self.split.len()).filter(|i| self.split[*i] == split).collect()
    }
}
