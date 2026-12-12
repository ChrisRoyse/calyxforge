//! LodestarKernelMonitor: how small a kernel of the design corpus answers
//! held-out neighbourhood queries as well as the whole corpus does.
//!
//! Composes Calyx: the association graph is a `calyx_paths::AssocGraph`, the
//! kernel is `calyx_lodestar::build_kernel_pipeline`, and Calyx's own
//! `kernel_recall_test` is run and reported.
//!
//! Two recall figures are reported, and they are different things:
//!
//! * `calyx_id_overlap`: Calyx's recall, the share of the full corpus's top-k
//!   ids that the kernel's top-k also contains. When many corpus rows have the
//!   same reading (as a panel of categorical senses produces), the full top-k
//!   is an arbitrary choice among equals and this figure is near zero for any
//!   proper subset, whatever its quality.
//! * `tie_aware`: a kernel row counts if it is at least as similar to the
//!   query as the corpus's k-th best row. For readings without ties the two
//!   figures agree. This one is mine, not Calyx's, and the gate uses it.
//!
//! Reaching the gate follows Lodestar's own route: the kernel from the
//! pipeline (default target fraction) is refined with recall support, the
//! corpus rows that are top-k neighbours of DESIGN queries. A design query is
//! a corpus row searched against the corpus rows of every OTHER lineage group:
//! the queries that score the kernel come from lineage groups the corpus has
//! never seen, so a refinement query that may match its own group's rows
//! collects support no scoring query can use. Support is added for more and
//! more design queries until recall on the held-out Eval-Certify queries meets
//! the gate. The queries that grow the kernel are never the queries that
//! score it.
//!
//! A third figure follows the kernel's use as an index (Calculus of
//! Association 3.5: "route queries kernel-first, then walk edges outward";
//! its measured kernels are reported with the share of the store examined):
//!
//! * `routed`: every kernel member is scored against the query, the best
//!   `KERNEL_PROBE` of them are entry points, and association-graph edges are
//!   walked outward best-first until `CX_BEAM` rows outside the kernel have
//!   been examined. Recall is tie-aware over everything examined. The two
//!   budgets are Calyx's kernel-first funnel defaults (`n_kernel_probe`,
//!   `n_cx_beam`) and are not tuned here.
//!
//! The association graph links each design row to its `knn` nearest design
//! rows. Two constructions, named in every report:
//!
//! * `concatenated`: by cosine of the concatenated panel reading (each
//!   instrument scaled to unit norm). A stand-in for the Loom graph.
//! * `rank-fused`: each instrument ranks the other rows by its own cosine, and
//!   the ranks are fused (reciprocal-rank fusion, constant 60): a row's
//!   neighbours are those many instruments place near it, so one instrument
//!   whose readings are nearly unique per function cannot decide the graph
//!   alone. Closer to the Loom multi-instrument graph; still not Loom.

