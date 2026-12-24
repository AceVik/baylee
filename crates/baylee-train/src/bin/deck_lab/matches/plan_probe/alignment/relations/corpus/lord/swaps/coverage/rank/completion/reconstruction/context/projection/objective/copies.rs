//! Weight identical residual queries by the number of physical copies
//! they represent. Copy counts never enter candidate scoring.
use super::{Families, Mean, Result, Stats, ensure};

/// Feature rows are borrowed so both fits operate on a single prepared
/// population. Multiplicity and answer stay on the loss side.
pub struct Example<'a> {
    pub rows: &'a [[f64; 2]],
    pub target: usize,
    pub copies: u32,
}

#[derive(Debug, PartialEq)]
pub struct Solution {
    pub weights: [f64; 2],
    pub iterations: usize,
    pub nll: f64,
    pub objective: f64,
    pub gradient: [f64; 2],
}

pub fn solve(lists: &[(u64, Vec<Example<'_>>)], uniform: f64) -> Result<Solution> {
    use super::{super::score, newton, observation};
    let data = |weights| -> Result<Stats> {
        let mut families = Families::default();
        for (family, list) in lists {
            ensure!(!list.is_empty(), "empty training list");
            let mut cases = Vec::with_capacity(list.len());
            for example in list {
                let p = score(example.rows, weights)?;
                cases.push((observation(&p, example.target)?, example.copies));
            }
            families.record_copies(*family, &cases)?;
        }
        families.mean()
    };
    ensure!(
        (data([0.0; 2])?.nll - uniform).abs() < 1e-12,
        "wrong uniform loss"
    );
    let fit = newton::optimize(data)?;
    Ok(Solution {
        weights: fit.weights,
        iterations: fit.iterations,
        nll: data(fit.weights)?.nll,
        objective: fit.objective.nll,
        gradient: fit.objective.gradient,
    })
}

#[test]
fn weighted_fit_matches_the_binary_likelihood_with_ridge() -> Result<()> {
    use std::f64::consts::LN_2;
    let input = |target, copies| Example {
        rows: &[[0.5, 0.0], [-0.5, 0.0]],
        target,
        copies,
    };
    let list = [(14, vec![input(0, 3), input(1, 1)])];
    let solution = solve(&list, LN_2)?;
    let [a, b] = solution.weights;
    assert_eq!(b.to_bits(), 0);
    // p(first) = sigmoid(a). At the optimum, p - 3/4 + lambda*a = 0.
    let p = 1.0 / (1.0 + (-a).exp());
    assert!((p - 0.75 + 1e-4 * a).abs() < 1e-9);
    assert!((solution.nll + 0.75 * p.ln() + 0.25 * (-p).ln_1p()).abs() < 1e-12);
    assert!((solution.objective - solution.nll - 0.5e-4 * a * a).abs() < 1e-12);
    assert!(solution.gradient[0].abs() <= 1e-9 && solution.iterations > 0);
    assert_eq!(solve(&list, LN_2)?, solution);
    assert!(solve(&list, 0.0).is_err());
    assert!(solve(&[(14, vec![input(2, 1)])], LN_2).is_err());
    assert!(solve(&[(14, vec![input(0, 0)])], LN_2).is_err());
    assert!(solve(&[], LN_2).is_err());
    Ok(())
}

impl Families {
    fn record_copies(&mut self, family: u64, cases: &[(Stats, u32)]) -> Result<()> {
        if cases.is_empty() {
            return Ok(());
        }
        let mut totals = Mean::default();
        let mut count = 0u32;
        for &(stats, n) in cases {
            ensure!(n > 0, "empty group");
            count = count
                .checked_add(n)
                .ok_or_else(|| anyhow::anyhow!("copy count overflow"))?;
            let k = f64::from(n);
            totals.add(Stats {
                nll: stats.nll * k,
                gradient: stats.gradient.map(|v| v * k),
                hessian: stats.hessian.map(|row| row.map(|v| v * k)),
            })?;
        }
        let list = Mean {
            sum: totals.sum,
            count: usize::try_from(count)?,
        };
        self.0.entry(family).or_default().add(list.value()?)
    }
}

#[test]
fn copies_equal_expanded_observations_before_family_weighting() -> Result<()> {
    use super::{super::score, observation};
    let p = score([[1.0, 0.5], [-1.0, -0.5]], [0.0; 2])?;
    let a = observation(&p, 0)?;
    let b = observation(&p, 1)?;
    let mut expanded = Families::default();
    expanded.record(1, &[a, a, a, b])?;
    expanded.record(1, &[b])?;
    expanded.record(2, &[a, a])?;
    let mut grouped = Families::default();
    grouped.record_copies(1, &[(a, 3), (b, 1)])?;
    grouped.record_copies(1, &[(b, 1)])?;
    grouped.record_copies(2, &[(a, 2)])?;
    grouped.record_copies(3, &[])?;
    let s = grouped.mean()?;
    assert_eq!(s, expanded.mean()?);
    // Family one averages -1/2 and +1, family two contributes -1.
    assert_eq!(s.gradient, [-0.375, -0.1875]);
    assert_eq!(s.hessian, [[1.0, 0.5], [0.5, 0.25]]);
    Ok(())
}

#[test]
fn invalid_copy_counts_leave_families_unchanged() {
    let a = Stats::default();
    let mut f = Families::default();
    assert!(f.record_copies(1, &[(a, 1), (a, 0)]).is_err());
    assert!(f.record_copies(2, &[(a, u32::MAX), (a, 1)]).is_err());
    assert!(
        f.record_copies(3, &[(Stats { nll: f64::MAX, ..a }, 2)])
            .is_err()
    );
    assert!(f.0.is_empty());
}
