//! Extra optimisers for VQE (ADR-059): L-BFGS, COBYLA and SPSA. They work on plain closures over
//! `&[f64]`, so they are tested on known functions apart from any circuit. `bfgs` (the default,
//! recorded by the replay set) stays in `vqe.rs` untouched.

use super::vqe::Rng64;

pub(super) struct Run {
    pub(super) theta: Vec<f64>,
    pub(super) energy: f64,
    pub(super) iterations: usize,
    pub(super) evals: usize,
    pub(super) history: Vec<f64>,
}

/// The energy and its gradient at a point.
pub(super) type ValueAndGradient<'a> = dyn Fn(&[f64]) -> (f64, Vec<f64>) + 'a;

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn norm(a: &[f64]) -> f64 {
    dot(a, a).sqrt()
}

// ---- L-BFGS ---------------------------------------------------------------------------------------

const LBFGS_MEMORY: usize = 10;

/// Limited-memory BFGS (two-loop recursion, `LBFGS_MEMORY` pairs) with an Armijo backtracking
/// line search. `f` is the energy, `fg` the energy and its gradient.
pub(super) fn lbfgs(
    f: &dyn Fn(&[f64]) -> f64,
    fg: &ValueAndGradient,
    start: Vec<f64>,
    max_iter: usize,
) -> Run {
    let n = start.len();
    let mut x = start;
    let (mut fx, mut g) = fg(&x);
    let mut evals = 1;
    let mut pairs: std::collections::VecDeque<(Vec<f64>, Vec<f64>, f64)> =
        std::collections::VecDeque::new();
    let mut history = vec![fx];
    let mut iterations = 0;
    for _ in 0..max_iter {
        let gnorm = norm(&g);
        if gnorm < 1e-9 {
            break;
        }
        iterations += 1;
        // two-loop recursion: d = -H g
        let mut q = g.clone();
        let mut alpha = vec![0.0; pairs.len()];
        for (i, (s, y, rho)) in pairs.iter().enumerate().rev() {
            alpha[i] = rho * dot(s, &q);
            for k in 0..n {
                q[k] -= alpha[i] * y[k];
            }
        }
        if let Some((s, y, _)) = pairs.back() {
            let gamma = dot(s, y) / dot(y, y);
            for v in &mut q {
                *v *= gamma;
            }
        }
        for (i, (s, y, rho)) in pairs.iter().enumerate() {
            let beta = rho * dot(y, &q);
            for k in 0..n {
                q[k] += s[k] * (alpha[i] - beta);
            }
        }
        let mut d: Vec<f64> = q.iter().map(|v| -v).collect();
        let mut slope = dot(&d, &g);
        if slope >= 0.0 {
            pairs.clear();
            d = g.iter().map(|v| -v).collect();
            slope = -gnorm * gnorm;
        }
        let mut step = if pairs.is_empty() {
            (1.0 / gnorm).min(1.0)
        } else {
            1.0
        };
        let mut xn = x.clone();
        let mut fnew = fx;
        let mut accepted = false;
        for _ in 0..40 {
            for i in 0..n {
                xn[i] = x[i] + step * d[i];
            }
            fnew = f(&xn);
            evals += 1;
            if fnew <= fx + 1e-4 * step * slope {
                accepted = true;
                break;
            }
            step *= 0.5;
        }
        if !accepted {
            break;
        }
        let gn = fg(&xn).1;
        evals += 1;
        let s: Vec<f64> = (0..n).map(|i| xn[i] - x[i]).collect();
        let y: Vec<f64> = (0..n).map(|i| gn[i] - g[i]).collect();
        let sy = dot(&s, &y);
        if sy > 1e-12 {
            if pairs.len() == LBFGS_MEMORY {
                pairs.pop_front();
            }
            pairs.push_back((s, y, 1.0 / sy));
        }
        let improvement = fx - fnew;
        x = xn.clone();
        fx = fnew;
        g = gn;
        history.push(fx);
        if improvement.abs() < 1e-13 {
            break;
        }
    }
    Run {
        theta: x,
        energy: fx,
        iterations,
        evals,
        history,
    }
}