use calyx_core::CxId;
use calyx_lodestar::recall_test::{InMemoryAnnIndex, InMemoryCorpus, RecallQuery, RecallTestParams, kernel_recall_test};
use calyx_lodestar::{KernelParams, build_kernel_index, build_kernel_pipeline, refine_kernel_with_recall_support};
use calyx_paths::AssocGraph;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KernelPoint {
    /// Design queries whose top-k neighbours were added as recall support.
    pub support_queries: usize,
    pub members: usize,
    pub fraction: f64,
    pub tie_aware_recall: f64,
    pub calyx_id_overlap_recall: f64,
    /// Tie-aware recall of kernel-first routed search, and the mean share of the corpus it examined.
    #[serde(default)]
    pub routed_recall: f64,
    #[serde(default)]
    pub routed_scanned_fraction: f64,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KernelReport {
    pub corpus_rows: usize,
    pub queries: usize,
    pub dim: usize,
    pub knn: usize,
    pub top_k: usize,
    pub recall_gate: f64,
    pub graph_edges: usize,
    pub graph: String,
    pub points: Vec<KernelPoint>,
    /// Smallest measured kernel fraction whose tie-aware recall meets the
    /// gate; 1.0 (the whole corpus) if no measured kernel does.
    pub kernel_fraction_at_gate: f64,
    /// Smallest measured kernel fraction whose kernel-first routed recall
    /// meets the gate, and the share of the corpus that search examined there.
    #[serde(default)]
    pub routed_fraction_at_gate: Option<f64>,
    #[serde(default)]
    pub routed_scanned_at_gate: Option<f64>,
    #[serde(default)]
    pub kernel_probe: usize,
    #[serde(default)]
    pub cx_beam: usize,
}

/// Calyx's kernel-first funnel defaults (`calyx_sextant::index::funnel::FunnelParams`).
pub const KERNEL_PROBE: usize = 8;
pub const CX_BEAM: usize = 64;

#[derive(PartialEq)]
struct Scored(f32, usize);
impl Eq for Scored {}
impl PartialOrd for Scored {
    fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Scored {
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        self.0.total_cmp(&o.0).then(o.1.cmp(&self.1))
    }
}

/// Kernel-first routed search for one query: `(rows examined that are at least
/// as similar as `kth`, rows examined outside the kernel)`.
pub fn routed(q: &[f32], vecs: &[Vec<f32>], members: &BTreeSet<usize>, adj: &[Vec<usize>], kth: f32, probe: usize, beam: usize) -> (usize, usize) {
    let mut seen = vec![false; vecs.len()];
    let mut good = 0usize;
    let mut entry: Vec<Scored> = members
        .iter()
        .map(|&m| {
            seen[m] = true;
            let s = dot(q, &vecs[m]);
            good += usize::from(s >= kth - 1e-6);
            Scored(s, m)
        })
        .collect();
    entry.sort_by(|a, b| b.cmp(a));
    entry.truncate(probe);
    let mut heap: std::collections::BinaryHeap<Scored> = entry.into_iter().collect();
    let mut extra = 0usize;
    'walk: while let Some(Scored(_, i)) = heap.pop() {
        for &j in &adj[i] {
            if !seen[j] {
                if extra == beam {
                    break 'walk;
                }
                seen[j] = true;
                extra += 1;
                let s = dot(q, &vecs[j]);
                good += usize::from(s >= kth - 1e-6);
                heap.push(Scored(s, j));
            }
        }
    }
    (good, extra)
}

pub const SUPPORT_STEPS: [usize; 12] = [0, 25, 50, 100, 200, 400, 800, 1600, 3200, 6400, 12800, usize::MAX];

fn unit(v: &[f32]) -> Vec<f32> {
    let n = v.iter().map(|x| x * x).sum::<f32>().sqrt();
    v.iter().map(|x| if n > 0.0 { x / n } else { 0.0 }).collect()
}

fn dot(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// The `top_k` corpus rows nearest to corpus row `i` among rows of other
/// lineage groups, ties broken by `key`.
pub fn support_of(i: usize, vecs: &[Vec<f32>], group: &[usize], key: &[String], top_k: usize) -> Vec<usize> {
    let mut s: Vec<(usize, f32)> = (0..vecs.len()).filter(|j| group[*j] != group[i]).map(|j| (j, dot(&vecs[i], &vecs[j]))).collect();
    s.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| key[a.0].cmp(&key[b.0])));
    s.iter().take(top_k).map(|(j, _)| *j).collect()
}

/// `corpus` and `queries` are `(atom id, reading)` with one width; `group` is
/// the lineage group of each corpus row. `design_queries` are indices into
/// `corpus`.
/// Reciprocal-rank-fusion constant.
pub const RRF_K: f32 = 60.0;

/// Per row, its `knn` neighbours by reciprocal-rank fusion of each block's cosine ranking (top `4 knn` per block).
/// `blocks` are `(start, len)` slices of the concatenated vector, each already at unit norm per row.
pub fn rank_fused_neighbours(vecs: &[Vec<f32>], blocks: &[(usize, usize)], knn: usize) -> Vec<Vec<(usize, f32)>> {
    let depth = (4 * knn).max(knn + 1);
    let max_score = blocks.len().max(1) as f32 / (RRF_K + 1.0);
    (0..vecs.len())
        .into_par_iter()
        .map(|i| {
            let mut fused: BTreeMap<usize, f32> = BTreeMap::new();
            for &(a, n) in blocks {
                let qi = &vecs[i][a..a + n];
                let mut s: Vec<(usize, f32)> = (0..vecs.len()).filter(|j| *j != i).map(|j| (j, dot(qi, &vecs[j][a..a + n]))).collect();
                s.sort_by(|x, y| y.1.total_cmp(&x.1).then(x.0.cmp(&y.0)));
                for (r, (j, _)) in s.iter().take(depth).enumerate() {
                    *fused.entry(*j).or_default() += 1.0 / (RRF_K + 1.0 + r as f32);
                }
            }
            let mut v: Vec<(usize, f32)> = fused.into_iter().map(|(j, f)| (j, f / max_score)).collect();
            v.sort_by(|x, y| y.1.total_cmp(&x.1).then(x.0.cmp(&y.0)));
            v.truncate(knn);
            v
        })
        .collect()
}

