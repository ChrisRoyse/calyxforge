//! `posteriors`, the predictor a panel unlocks, against what must hold of it.

use autosense_assay::mat::Mat;
use autosense_assay::stack::{StackOpts, Task, gain_rows, posteriors, stage_one};
use autosense_assay::synth::gaussian_classes;

fn mat(x: &[Vec<f32>]) -> Mat {
    Mat::from_rows(&x.iter().map(|r| r.iter().map(|v| f64::from(*v)).collect()).collect::<Vec<_>>())
}

fn run(sep: f64, opts: &StackOpts) -> (Mat, Vec<usize>, Vec<f64>, usize) {
    let classes = 4;
    let (xt, yt) = gaussian_classes(71, 1200, classes, sep, 3);
    let (xe, ye) = gaussian_classes(72, 800, classes, sep, 3);
    let g: Vec<usize> = (0..yt.len()).collect();
    let task = Task { classes, y_train: &yt, g_train: &g, y_eval: &ye };
    let r = stage_one(&mat(&xt), &mat(&xe), &task, opts);
    let joint: Vec<&[_]> = vec![r.as_slice()];
    let (post, unconverged) = posteriors(&task, &joint, opts);
    let rows = gain_rows(&task, &[], &joint, opts);
    (post, ye, rows.joint_log2, unconverged)
}

fn accuracy(post: &Mat, y: &[usize]) -> f64 {
    let hits = (0..y.len()).filter(|i| post.row(*i).iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).unwrap().0 == y[*i]).count();
    hits as f64 / y.len() as f64
}

#[test]
fn rows_are_distributions_and_agree_with_the_log_loss_the_gain_uses() {
    // One seed: the posterior of the true class IS the log-loss term, exactly.
    let one = StackOpts { seeds: vec![11], ..StackOpts::default() };
    let (post, y, joint_log2, unconverged) = run(3.0, &one);
    assert_eq!(unconverged, 0);
    for i in 0..y.len() {
        let row = post.row(i);
        assert!((row.iter().sum::<f64>() - 1.0).abs() < 1e-9);
        assert!(row.iter().all(|p| (0.0..=1.0).contains(p)));
        assert!((row[y[i]].log2() - joint_log2[i]).abs() < 1e-9, "row {i}: {} vs {}", row[y[i]].log2(), joint_log2[i]);
    }
    // Five seeds: still distributions.
    let (post, y, _, _) = run(3.0, &StackOpts::default());
    assert!((0..y.len()).all(|i| (post.row(i).iter().sum::<f64>() - 1.0).abs() < 1e-9));
}

#[test]
fn accuracy_follows_the_signal_and_falls_to_chance_without_it() {
    let opts = StackOpts::default();
    let (post, y, _, _) = run(6.0, &opts);
    let strong = accuracy(&post, &y);
    let (post, y, _, _) = run(0.0, &opts);
    let none = accuracy(&post, &y);
    println!("accuracy at separation 6: {strong:.3}; at 0: {none:.3}");
    assert!(strong > 0.98, "{strong}");
    assert!((none - 0.25).abs() < 0.06, "{none}");
}