// ---- COBYLA ---------------------------------------------------------------------------------------

/// Initial and final trust-region radius (radians for circuit angles).
pub(super) const COBYLA_RHOBEG: f64 = 1.0;
pub(super) const COBYLA_RHOEND: f64 = 1e-8;

/// Inverse of a square matrix by Gauss-Jordan with partial pivoting; `None` when singular.
fn invert(m: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    let n = m.len();
    let mut a: Vec<Vec<f64>> = m
        .iter()
        .enumerate()
        .map(|(i, row)| {
            let mut r = row.clone();
            r.extend((0..n).map(|j| if i == j { 1.0 } else { 0.0 }));
            r
        })
        .collect();
    for c in 0..n {
        let p = (c..n).max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs()))?;
        if a[p][c].abs() < 1e-300 {
            return None;
        }
        a.swap(c, p);
        let d = a[c][c];
        for v in &mut a[c] {
            *v /= d;
        }
        for r in 0..n {
            if r != c {
                let k = a[r][c];
                if k != 0.0 {
                    for j in 0..2 * n {
                        let t = a[c][j];
                        a[r][j] -= k * t;
                    }
                }
            }
        }
    }
    Some(a.into_iter().map(|r| r[n..].to_vec()).collect())
}

/// COBYLA without constraints (Powell): a simplex of `n + 1` points carries a linear model of
/// `f`; each step minimises the model on a trust region of radius `rho`, the radius halves when
/// a step fails to give a tenth of the predicted drop, and geometry steps keep the simplex
/// well shaped. One iteration is one evaluation of `f`; `max_evals` caps them.
pub(super) fn cobyla(
    f: &dyn Fn(&[f64]) -> f64,
    start: Vec<f64>,
    max_evals: usize,
    rhobeg: f64,
    rhoend: f64,
) -> Run {
    let n = start.len();
    let count = std::cell::Cell::new(0usize);
    let evals = || count.get();
    let eval = |x: &[f64]| {
        count.set(count.get() + 1);
        let v = f(x);
        if v.is_finite() { v } else { f64::INFINITY }
    };
    let mut pts = vec![start.clone()];
    let mut fv = vec![eval(&start)];
    for i in 0..n {
        let mut p = start.clone();
        p[i] += rhobeg;
        fv.push(eval(&p));
        pts.push(p);
        // a budget smaller than the simplex ends here with the best point so far
        if evals() >= max_evals && i + 1 < n {
            break;
        }
    }
    let mut rho = rhobeg;
    let mut history = Vec::new();
    let mut best_seen = f64::INFINITY;
    let argmin = |fv: &[f64]| {
        (0..fv.len())
            .min_by(|&i, &j| fv[i].total_cmp(&fv[j]))
            .unwrap_or(0)
    };
    while pts.len() == n + 1 {
        let b = argmin(&fv);
        if fv[b] < best_seen {
            best_seen = fv[b];
            history.push(best_seen);
        }
        if evals() >= max_evals {
            break;
        }
        let others: Vec<usize> = (0..=n).filter(|&j| j != b).collect();
        let d: Vec<Vec<f64>> = others
            .iter()
            .map(|&j| (0..n).map(|k| pts[j][k] - pts[b][k]).collect())
            .collect();
        let Some(inv) = invert(&d) else {
            // degenerate simplex: rebuild it around the best point
            let base = pts[b].clone();
            let fb = fv[b];
            pts = vec![base.clone()];
            fv = vec![fb];
            for i in 0..n {
                if evals() >= max_evals {
                    break;
                }
                let mut p = base.clone();
                p[i] += rho;
                fv.push(eval(&p));
                pts.push(p);
            }
            continue;
        };
        let df: Vec<f64> = others.iter().map(|&j| fv[j] - fv[b]).collect();
        let g: Vec<f64> = (0..n)
            .map(|i| (0..n).map(|k| inv[i][k] * df[k]).sum())
            .collect();
        // geometry: a vertex too far from the base, or too close to the facet of the others
        let col = |idx: usize| -> Vec<f64> { (0..n).map(|i| inv[i][idx]).collect() };
        let mut worst: Option<(usize, f64)> = None;
        for (idx, _) in others.iter().enumerate() {
            let far = norm(&d[idx]) / (2.1 * rho);
            let cn = norm(&col(idx));
            let near = cn * 0.25 * rho; // > 1 when the facet distance 1/cn is below 0.25 rho
            let bad = far.max(near);
            if bad > 1.0 && worst.is_none_or(|(_, w)| bad > w) {
                worst = Some((idx, bad));
            }
        }
        if let Some((idx, _)) = worst {
            let c = col(idx);
            let cn = norm(&c);
            let sign = if dot(&c, &g) > 0.0 { -1.0 } else { 1.0 };
            let p: Vec<f64> = (0..n).map(|k| pts[b][k] + sign * rho * c[k] / cn).collect();
            let v = eval(&p);
            pts[others[idx]] = p;
            fv[others[idx]] = v;
            continue;
        }
        let gn = norm(&g);
        let pred = rho * gn;
        if pred <= 1e-15 * (1.0 + fv[b].abs()) {
            if rho <= rhoend * (1.0 + 1e-12) {
                break;
            }
            rho = (rho * 0.5).max(rhoend);
            continue;
        }
        let step: Vec<f64> = g.iter().map(|v| -rho * v / gn).collect();
        let x: Vec<f64> = (0..n).map(|k| pts[b][k] + step[k]).collect();
        let fnew = eval(&x);
        let actual = fv[b] - fnew;
        // barycentric weights of the new point: how much each vertex it could replace keeps
        // the simplex's volume
        let mut lam = vec![0.0; n + 1];
        for (idx, &j) in others.iter().enumerate() {
            lam[j] = dot(&col(idx), &step);
        }
        lam[b] = 1.0 - others.iter().map(|&j| lam[j]).sum::<f64>();
        let improved = fnew < fv[b];
        let anchor = if improved { &x } else { &pts[b] };
        let mut pick: Option<(usize, f64)> = None;
        for j in 0..=n {
            if j == b && !improved {
                continue;
            }
            let dist = norm(&(0..n).map(|k| pts[j][k] - anchor[k]).collect::<Vec<_>>());
            let score = lam[j].abs() * (dist / rho).powi(2).max(1.0);
            if pick.is_none_or(|(_, s)| score > s) {
                pick = Some((j, score));
            }
        }
        if let Some((j, _)) = pick
            && (improved || fnew < fv[j])
        {
            pts[j] = x;
            fv[j] = fnew;
        }
        if actual < 0.1 * pred {
            if rho <= rhoend * (1.0 + 1e-12) {
                break;
            }
            rho = (rho * 0.5).max(rhoend);
        }
    }
    let b = argmin(&fv);
    if fv[b] < best_seen {
        history.push(fv[b]);
    }
    Run {
        theta: pts[b].clone(),
        energy: fv[b],
        iterations: evals(),
        evals: evals(),
        history,
    }
}

