//! Weight identical residual queries by the number of physical copies
//! they represent. Copy counts never enter candidate scoring.
use super::{Families, Mean, Result, Stats, ensure};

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
