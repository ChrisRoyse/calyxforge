//! Seeded synthetic populations with known ground truth.

use rand::Rng;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

/// Standard normal by Box-Muller.
pub fn normal(rng: &mut ChaCha8Rng) -> f64 {
    let u1: f64 = rng.random::<f64>().max(f64::MIN_POSITIVE);
    let u2: f64 = rng.random::<f64>();
    (-2.0 * u1.ln()).sqrt() * (std::f64::consts::TAU * u2).cos()
}

/// Balanced `classes`-class sample. Coordinate 0 is `N(sep * (c - mid), 1)`;
/// the remaining `dim - 1` coordinates are independent standard normal noise.
pub fn gaussian_classes(
    seed: u64,
    n: usize,
    classes: usize,
    sep: f64,
    dim: usize,
) -> (Vec<Vec<f32>>, Vec<usize>) {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mid = (classes as f64 - 1.0) / 2.0;
    let mut x = Vec::with_capacity(n);
    let mut y = Vec::with_capacity(n);
    for i in 0..n {
        let c = i % classes;
        let mut row = Vec::with_capacity(dim);
        row.push((sep * (c as f64 - mid) + normal(&mut rng)) as f32);
        for _ in 1..dim {
            row.push(normal(&mut rng) as f32);
        }
        x.push(row);
        y.push(c);
    }
    (x, y)
}