// ---- SPSA -----------------------------------------------------------------------------------------

/// Simultaneous-perturbation stochastic approximation, with Qiskit's gain sequences
/// (`a_k = a / (k + 1 + A)^0.602`, `c_k = c / (k + 1)^0.101`, `A = max_iter / 10`) and its
/// calibration of `a`: the first step has a typical size of `2 pi / 10`. Each iteration takes two
/// probes along a random +-1 direction and one evaluation at the iterate (for the history and
/// the best point, which is what is returned). Draws come from `seed` only.
pub(super) fn spsa(f: &dyn Fn(&[f64]) -> f64, start: Vec<f64>, max_iter: usize, seed: u64) -> Run {
    const ALPHA: f64 = 0.602;
    const GAMMA: f64 = 0.101;
    const C: f64 = 0.1;
    let n = start.len();
    let mut rng = Rng64::new(seed);
    let count = std::cell::Cell::new(0usize);
    let eval = |x: &[f64]| {
        count.set(count.get() + 1);
        f(x)
    };
    let direction = |rng: &mut Rng64| -> Vec<f64> {
        (0..n)
            .map(|_| if rng.unit() < 0.5 { -1.0 } else { 1.0 })
            .collect()
    };
    let probe = |x: &[f64], delta: &[f64], c: f64, eval: &dyn Fn(&[f64]) -> f64| {
        let up: Vec<f64> = (0..n).map(|k| x[k] + c * delta[k]).collect();
        let down: Vec<f64> = (0..n).map(|k| x[k] - c * delta[k]).collect();
        (eval(&up) - eval(&down)) / (2.0 * c)
    };
    let big_a = 0.1 * max_iter as f64;
    // calibrate: average |gradient estimate| over 25 directions at the start
    let mut mag = 0.0;
    for _ in 0..25 {
        let delta = direction(&mut rng);
        let slope = probe(&start, &delta, C, &eval);
        mag += slope.abs() * (n as f64).sqrt() / 25.0;
    }
    let a = if mag > 1e-12 {
        (2.0 * std::f64::consts::PI / 10.0) / mag * (big_a + 1.0).powf(ALPHA)
    } else {
        1.0
    };
    let mut x = start;
    let mut best = (x.clone(), eval(&x));
    let mut history = vec![best.1];
    for k in 0..max_iter {
        let ak = a / (k as f64 + 1.0 + big_a).powf(ALPHA);
        let ck = C / (k as f64 + 1.0).powf(GAMMA);
        let delta = direction(&mut rng);
        let slope = probe(&x, &delta, ck, &eval);
        for j in 0..n {
            x[j] -= ak * slope * delta[j];
        }
        let v = eval(&x);
        history.push(v);
        if v < best.1 {
            best = (x.clone(), v);
        }
    }
    Run {
        theta: best.0,
        energy: best.1,
        iterations: max_iter,
        evals: count.get(),
        history,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad(x: &[f64]) -> f64 {
        x.iter()
            .enumerate()
            .map(|(i, v)| (i as f64 + 1.0) * (v - 0.3 * i as f64).powi(2))
            .sum()
    }
    fn quad_g(x: &[f64]) -> (f64, Vec<f64>) {
        let g = x
            .iter()
            .enumerate()
            .map(|(i, v)| 2.0 * (i as f64 + 1.0) * (v - 0.3 * i as f64))
            .collect();
        (quad(x), g)
    }
    fn rosen(x: &[f64]) -> f64 {
        (1.0 - x[0]).powi(2) + 100.0 * (x[1] - x[0] * x[0]).powi(2)
    }
    fn rosen_g(x: &[f64]) -> (f64, Vec<f64>) {
        (
            rosen(x),
            vec![
                -2.0 * (1.0 - x[0]) - 400.0 * x[0] * (x[1] - x[0] * x[0]),
                200.0 * (x[1] - x[0] * x[0]),
            ],
        )
    }
    fn himmel(x: &[f64]) -> f64 {
        (x[0] * x[0] + x[1] - 11.0).powi(2) + (x[0] + x[1] * x[1] - 7.0).powi(2)
    }
    fn himmel_g(x: &[f64]) -> (f64, Vec<f64>) {
        let (a, b) = (x[0] * x[0] + x[1] - 11.0, x[0] + x[1] * x[1] - 7.0);
        (
            himmel(x),
            vec![4.0 * x[0] * a + 2.0 * b, 2.0 * a + 4.0 * x[1] * b],
        )
    }

    #[test]
    fn lbfgs_known_functions() {
        let r = lbfgs(&quad, &quad_g, vec![5.0, -4.0, 3.0, 8.0], 200);
        assert!(r.energy < 1e-14, "{}", r.energy);
        let r = lbfgs(&rosen, &rosen_g, vec![-1.2, 1.0], 500);
        assert!(
            r.energy < 1e-12 && (r.theta[0] - 1.0).abs() < 1e-5,
            "{:?} {}",
            r.theta,
            r.energy
        );
        // Himmelblau: four minima, all with value 0
        let r = lbfgs(&himmel, &himmel_g, vec![0.5, 0.5], 200);
        assert!(r.energy < 1e-14, "{}", r.energy);
        // starting at the minimum does nothing
        let r = lbfgs(&quad, &quad_g, vec![0.0, 0.3, 0.6], 50);
        assert_eq!(r.iterations, 0);
    }

    #[test]
    fn cobyla_known_functions() {
        let r = cobyla(
            &quad,
            vec![5.0, -4.0, 3.0, 8.0],
            5000,
            COBYLA_RHOBEG,
            COBYLA_RHOEND,
        );
        assert!(r.energy < 1e-10, "{} after {}", r.energy, r.evals);
        let r = cobyla(&rosen, vec![-1.2, 1.0], 20000, COBYLA_RHOBEG, COBYLA_RHOEND);
        // the curved valley is the hard case for a linear model: SciPy's COBYLA gets to 1e-7 in the same 20000 evaluations, this one to about 6e-5
        assert!(
            r.energy < 1e-3,
            "{:?} {} after {}",
            r.theta,
            r.energy,
            r.evals
        );
        let r = cobyla(&himmel, vec![0.5, 0.5], 5000, COBYLA_RHOBEG, COBYLA_RHOEND);
        assert!(r.energy < 1e-9, "{}", r.energy);
        // 1-D, and a function with several local minima: the nearest one is found
        let r = cobyla(
            &|x: &[f64]| (x[0] - 2.0).powi(2),
            vec![-3.0],
            500,
            1.0,
            1e-10,
        );
        assert!((r.theta[0] - 2.0).abs() < 1e-8);
        let r = cobyla(&|x: &[f64]| x[0].cos(), vec![2.5], 500, 1.0, 1e-10);
        assert!(
            (r.theta[0] - std::f64::consts::PI).abs() < 1e-6,
            "{:?}",
            r.theta
        );
        // the budget is respected
        let r = cobyla(
            &quad,
            vec![5.0, -4.0, 3.0, 8.0],
            40,
            COBYLA_RHOBEG,
            COBYLA_RHOEND,
        );
        assert!(r.evals <= 41);
    }

    #[test]
    fn spsa_known_functions_and_seeds() {
        let r = spsa(&quad, vec![2.0, -1.0, 1.0], 2000, 5);
        assert!(r.energy < 5e-2, "{}", r.energy);
        let again = spsa(&quad, vec![2.0, -1.0, 1.0], 2000, 5);
        assert_eq!(r.theta, again.theta);
        assert_eq!(r.energy, again.energy);
        let other = spsa(&quad, vec![2.0, -1.0, 1.0], 2000, 6);
        assert_ne!(r.theta, other.theta);
        assert_eq!(r.history.len(), 2001);
        assert!(r.history[0] >= r.energy);
    }

    #[test]
    fn invert_works() {
        let m = vec![vec![2.0, 1.0], vec![1.0, 3.0]];
        let i = invert(&m).unwrap();
        assert!((i[0][0] - 0.6).abs() < 1e-15 && (i[0][1] + 0.2).abs() < 1e-15);
        assert!(invert(&[vec![1.0, 2.0], vec![2.0, 4.0]]).is_none());
    }
}
