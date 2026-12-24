//! Paired log loss differences on the existing internal diagnosis.
//! Each covered family supplies one mean over its covered lists.
use super::{Report, Result, ensure};
use anyhow::Context as _;

mod land;
mod tests;

const TIE: f64 = 1e-12;

#[derive(Debug)]
struct Summary {
    better: usize,
    tied: usize,
    worse: usize,
    mean: f64,
    median: f64,
    leave_one_out: Option<(f64, f64)>,
}

fn summarize(deltas: &[f64]) -> Result<Summary> {
    let n = deltas.len();
    ensure!(
        n > 0 && deltas.iter().all(|v| v.is_finite()),
        "invalid family differences"
    );
    let count = f64::from(u32::try_from(n)?);
    let mean = deltas.iter().sum::<f64>() / count;
    ensure!(mean.is_finite());
    let better = deltas.iter().filter(|&&d| d < -TIE).count();
    let worse = deltas.iter().filter(|&&d| d > TIE).count();
    let mut sorted = deltas.to_vec();
    sorted.sort_by(f64::total_cmp);
    let median = sorted[(n - 1) / 2].midpoint(sorted[n / 2]);
    // The smallest remaining mean drops the largest difference and vice versa.
    // Sum each retained slice to avoid cancellation when removing an outlier.
    let leave_one_out = if n > 1 {
        let lower = sorted[..n - 1].iter().sum::<f64>() / (count - 1.0);
        let upper = sorted[1..].iter().sum::<f64>() / (count - 1.0);
        ensure!(lower.is_finite() && upper.is_finite() && lower <= upper);
        Some((lower, upper))
    } else {
        None
    };
    Ok(Summary {
        better,
        tied: n - better - worse,
        worse,
        mean,
        median,
        leave_one_out,
    })
}

fn differences(group: &Report<3>) -> Result<[Summary; 2]> {
    let scores = &group.scores;
    let mut uniform = Vec::new();
    let mut frequency = Vec::new();
    for lists in scores.by_family.values() {
        let [a, b, c] = lists.value().context("missing family mean")?;
        uniform.push(c.nll - a.nll);
        frequency.push(c.nll - b.nll);
    }
    let paired = [summarize(&uniform)?, summarize(&frequency)?];
    let [a, b, c] = scores.family_mean().context("missing group mean")?;
    for (summary, baseline) in paired.iter().zip([a, b]) {
        ensure!(summary.better + summary.tied + summary.worse == scores.support().2);
        ensure!(
            (summary.mean - (c.nll - baseline.nll)).abs() <= TIE,
            "unpaired loss"
        );
    }
    Ok(paired)
}

pub(super) fn report(format: &str, group: &Report<3>) -> Result<()> {
    for (reference, result) in ["uniform", "frequency"]
        .into_iter()
        .zip(differences(group)?)
    {
        let range = match result.leave_one_out {
            Some((lower, upper)) => format!("[{lower:.12},{upper:.12}]"),
            None => "none".into(),
        };
        println!(
            "paired {format} {reference} better={} tied={} worse={} mean={:.12} median={:.12} leave_one_out={range}",
            result.better, result.tied, result.worse, result.mean, result.median
        );
    }
    Ok(())
}

#[test]
fn each_family_contributes_once_after_list_averaging() -> Result<()> {
    use super::Metrics;
    let case = |x: f64| {
        [2.0, 1.0, x].map(|nll| Metrics {
            nll,
            ..Metrics::default()
        })
    };
    let mut group = Report::default();
    group.scores.record_list(1, &[case(1.0), case(3.0)]);
    group.scores.record_list(1, &[case(4.0)]);
    group.scores.record_list(2, &[case(1.0)]);
    group.scores.record_list(3, &[]);
    let [uniform, frequency] = differences(&group)?;
    assert_eq!((uniform.better, uniform.tied, uniform.worse), (1, 0, 1));
    assert_eq!(uniform.leave_one_out, Some((-1.0, 1.0)));
    assert_eq!(
        (frequency.better, frequency.tied, frequency.worse),
        (0, 1, 1)
    );
    assert_eq!(frequency.mean, 1.0);
    Ok(())
}
