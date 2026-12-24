//! Two shared weights. Scoring never sees the index of the held-out card.
use super::{Features, Result, ensure};

pub(in super::super) mod fixture;
mod objective;
pub(in super::super) use objective::copies;

pub(in super::super) fn rank_trial(
    deck: &super::TrainingMain,
    trial: &super::Trial,
    weights: [f64; 2],
) -> Result<(usize, usize, f64)> {
    let (input, count, target) = super::encode_trial(deck, trial)?;
    let p = project(&input, count, weights)?;
    rank(&p, target)
}

pub(in super::super) fn rank<R: AsRef<[[f64; 2]]>>(
    p: &Projection<R>,
    target: usize,
) -> Result<(usize, usize, f64)> {
    let (nll, _) = p.loss(target)?;
    // Rank finite logits directly. Tiny softmax probabilities may round to zero.
    let observed = p.logits[target];
    let higher = p.logits.iter().filter(|&&x| x > observed).count();
    let tied = p
        .logits
        .iter()
        .filter(|&&x| x.partial_cmp(&observed) == Some(std::cmp::Ordering::Equal))
        .count();
    Ok((higher, tied, nll))
}

pub(in super::super) struct Projection<R = Vec<[f64; 2]>> {
    rows: R,
    pub(in super::super) logits: Vec<f64>,
}

fn project(input: &Features, count: usize, weights: [f64; 2]) -> Result<Projection> {
    score(normalized(input, count)?, weights)
}

fn normalized(input: &Features, count: usize) -> Result<Vec<[f64; 2]>> {
    super::coverage::classify(input, count)?;
    let mut rows = vec![[0.0; 2]; count];
    for (column, axis) in [&input.outgoing, &input.incoming].into_iter().enumerate() {
        if let Some(hits) = &axis.hits {
            let denominator = f64::from(u32::try_from(axis.known)?);
            for (row, &n) in rows.iter_mut().zip(hits) {
                row[column] = f64::from(u32::try_from(n)?) / denominator;
            }
        }
    }
    Ok(rows)
}

pub(in super::super) fn score<R: AsRef<[[f64; 2]]>>(
    rows: R,
    weights: [f64; 2],
) -> Result<Projection<R>> {
    ensure!(weights.iter().all(|w| w.is_finite()), "invalid weight");
    let logits: Vec<_> = rows
        .as_ref()
        .iter()
        .map(|x| x[0] * weights[0] + x[1] * weights[1])
        .collect();
    ensure!(logits.iter().all(|x| x.is_finite()), "logit overflow");
    Ok(Projection { rows, logits })
}

impl<R: AsRef<[[f64; 2]]>> Projection<R> {
    pub(in super::super) fn loss(&self, target: usize) -> Result<(f64, [f64; 2])> {
        let (nll, grad, _) = self.loss_terms(target)?;
        Ok((nll, grad))
    }

    fn loss_terms(&self, target: usize) -> Result<(f64, [f64; 2], Vec<f64>)> {
        let rows = self.rows.as_ref();
        ensure!(
            rows.len() == self.logits.len() && rows.len() >= 2,
            "invalid projection"
        );
        ensure!(target < self.logits.len(), "invalid target index");
        let max = self
            .logits
            .iter()
            .copied()
            .fold(f64::NEG_INFINITY, f64::max);
        let mass = |logit: f64| (logit - max).exp();
        let mut probabilities: Vec<_> = self.logits.iter().copied().map(mass).collect();
        let sum: f64 = probabilities.iter().sum();
        let nll = (max - self.logits[target]) + sum.ln();
        ensure!(nll.is_finite(), "loss overflow");
        let mut grad = [0.0; 2];
        for (row, prob) in rows.iter().zip(&mut probabilities) {
            *prob /= sum;
            for i in 0..2 {
                grad[i] += (row[i] - rows[target][i]) * *prob;
            }
        }
        Ok((nll, grad, probabilities))
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Axis, features};
    use super::*;
    use baylee_core::generated::index::{
        ELVISH_ARCHDRUID as A, GENERAL_KUDRO_OF_DRANNITH as K, NORWOOD_RANGER as R,
        WOODLAND_DRUID as D,
    };

    #[test]
    fn zero_start_matches_uniform_and_normalizes_physical_copies() -> Result<()> {
        let input = features(&[A, K, A], &[R, D])?;
        let p = project(&input, 2, [0.0; 2])?;
        assert_eq!(p.logits, [0.0; 2]);
        assert_eq!(p.loss(0)?, (2_f64.ln(), [0.0, -1.0 / 6.0]));
        let p = project(&input, 2, [2.0, 3.0])?;
        assert_eq!(p.logits, [2.0, 1.0]);
        let q = project(&features(&[K, A, A], &[D, R])?, 2, [2.0, 3.0])?;
        assert_eq!(q.logits, [1.0, 2.0]);
        assert_eq!(p.loss(0)?, q.loss(1)?);
        assert!(p.loss(2).is_err());
        Ok(())
    }

    #[test]
    fn directional_gradients_match_central_differences() -> Result<()> {
        let axis = |hits| Axis {
            known: 4,
            unknown: 2,
            hits: Some(hits),
        };
        let input = Features {
            outgoing: axis(vec![0, 1, 4]),
            incoming: axis(vec![2, 4, 0]),
            excluded: 1,
        };
        let weights = [2.0, -1.0];
        let p = project(&input, 3, weights)?;
        assert_eq!(p.logits, [-0.5, -0.5, 2.0]);
        for target in 0..3 {
            let (_, grad) = p.loss(target)?;
            for i in 0..2 {
                let value = |delta| -> Result<f64> {
                    let mut w = weights;
                    w[i] += delta;
                    Ok(project(&input, 3, w)?.loss(target)?.0)
                };
                let h = 1e-5;
                let approx = (value(h)? - value(-h)?) / (2.0 * h);
                assert!((grad[i] - approx).abs() < 1e-9);
            }
        }
        Ok(())
    }

    #[test]
    fn masked_axis_and_stable_loss() -> Result<()> {
        let mut input = features(&[A, A], &[R, D])?;
        input.outgoing = Axis {
            known: 0,
            unknown: 2,
            hits: None,
        };
        let p = project(&input, 2, [f64::MAX, 1000.0])?;
        assert_eq!(p.loss(1)?, (1000.0, [0.0, 1.0]));
        assert!(project(&input, 2, [f64::NAN, 0.0]).is_err());
        assert!(project(&input, 3, [0.0; 2]).is_err());
        input.outgoing = Axis {
            known: 2,
            unknown: 0,
            hits: Some(vec![2, 0]),
        };
        assert!(project(&input, 2, [f64::MAX; 2]).is_err());
        Ok(())
    }
}
