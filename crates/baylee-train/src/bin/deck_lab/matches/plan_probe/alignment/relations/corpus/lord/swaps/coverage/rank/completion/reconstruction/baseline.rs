//! Shared metrics for the same masked slot. The ID locates the
//! observed option only. Every ordering within a tie is equally likely.
use super::{BTreeMap, CardIndex, Result, TrainingMain, Trial, context, ensure};
use anyhow::Context as _;

mod aggregate;
pub(super) use aggregate::Aggregate;
mod tests;

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub(super) struct Metrics {
    pub(super) top1: f64,
    top5: f64,
    reciprocal_rank: f64,
    pub(super) nll: f64,
}

pub(super) fn conditional(rows: &[[f64; 2]], target: usize, weights: [f64; 2]) -> Result<Metrics> {
    let p = context::projection::score(rows, weights)?;
    let (higher, tied, nll) = context::projection::rank(&p, target)?;
    metrics(higher, tied, nll)
}

fn metrics(higher: usize, tied: usize, nll: f64) -> Result<Metrics> {
    let higher = u32::try_from(higher)?;
    let tied = u32::try_from(tied)?;
    ensure!(tied > 0 && higher.checked_add(tied).is_some());
    let hit = |k: u32| f64::from(k.saturating_sub(higher).min(tied)) / f64::from(tied);
    let reciprocal_sum = (1..=tied).map(|i| 1.0 / f64::from(higher + i)).sum::<f64>();
    Ok(Metrics {
        top1: hit(1),
        top5: hit(5),
        reciprocal_rank: reciprocal_sum / f64::from(tied),
        nll,
    })
}

fn contextual(deck: &TrainingMain, trial: &Trial, weights: [f64; 2]) -> Result<Metrics> {
    let (higher, tied, nll) = context::rank_trial(deck, trial, weights)?;
    metrics(higher, tied, nll)
}

/// Uniform, then proportional to the number of independent donor families.
fn references(options: &BTreeMap<CardIndex, usize>, target: CardIndex) -> Result<[Metrics; 2]> {
    ensure!(options.len() >= 2, "a reconstruction needs an alternative");
    let &observed = options.get(&target).context("target absent from options")?;
    let mut total = 0usize;
    let mut higher = 0;
    let mut tied = 0;
    for &weight in options.values() {
        ensure!(weight > 0, "missing independent donor");
        total = total.checked_add(weight).context("donor count overflow")?;
        higher += usize::from(weight > observed);
        tied += usize::from(weight == observed);
    }
    let nll = |weight: usize, sum: usize| -> Result<f64> {
        Ok(-(f64::from(u32::try_from(weight)?) / f64::from(u32::try_from(sum)?)).ln())
    };
    Ok([
        metrics(0, options.len(), nll(1, options.len())?)?,
        metrics(higher, tied, nll(observed, total)?)?,
    ])
}
