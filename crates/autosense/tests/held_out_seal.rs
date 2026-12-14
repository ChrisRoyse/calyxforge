//! Held-out packages: every function of a named package is sealed, nothing else moves, and the seed records the list.

use autosense::error::Code;
use autosense::split::{AtomRef, Split, assign, held_out_suffix, seal, seal_held_out};

fn atoms() -> Vec<AtomRef> {
    let mut v = Vec::new();
    for p in ["alpha", "alphabet", "beta", "gamma"] {
        for f in 0..400 {
            for i in 0..2 {
                v.push(AtomRef { id: format!("{p}-{f}-{i}"), group: format!("{p}::m.py::f{f}") });
            }
        }
    }
    v
}

#[test]
fn held_out_packages_are_sealed_and_the_rest_keep_their_hash_split() {
    let held = vec!["alpha".to_string(), "gamma".to_string()];
    let seed = format!("s1{}", held_out_suffix(&held));
    let (m, a) = seal_held_out("d", &seed, &atoms(), &held).unwrap();
    let (_, plain) = seal("d", &seed, &atoms()).unwrap();
    let mut moved = 0;
    for x in atoms() {
        let pkg = x.group.split("::").next().unwrap();
        if pkg == "alpha" || pkg == "gamma" {
            assert_eq!(a[&x.id], Split::SealedFinal, "{}", x.group);
            moved += usize::from(plain[&x.id] != Split::SealedFinal);
        } else {
            // "alphabet" starts with "alpha" but is another package: it must not be held out.
            assert_eq!(a[&x.id], assign(&seed, &x.group), "{}", x.group);
        }
    }
    assert!(moved > 800, "the plain seal would have put most of those rows elsewhere ({moved})");
    assert_eq!(m.seed, seed);
    assert!(m.splits["sealed-final"].n_groups >= 800);
}

#[test]
fn a_seed_that_does_not_name_the_list_is_refused() {
    let held = vec!["alpha".to_string()];
    for (seed, list) in [("s1".to_string(), held.clone()), (format!("s1{}", held_out_suffix(&["beta".to_string()])), held.clone()),
                         ("s1|held-out=beta,alpha".to_string(), vec!["beta".to_string(), "alpha".to_string()])] {
        let e = seal_held_out("d", &seed, &atoms(), &list).unwrap_err();
        assert_eq!(e.code, Code::ErrValidation, "{seed}");
    }
}

#[test]
fn no_held_out_list_is_the_plain_seal() {
    let (m1, a1) = seal("d", "s1", &atoms()).unwrap();
    let (m2, a2) = seal_held_out("d", "s1", &atoms(), &[]).unwrap();
    assert_eq!((m1, a1), (m2, a2));
}
