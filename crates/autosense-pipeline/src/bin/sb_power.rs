//! Power analysis, part 2: what the estimators read on FRESH ShadowBox worlds
//! when handed the true hidden constants as readings.
//!
//! Generates its own worlds in memory from seeds other than the cohort's and
//! never opens the sealed cohort. It answers one question before any real
//! assay: are the split sizes enough for the gate to resolve each sense at the
//! adjusted level?

use autosense::split::{Split, assign};
use autosense_assay::mat::Mat;
use autosense_assay::stack::StackOpts;
use autosense_pipeline::anchors::{IdentitySide, Outcome, identity_gain};
use autosense_shadowbox::{MODULI, generate};
use clap::Parser;
use serde_json::json;
use std::collections::BTreeMap;

#[derive(Parser)]
struct Cli {
    /// World seeds. The sealed cohort's seed is refused.
    #[arg(long, value_delimiter = ',', default_value = "101,102,103")]
    seeds: Vec<u64>,
    #[arg(long, default_value_t = 1200)]
    trajectories: usize,
}

fn main() {
    let cli = Cli::parse();
    for seed in cli.seeds {
        assert_ne!(seed, 20261210, "that is the sealed cohort's seed");
        let (_, truths) = generate(seed, "pw", cli.trajectories);
        let split_seed = format!("power-{seed}");
        let mut gid: BTreeMap<&str, usize> = BTreeMap::new();
        let mut group = Vec::new();
        let mut rows: BTreeMap<&'static str, Vec<usize>> = BTreeMap::new();
        for (i, t) in truths.iter().enumerate() {
            let next = gid.len();
            group.push(*gid.entry(t.group.as_str()).or_insert(next));
            rows.entry(assign(&split_seed, &t.group).as_str()).or_default().push(i);
        }
        let y: Vec<usize> = truths.iter().map(|t| t.y as usize).collect();
        let k = |j: usize| Mat::one_hot(&truths.iter().map(|t| t.k[j] as usize).collect::<Vec<_>>(), MODULI[j] as usize);
        let consts: Vec<Mat> = (0..5).map(k).collect();
        let parity = Mat::one_hot(&truths.iter().map(|t| ((t.k[0] + t.k[2]) % 2) as usize).collect::<Vec<_>>(), 2);
        let phase = Mat::one_hot(&truths.iter().map(|t| ((t.k[1] + t.k[3]) % 3) as usize).collect::<Vec<_>>(), 3);

        let train: Vec<usize> = [Split::DesignTrain, Split::DesignSelect].iter().flat_map(|s| rows[s.as_str()].clone()).collect();
        let eval = rows[Split::EvalCertify.as_str()].clone();
        let out = Outcome::new(6, &y, &group, train, eval.clone(), StackOpts::default());
        let (r_par, r_ph, r_k1, r_k5) = (out.read(&parity), out.read(&phase), out.read(&consts[0]), out.read(&consts[4]));
        let show = |name: &str, base: &[&[_]], joint: &[&[_]]| {
            let (iv, unconverged) = out.gain(base, joint).unwrap();
            json!({"gain": name, "mean": iv.mean, "lower": iv.lower, "upper": iv.upper, "clusters": iv.clusters, "unconverged": unconverged})
        };
        let outcome = vec![
            show("k1 alone (true 0)", &[], &[&r_k1]),
            show("parity=(k1+k3)%2 alone (true 1.0)", &[], &[&r_par]),
            show("phase=(k2+k4)%3 | parity (true 1.585)", &[&r_par], &[&r_par, &r_ph]),
            show("k5 | parity,phase (true 0)", &[&r_par, &r_ph], &[&r_par, &r_ph, &r_k5]),
            show("copy of parity | parity,phase (true 0)", &[&r_par, &r_ph], &[&r_par, &r_ph, &r_par]),
            show("panel {parity,phase} over prior (true H(y))", &[], &[&r_par, &r_ph]),
        ];

        let inst: Vec<&Mat> = consts.iter().collect();
        let fit_side = IdentitySide::leave_one_out(&rows[Split::DesignSelect.as_str()], &group);
        let eval_side = IdentitySide::leave_one_out(&eval, &group);
        let (fit, ev) = (fit_side.problem(&inst), eval_side.problem(&inst));
        let mut identity = Vec::new();
        for order in [[1usize, 3, 0, 2, 4], [0, 1, 2, 3, 4]] {
            for step in 0..5 {
                let iv = identity_gain(&fit, &ev, &order[..step], &order[..=step]).unwrap();
                identity.push(json!({"order": order.map(|j| j + 1), "admit": format!("k{}", order[step] + 1), "mean": iv.mean, "lower": iv.lower, "upper": iv.upper}));
            }
        }
        for j in 0..5 {
            let rest: Vec<usize> = (0..5).filter(|i| *i != j).collect();
            let iv = identity_gain(&fit, &ev, &rest, &[0, 1, 2, 3, 4]).unwrap();
            identity.push(json!({"last_in": format!("k{}", j + 1), "mean": iv.mean, "lower": iv.lower, "upper": iv.upper, "items": ev.n_items}));
        }
        println!("{}", json!({"seed": seed, "h_y_eval": out.eval_entropy(), "outcome": outcome, "identity": identity}));
    }
}
