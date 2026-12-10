//! L2-regularised multinomial logistic regression.
//!
//! Features are standardised on the fitting rows only. The solver is
//! accelerated gradient descent with a step from the smoothness bound
//! `L <= 0.5 * lambda_max(X'X / n) + lambda` (Böhning 1992) and a
//! gradient-based momentum restart. A fit that does not reach the gradient
//! tolerance is flagged, never silently used as if converged.

use crate::mat::Mat;

pub const MAX_ITERS: usize = 4000;
pub const GRAD_TOL: f64 = 1e-5;

#[derive(Debug, Clone)]
pub struct Model {
    pub classes: usize,
    pub dim: usize,
    mean: Vec<f64>,
    inv_scale: Vec<f64>,
    /// `classes * dim` weights then `classes` biases.
    theta: Vec<f64>,
    pub converged: bool,
    pub iters: usize,
}

fn standardise(x: &Mat, mean: &[f64], inv_scale: &[f64]) -> Mat {
    let mut z = x.clone();
    for i in 0..z.rows {
        for (j, v) in z.row_mut(i).iter_mut().enumerate() {
            *v = (*v - mean[j]) * inv_scale[j];
        }
    }
    z
}

/// Largest eigenvalue of `Z'Z / n` by power iteration.
fn lambda_max(z: &Mat) -> f64 {
    let d = z.cols;
    if d == 0 || z.rows == 0 {
        return 0.0;
    }
    let mut v: Vec<f64> = (0..d).map(|j| 1.0 + (j as f64 * 0.7548776662).fract()).collect();
    let mut lam = 0.0;
    for _ in 0..200 {
        let mut next = vec![0.0; d];
        for i in 0..z.rows {
            let r = z.row(i);
            let dot: f64 = r.iter().zip(&v).map(|(a, b)| a * b).sum();
            for (n, a) in next.iter_mut().zip(r) {
                *n += a * dot;
            }
        }
        let norm = next.iter().map(|a| a * a).sum::<f64>().sqrt();
        if norm == 0.0 {
            return 0.0;
        }
        let vnorm = v.iter().map(|a| a * a).sum::<f64>().sqrt();
        lam = norm / (z.rows as f64) / vnorm;
        v = next.iter().map(|a| a / norm).collect();
    }
    lam
}

/// Row-wise natural-log softmax of `z * W' + b`, written into `out`.
fn log_softmax(z: &Mat, theta: &[f64], classes: usize, out: &mut Mat) {
    let d = z.cols;
    for i in 0..z.rows {
        let r = z.row(i);
        let o = out.row_mut(i);
        let mut top = f64::NEG_INFINITY;
        for c in 0..classes {
            let w = &theta[c * d..(c + 1) * d];
            let v = w.iter().zip(r).map(|(a, b)| a * b).sum::<f64>() + theta[classes * d + c];
            o[c] = v;
            top = top.max(v);
        }
        let lse = top + o.iter().map(|v| (v - top).exp()).sum::<f64>().ln();
        for v in o.iter_mut() {
            *v -= lse;
        }
    }
}

fn gradient(z: &Mat, y: &[usize], theta: &[f64], classes: usize, lambda: f64, lp: &mut Mat, g: &mut [f64]) {
    let (n, d) = (z.rows, z.cols);
    log_softmax(z, theta, classes, lp);
    g.fill(0.0);
    for i in 0..n {
        let r = z.row(i);
        for c in 0..classes {
            let e = lp.row(i)[c].exp() - if y[i] == c { 1.0 } else { 0.0 };
            for (gj, a) in g[c * d..(c + 1) * d].iter_mut().zip(r) {
                *gj += e * a;
            }
            g[classes * d + c] += e;
        }
    }
    let inv = 1.0 / n as f64;
    for (k, gk) in g.iter_mut().enumerate() {
        *gk *= inv;
        if k < classes * d {
            *gk += lambda * theta[k];
        }
    }
}

pub fn fit(x: &Mat, y: &[usize], classes: usize, lambda: f64) -> Model {
    assert_eq!(x.rows, y.len(), "rows and labels differ");
    assert!(x.rows > 0 && classes >= 2 && lambda > 0.0);
    let (n, d) = (x.rows, x.cols);
    let mut mean = vec![0.0; d];
    for i in 0..n {
        for (m, v) in mean.iter_mut().zip(x.row(i)) {
            *m += v;
        }
    }
    mean.iter_mut().for_each(|m| *m /= n as f64);
    let mut var = vec![0.0; d];
    for i in 0..n {
        for (j, v) in x.row(i).iter().enumerate() {
            var[j] += (v - mean[j]).powi(2);
        }
    }
    // A constant column carries nothing; it is mapped to zero, not divided by zero.
    let inv_scale: Vec<f64> = var
        .iter()
        .map(|v| {
            let sd = (v / n as f64).sqrt();
            if sd > 1e-12 { 1.0 / sd } else { 0.0 }
        })
        .collect();
    let z = standardise(x, &mean, &inv_scale);
    let step = 1.0 / (0.5 * 1.1 * lambda_max(&z).max(1.0) + lambda);

    let p = classes * d + classes;
    let mut theta = vec![0.0; p];
    let mut look = theta.clone();
    let mut g = vec![0.0; p];
    let mut lp = Mat::zeros(n, classes);
    let mut t = 1.0f64;
    let mut converged = false;
    let mut iters = 0;
    for it in 1..=MAX_ITERS {
        iters = it;
        gradient(&z, y, &look, classes, lambda, &mut lp, &mut g);
        let gmax = g.iter().fold(0.0f64, |a, b| a.max(b.abs()));
        let next: Vec<f64> = look.iter().zip(&g).map(|(a, b)| a - step * b).collect();
        let uphill: f64 = g.iter().zip(next.iter().zip(&theta)).map(|(gk, (a, b))| gk * (a - b)).sum();
        if uphill > 0.0 {
            t = 1.0;
        }
        let t_next = (1.0 + (1.0 + 4.0 * t * t).sqrt()) / 2.0;
        let beta = (t - 1.0) / t_next;
        look = next.iter().zip(&theta).map(|(a, b)| a + beta * (a - b)).collect();
        theta = next;
        t = t_next;
        if gmax <= GRAD_TOL {
            converged = true;
            break;
        }
    }
    Model { classes, dim: d, mean, inv_scale, theta, converged, iters }
}

impl Model {
    /// Natural-log class posteriors, one row per input row.
    pub fn log_probs(&self, x: &Mat) -> Mat {
        assert_eq!(x.cols, self.dim, "feature count differs from the fit");
        let z = standardise(x, &self.mean, &self.inv_scale);
        let mut out = Mat::zeros(x.rows, self.classes);
        log_softmax(&z, &self.theta, self.classes, &mut out);
        out
    }
}

/// Mean log-loss in nats of `model` on `(x, y)`.
pub fn log_loss(model: &Model, x: &Mat, y: &[usize]) -> f64 {
    let lp = model.log_probs(x);
    -y.iter().enumerate().map(|(i, c)| lp.row(i)[*c]).sum::<f64>() / y.len() as f64
}
