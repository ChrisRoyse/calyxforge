use autosense_shadowbox::{ATOMS_PER_TRAJECTORY, M, MODULI, generate, outcome};

#[test]
fn generation_is_deterministic_and_seed_sensitive() {
    let (s1, t1) = generate(7, "x", 50);
    let (s2, t2) = generate(7, "x", 50);
    assert_eq!(s1, s2);
    assert_eq!(t1, t2);
    let (s3, _) = generate(8, "x", 50);
    assert_ne!(s1, s3);
    assert_eq!(s1.len(), 50 * ATOMS_PER_TRAJECTORY);
}

#[test]
fn every_atom_decodes_to_its_trajectory_constants() {
    let (shadows, truths) = generate(11, "x", 300);
    for (s, t) in shadows.iter().zip(&truths) {
        let a: Vec<u64> = s.table.iter().map(|v| (v.round() as i64).rem_euclid(M as i64) as u64).collect();
        assert_eq!((a[0] + s.graph[0]) % MODULI[0], t.k[0]);
        assert_eq!((a[1] + s.graph[1]) % MODULI[1], t.k[1]);
        assert_eq!((a[3] + M - a[4]) % MODULI[4], t.k[4]);
        assert_eq!(t.y, outcome(&t.k));
        assert!(t.y < 6);
        assert!(t.k.iter().zip(MODULI).all(|(k, m)| *k < m));
        assert!(s.graph.iter().all(|g| *g < M));
    }
    for pair in truths.chunks(ATOMS_PER_TRAJECTORY) {
        assert!(pair.iter().all(|t| t.k == pair[0].k && t.group == pair[0].group));
    }
}
