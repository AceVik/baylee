//! The two-parameter training objective has no validation input.
use super::{Result, Stats, ensure};
use anyhow::Context as _;

mod tests;

const RIDGE: f64 = 1e-4;
const TOLERANCE: f64 = 1e-9;
const MAX_UPDATES: usize = 24;
const MAX_HALVINGS: i32 = 24;

pub(super) struct Fit {
    pub(super) weights: [f64; 2],
    pub(super) iterations: usize,
    pub(super) objective: Stats,
}

fn regularize(data: Stats, weights: [f64; 2]) -> Result<Stats> {
    let mut result = data.checked()?;
    for (i, w) in weights.into_iter().enumerate() {
        result.nll += 0.5 * RIDGE * w * w;
        result.gradient[i] += RIDGE * w;
        result.hessian[i][i] += RIDGE;
    }
    result.checked()
}

pub(super) fn optimize(data: impl Fn([f64; 2]) -> Result<Stats>) -> Result<Fit> {
    let evaluate = |w| regularize(data(w)?, w);
    let mut weights = [0.0; 2];
    let mut objective = evaluate(weights)?;
    for iterations in 0..=MAX_UPDATES {
        let [[xx, xy], [yx, yy]] = objective.hessian;
        let det = xx * yy - xy * yx;
        ensure!(
            xy.partial_cmp(&yx) == Some(std::cmp::Ordering::Equal)
                && xx > 0.0
                && det.is_finite()
                && det > 0.0,
            "invalid curvature"
        );
        let [x, y] = objective.gradient;
        if x.abs().max(y.abs()) <= TOLERANCE {
            return Ok(Fit {
                weights,
                iterations,
                objective,
            });
        }
        ensure!(iterations < MAX_UPDATES, "Newton iteration limit");
        // Solve H delta = -gradient without constructing an inverse.
        let dx = (xy * y - yy * x) / det;
        let dy = (yx * x - xx * y) / det;
        let slope = x * dx + y * dy;
        ensure!(slope.is_finite() && slope < 0.0, "expected descent");
        let mut accepted = None;
        for halving in 0..=MAX_HALVINGS {
            let step = 2.0_f64.powi(-halving);
            let next = [weights[0] + step * dx, weights[1] + step * dy];
            ensure!(next.iter().all(|v| v.is_finite()), "non-finite update");
            let trial = evaluate(next)?;
            if trial.nll <= objective.nll + 1e-4 * step * slope {
                accepted = Some((next, trial));
                break;
            }
        }
        (weights, objective) = accepted.context("no acceptable Newton step")?;
    }
    anyhow::bail!("Newton iteration limit")
}
