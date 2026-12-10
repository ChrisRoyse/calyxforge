//! Debug aid: identity weights and bounds for one embedding candidate and its
//! copy, on a cohort given on the command line (use a rehearsal cohort).
use autosense::access::Role;
use autosense::split::Split;
use autosense::store::Store;
use autosense_assay::identity::{RIDGE, bound_rows, fit_weights};
use autosense_pipeline::anchors::IdentitySide;
use autosense_pipeline::candidates::Source;
use autosense_pipeline::cohort::Cohort;
use std::path::Path;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (store, data, dataset, proposal) = (Path::new(&a[1]), Path::new(&a[2]), &a[3], Path::new(&a[4]));
    let store = Store::open_ro(store).unwrap();
    let c = Cohort::load(data, &store, dataset, Role::Certifier, &[Split::DesignSelect, Split::EvalCertify]).unwrap();
    let v: serde_json::Value = serde_json::from_slice(&std::fs::read(proposal).unwrap()).unwrap();
    let s: Source = serde_json::from_value(v["source"].clone()).unwrap();
    let m = s.reading(&c, proposal.parent().unwrap()).unwrap();
    let fit = IdentitySide::leave_one_out(&c.rows(Split::DesignSelect), &c.group).problem(&[&m, &m]);
    let eval = IdentitySide::leave_one_out(&c.rows(Split::EvalCertify), &c.group).problem(&[&m, &m]);
    let mean = |v: Vec<f64>| v.iter().sum::<f64>() / v.len() as f64;
    for which in [vec![0usize], vec![0, 1]] {
        let w = fit_weights(&fit, &which, RIDGE);
        println!("instruments {which:?} weights {w:?} fit-side bits {:.4} eval-side bits {:.4}", mean(bound_rows(&fit, &which, &w)), mean(bound_rows(&eval, &which, &w)));
    }
    for w in [0.5, 1.0, 2.0, 4.0, 8.0, 16.0, 32.0] {
        println!("single weight {w:5}: fit-side {:.4} eval-side {:.4}", mean(bound_rows(&fit, &[0], &[w])), mean(bound_rows(&eval, &[0], &[w])));
    }
    let row = fit.sims[0].row(0);
    let mut sorted: Vec<f64> = row.to_vec();
    sorted.sort_by(|a, b| b.total_cmp(a));
    println!("query 0: true-item z {:.3}; top z {:?}", row[fit.query_item[0]], &sorted[..6]);
}
