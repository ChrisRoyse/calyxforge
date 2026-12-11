//! The refinement queries that grow the kernel must look like the queries that
//! score it: rows of a lineage group the corpus does not hold.

use autosense_kernel::{measure, routed, support_of};
use std::collections::BTreeSet;

fn unit(v: [f32; 3]) -> Vec<f32> {
    let n = v.iter().map(|x| x * x).sum::<f32>().sqrt();
    v.iter().map(|x| x / n).collect()
}

/// `groups` lineage groups of `siblings` identical rows; a group's kind is its parity,
/// and `drift` sets how far a group sits from the others of its kind.
fn world(groups: usize, siblings: usize, drift: f32) -> (Vec<(String, Vec<f32>)>, Vec<usize>) {
    let (mut corpus, mut group) = (Vec::new(), Vec::new());
    for g in 0..groups {
        for s in 0..siblings {
            let kind = g % 2;
            corpus.push((format!("g{g:03}s{s}"), unit([(kind == 0) as u8 as f32, (kind == 1) as u8 as f32, drift * g as f32])));
            group.push(g);
        }
    }
    (corpus, group)
}

#[test]
fn support_is_drawn_from_other_lineage_groups_only() {
    let (corpus, group) = world(6, 4, 0.02);
    let vecs: Vec<Vec<f32>> = corpus.iter().map(|c| c.1.clone()).collect();
    let key: Vec<String> = corpus.iter().map(|c| c.0.clone()).collect();
    for i in 0..vecs.len() {
        let s = support_of(i, &vecs, &group, &key, 3);
        assert_eq!(s.len(), 3);
        // Its three siblings are the nearest rows of all, and none may be returned.
        assert!(s.iter().all(|j| group[*j] != group[i]), "row {i} drew support from its own group: {s:?}");
        assert!(s.iter().all(|j| group[*j] % 2 == group[i] % 2), "row {i} should find its own kind in other groups: {s:?}");
    }
}

#[test]
fn a_corpus_of_two_kinds_needs_a_small_kernel_for_unseen_groups() {
    let (corpus, group) = world(200, 4, 0.0);
    let design: Vec<usize> = (0..corpus.len()).collect();
    // Queries from groups the corpus does not hold.
    let queries: Vec<(String, Vec<f32>)> = (0..40).map(|q| (format!("q{q}"), unit([(q % 2 == 0) as u8 as f32, (q % 2 == 1) as u8 as f32, 0.0]))).collect();
    let r = measure(&corpus, &group, &design, &queries, 8, 10, 0.95).expect("measured");
    assert!(r.kernel_fraction_at_gate < 0.2, "kernel fraction {} with points {:?}", r.kernel_fraction_at_gate, r.points);
    assert!(measure(&corpus, &group[1..], &design, &queries, 8, 10, 0.95).is_err());
}

#[test]
fn routed_search_walks_edges_from_the_kernel_and_stops_at_its_budget() {
    // A chain 0-1-2-...-9 of rows ever closer to the query; the kernel holds row 0 only.
    let vecs: Vec<Vec<f32>> = (0..10).map(|i| unit([1.0, 0.1 * i as f32, 0.0])).collect();
    let q = unit([1.0, 0.9, 0.0]);
    let adj: Vec<Vec<usize>> = (0..10usize).map(|i| [i.checked_sub(1), (i + 1 < 10).then_some(i + 1)].into_iter().flatten().collect()).collect();
    let members: BTreeSet<usize> = [0].into_iter().collect();
    let kth = vecs[7].iter().zip(&q).map(|(a, b)| a * b).sum::<f32>(); // rows 7, 8, 9 are the true top three
    // Enough budget: the walk reaches the end of the chain and finds all three.
    assert_eq!(routed(&q, &vecs, &members, &adj, kth, 1, 9), (3, 9));
    // Budget of 7 rows stops at row 7: one of the three.
    assert_eq!(routed(&q, &vecs, &members, &adj, kth, 1, 7), (1, 7));
    // No budget: only the kernel is examined, and it holds none of them.
    assert_eq!(routed(&q, &vecs, &members, &adj, kth, 1, 0), (0, 0));
}
