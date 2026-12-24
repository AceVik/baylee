//! Paired scores on identical alternatives. No fitting or tuning.
use super::super::super::super::super::super::baseline::{Aggregate, Metrics, conditional};
use super::{Case, Result, ensure, frozen};
mod report;

fn scores(cases: &[Case]) -> Result<Vec<[Metrics; 3]>> {
    let mut scores = Vec::new();
    for case in cases {
        ensure!(case.copies > 0 && case.remaining.len() == case.both.len());
        let row = [
            conditional(&case.remaining, case.target, [0.0; 2])?,
            conditional(&case.remaining, case.target, frozen::REMAINING)?,
            conditional(&case.both, case.target, frozen::BOTH)?,
        ];
        scores.extend(std::iter::repeat_n(row, usize::try_from(case.copies)?));
    }
    Ok(scores)
}

#[test]
fn paired_ties_misses_and_permutations() -> Result<()> {
    let mut case = Case {
        remaining: vec![[0.0; 2]; 3],
        both: vec![[0.0, 1.0], [0.0, -2.0], [0.0, 1.0]],
        copies: 2,
        target: 0,
    };
    let get = |c: &Case| scores(std::slice::from_ref(c));
    let before = get(&case)?;
    assert_eq!(before.len(), 2);
    assert_eq!(before[0], before[1]);
    let [u, r, b] = before[0];
    assert_eq!(u, r);
    assert!((r.top1 - 1.0 / 3.0).abs() < 1e-14);
    assert!((b.top1 - 0.5).abs() < 1e-14 && b.nll < r.nll);
    case.both.swap(0, 1);
    assert_eq!(get(&case)?[0][2].top1.to_bits(), 0);
    case.target = 1;
    let permuted = get(&case)?[0][2];
    assert!((permuted.nll - b.nll).abs() < 1e-14 && (permuted.top1 - b.top1).abs() < 1e-14);
    case.target = 3;
    assert!(get(&case).is_err());
    Ok(())
}

#[test]
fn paired_aggregation_counts_physical_copies_then_lists_then_families() -> Result<()> {
    let sample = |target, copies| Case {
        remaining: vec![[0.0; 2]; 2],
        both: vec![[0.0, 1.0], [0.0, -1.0]],
        target,
        copies,
    };
    let mut report = Aggregate::<3>::default();
    report.record_list(1, &scores(&[])?);
    assert!(report.family_mean().is_none());
    report.record_list(1, &scores(&[sample(0, 3), sample(1, 1)])?);
    report.record_list(1, &scores(&[sample(1, 2)])?);
    report.record_list(2, &scores(&[sample(0, 1)])?);
    assert_eq!(report.support(), (7, 3, 2));
    let [u, r, b] = report.family_mean().unwrap();
    // List hits are .75, .0 and 1, so the two family means are .375 and 1.
    assert_eq!(u, r);
    assert!((r.top1 - 0.5).abs() < 1e-14 && (b.top1 - 0.6875).abs() < 1e-14);
    let gap = 2.0 * frozen::BOTH[1];
    let expected = (-gap).exp().ln_1p() + 0.3125 * gap;
    assert!((b.nll - expected).abs() < 1e-14);
    Ok(())
}
