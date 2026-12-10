//! Identity-anchor design study on simulated worlds (no cohort, no generator
//! output): for a choice of constant moduli, trajectory count and atoms per
//! trajectory, does the gate keep sight of its weak planted control through
//! five admissions? Readings are the true constants.

use autosense::split::{Split, assign};
use autosense_assay::mat::Mat;
use autosense_pipeline::anchors::IdentitySide;
use autosense_pipeline::gate::{PlantedTruth, assay_identity};
use clap::Parser;
use rand::Rng;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use std::collections::BTreeMap;

#[derive(Parser)]
struct Cli {
    #[arg(long, value_delimiter = ',')]
    moduli: Vec<usize>,
    #[arg(long)]
    trajectories: usize,
    #[arg(long)]
    atoms: usize,
    #[arg(long)]
    leave_one_out: bool,
    #[arg(long, value_delimiter = ',', default_value = "201,202,203")]
    seeds: Vec<u64>,
}

fn main() {
    let cli = Cli::parse();
    for seed in &cli.seeds {
        let mut rng = ChaCha8Rng::seed_from_u64(*seed);
        let n = cli.trajectories * cli.atoms;
        let ks: Vec<Vec<usize>> = (0..cli.trajectories).map(|_| cli.moduli.iter().map(|m| rng.random_range(0..*m)).collect()).collect();
        let group: Vec<usize> = (0..n).map(|i| i / cli.atoms).collect();
        let mut rows: BTreeMap<&'static str, Vec<usize>> = BTreeMap::new();
        for i in 0..n {
            rows.entry(assign(&format!("design-{seed}"), &format!("t{}", group[i])).as_str()).or_default().push(i);
        }
        let consts: Vec<Mat> = (0..cli.moduli.len()).map(|j| Mat::one_hot(&group.iter().map(|g| ks[*g][j]).collect::<Vec<_>>(), cli.moduli[j])).collect();
        let side = |s: Split| {
            if cli.leave_one_out { IdentitySide::leave_one_out(&rows[s.as_str()], &group) } else { IdentitySide::new(&rows[s.as_str()], &group) }
        };
        let (fit, eval) = (side(Split::DesignSelect), side(Split::EvalCertify));
        let mut order: Vec<usize> = (0..cli.moduli.len()).collect();
        order.sort_by_key(|j| std::cmp::Reverse(cli.moduli[*j]));
        let names: Vec<String> = (0..cli.moduli.len()).map(|j| format!("k{}", j + 1)).collect();
        let mut seated: Vec<(&str, &Mat)> = Vec::new();
        // Recovery truths are not the question here; conditional sight is.
        let truth = PlantedTruth { weak_bits: 0.0, strong_bits: 0.0 };
        for j in order {
            let r = assay_identity(&fit, &eval, &seated, &names[j], &consts[j], truth, *seed).unwrap();
            let weak = r.controls.iter().find(|c| c.name == "planted:weak:conditional").unwrap();
            println!(
                "seed {seed} items {} queries {} admit {} gain {:.3} lower {:.3} | weak planted mean {:.3} lower {:.3} | {:?}",
                eval.n_items, eval.query_item.len(), names[j], r.gain.mean, r.gain.lower, weak.mean, weak.lower, r.verdict
            );
            seated.push((&names[j], &consts[j]));
        }
    }
}