pub fn measure(corpus: &[(String, Vec<f32>)], group: &[usize], design_queries: &[usize], queries: &[(String, Vec<f32>)], knn: usize, top_k: usize, recall_gate: f64) -> Result<KernelReport, String> {
    measure_with(corpus, group, design_queries, queries, knn, top_k, recall_gate, None)
}

/// As `measure`; with `blocks`, the association graph is rank-fused over those instrument blocks.
#[allow(clippy::too_many_arguments)]
pub fn measure_with(corpus: &[(String, Vec<f32>)], group: &[usize], design_queries: &[usize], queries: &[(String, Vec<f32>)], knn: usize, top_k: usize, recall_gate: f64, blocks: Option<&[(usize, usize)]>) -> Result<KernelReport, String> {
    if group.len() != corpus.len() {
        return Err(format!("{} lineage groups for {} corpus rows", group.len(), corpus.len()));
    }
    let dim = corpus.first().map_or(0, |c| c.1.len());
    let ids: Vec<CxId> = corpus.iter().map(|(id, _)| CxId::from_input(id.as_bytes(), 1, b"autosense")).collect();
    let vecs: Vec<Vec<f32>> = corpus.iter().map(|(_, v)| unit(v)).collect();
    let qvecs: Vec<Vec<f32>> = queries.iter().map(|(_, v)| unit(v)).collect();

    // k-nearest-neighbour association graph over the design corpus.
    let neighbours: Vec<Vec<(usize, f32)>> = match blocks {
        // Rank fusion over the raw (per-block unit) vectors, before the whole-vector rescaling.
        Some(b) => rank_fused_neighbours(&corpus.iter().map(|(_, v)| v.clone()).collect::<Vec<_>>(), b, knn),
        None => (0..vecs.len())
            .into_par_iter()
            .map(|i| {
                let mut s: Vec<(usize, f32)> = (0..vecs.len()).filter(|j| *j != i).map(|j| (j, dot(&vecs[i], &vecs[j]))).collect();
                s.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
                s.truncate(knn);
                s
            })
            .collect(),
    };
    let mut b = AssocGraph::builder();
    for id in &ids {
        b.add_node(*id, 1.0).map_err(err)?;
    }
    for (i, ns) in neighbours.iter().enumerate() {
        for (j, s) in ns {
            b.add_edge(ids[i], ids[*j], s.clamp(1e-6, 1.0)).map_err(err)?;
        }
    }
    let graph = b.build();
    // The same edges, walkable in both directions, for routed search.
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); vecs.len()];
    for (i, ns) in neighbours.iter().enumerate() {
        for (j, _) in ns {
            adj[i].push(*j);
            adj[*j].push(i);
        }
    }
    adj.iter_mut().for_each(|a| {
        a.sort_unstable();
        a.dedup();
    });

    // The corpus's k-th best similarity for every query, once.
    let kth: Vec<f32> = qvecs
        .par_iter()
        .map(|q| {
            let mut s: Vec<f32> = vecs.iter().map(|v| dot(q, v)).collect();
            s.sort_by(|a, b| b.total_cmp(a));
            s[top_k.min(s.len()) - 1]
        })
        .collect();
    let row_of: BTreeMap<CxId, usize> = ids.iter().copied().enumerate().map(|(i, id)| (id, i)).collect();
    let embeddings: BTreeMap<CxId, Vec<f32>> = ids.iter().copied().zip(vecs.iter().cloned()).collect();
    let full = InMemoryAnnIndex::new(ids.iter().zip(&vecs).map(|(id, v)| RecallQuery { cx_id: *id, vector: v.clone() }).collect()).map_err(err)?;
    let query_corpus = InMemoryCorpus::new(
        "eval-certify",
        queries.iter().zip(&qvecs).map(|((id, _), v)| RecallQuery { cx_id: CxId::from_input(id.as_bytes(), 1, b"autosense"), vector: v.clone() }).collect(),
    );

    // Top-k corpus rows of each design query (its own lineage group excluded),
    // ties broken by id text as Calyx breaks them. Queries are taken in id order.
    let key: Vec<String> = ids.iter().map(|i| i.to_string()).collect();
    let mut design: Vec<usize> = design_queries.to_vec();
    design.sort_by(|a, b| key[*a].cmp(&key[*b]));
    let support: Vec<Vec<CxId>> = design.par_iter().map(|&i| support_of(i, &vecs, group, &key, top_k).into_iter().map(|j| ids[j]).collect()).collect();

    let params = KernelParams::default();
    let base = build_kernel_pipeline(&graph, &ids, &params).map_err(err)?;
    let mut points = Vec::new();
    for step in SUPPORT_STEPS {
        let n = step.min(support.len());
        if points.last().is_some_and(|p: &KernelPoint| p.support_queries == n) {
            continue;
        }
        let added: Vec<CxId> = support[..n].iter().flatten().copied().collect::<BTreeSet<_>>().into_iter().collect();
        let kernel = refine_kernel_with_recall_support(base.clone(), &added, &graph, &ids, &params, "design-query top-k support").map_err(err)?;
        let members: BTreeSet<usize> = kernel.members.iter().map(|m| row_of[m]).collect();
        let tie_aware = qvecs
            .par_iter()
            .zip(&kth)
            .map(|(q, kth)| members.iter().filter(|m| dot(q, &vecs[**m]) >= kth - 1e-6).count().min(top_k) as f64 / top_k as f64)
            .sum::<f64>()
            / qvecs.len().max(1) as f64;
        let calyx = if kernel.members.is_empty() {
            0.0
        } else {
            let index = build_kernel_index(&kernel, &embeddings).map_err(err)?;
            let p = RecallTestParams { held_out_fraction: 1.0, top_k, rng_seed: 1, min_recall_ratio: recall_gate as f32 };
            f64::from(kernel_recall_test(&index, &full, &query_corpus, &p).map_err(err)?.ratio)
        };
        let (routed_hits, routed_extra) = qvecs
            .par_iter()
            .zip(&kth)
            .map(|(q, kth)| {
                let (good, extra) = routed(q, &vecs, &members, &adj, *kth, KERNEL_PROBE, CX_BEAM);
                (good.min(top_k) as f64 / top_k as f64, extra as f64)
            })
            .reduce(|| (0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
        let nq = qvecs.len().max(1) as f64;
        let done = tie_aware >= recall_gate;
        points.push(KernelPoint {
            support_queries: n,
            members: members.len(),
            fraction: members.len() as f64 / vecs.len().max(1) as f64,
            tie_aware_recall: tie_aware,
            calyx_id_overlap_recall: calyx,
            routed_recall: routed_hits / nq,
            routed_scanned_fraction: (members.len() as f64 + routed_extra / nq) / vecs.len().max(1) as f64,
            warnings: base.warnings.clone(),
        });
        if done {
            break;
        }
    }
    let at_gate = points.iter().filter(|p| p.tie_aware_recall >= recall_gate).map(|p| p.fraction).fold(1.0f64, f64::min);
    Ok(KernelReport {
        corpus_rows: vecs.len(),
        queries: qvecs.len(),
        dim,
        knn,
        top_k,
        recall_gate,
        graph_edges: graph.edge_count(),
        graph: if blocks.is_some() { "rank-fused: per-instrument cosine rankings fused by reciprocal rank (closer to the Loom multi-instrument graph; not Loom)".into() } else { "k-nearest-neighbour graph of concatenated panel readings (stand-in for the Loom association graph)".into() },
        routed_fraction_at_gate: points.iter().filter(|p| p.routed_recall >= recall_gate).map(|p| p.fraction).min_by(f64::total_cmp),
        routed_scanned_at_gate: points.iter().filter(|p| p.routed_recall >= recall_gate).min_by(|a, b| a.fraction.total_cmp(&b.fraction)).map(|p| p.routed_scanned_fraction),
        kernel_probe: KERNEL_PROBE,
        cx_beam: CX_BEAM,
        points,
        kernel_fraction_at_gate: at_gate,
    })
}
