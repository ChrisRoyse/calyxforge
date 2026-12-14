//! The calibration's population when packages are sealed whole: their functions are not in it.

use autosense::split::{AtomRef, held_out_suffix, seal_held_out};
use autosense_pipeline::selective_tier::Draw;

#[test]
fn held_out_functions_leave_the_sampled_population() {
    let mut atoms = Vec::new();
    for p in ["alpha", "beta", "gamma"] {
        for f in 0..500 {
            atoms.push(AtomRef { id: format!("{p}-{f}"), group: format!("{p}::m.py::f{f}") });
        }
    }
    let held = vec!["gamma".to_string()];
    let seed = format!("s{}", held_out_suffix(&held));
    let (with, _) = seal_held_out("d", &seed, &atoms, &held).unwrap();
    let (plain, _) = seal_held_out("d", &seed, &atoms[..1000], &[]).unwrap_or_else(|_| seal_held_out("d", "s", &atoms[..1000], &[]).unwrap());
    let n = |m: &autosense::split::SealManifest, s: &str| m.splits[s].n_groups as usize;
    // Sealed-Final holds gamma's 500 functions plus the hash-sealed ones of alpha and beta.
    let hash_sealed = n(&with, "sealed-final") - 500;
    assert_eq!(Draw::sealed(&with).unwrap().population, Some(n(&with, "eval-certify") + hash_sealed + 500));
    assert_eq!(Draw::sealed_excluding(&with, 500).unwrap().population, Some(n(&with, "eval-certify") + hash_sealed));
    // The same two packages sealed on their own, same seed: the same population.
    if plain.seed == seed {
        assert_eq!(Draw::sealed(&plain).unwrap().population, Draw::sealed_excluding(&with, 500).unwrap().population);
    }
    assert!(Draw::sealed_excluding(&with, 100_000).is_err(), "more held-out functions than sealed ones is refused");
}
