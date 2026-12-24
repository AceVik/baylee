use super::summarize;
use anyhow::Result;

#[test]
fn paired_rejects_empty_or_nonfinite_deltas() {
    assert!(summarize(&[]).is_err());
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(summarize(&[-1.0, bad, 1.0]).is_err());
    }
}

#[test]
fn paired_tolerance_includes_both_endpoints() -> Result<()> {
    let edge = 1e-12_f64;
    let beyond = f64::from_bits(edge.to_bits() + 1);
    for (delta, expected) in [
        (-beyond, (1, 0, 0)),
        (-edge, (0, 1, 0)),
        (0.0, (0, 1, 0)),
        (edge, (0, 1, 0)),
        (beyond, (0, 0, 1)),
    ] {
        let s = summarize(&[delta])?;
        assert_eq!((s.better, s.tied, s.worse), expected);
        assert_eq!(s.mean, delta);
        assert_eq!(s.median, delta);
        assert_eq!(s.leave_one_out, None);
    }
    Ok(())
}

#[test]
fn paired_even_median_and_means_without_each_family() -> Result<()> {
    let s = summarize(&[1.0, -6.0, 3.0, -2.0])?;
    assert_eq!((s.better, s.tied, s.worse), (2, 0, 2));
    assert_eq!(s.mean, -1.0);
    assert_eq!(s.median, -0.5);
    let (low, high) = s.leave_one_out.unwrap();
    assert!((low + 7.0 / 3.0).abs() < 1e-14);
    assert!((high - 2.0 / 3.0).abs() < 1e-14);
    Ok(())
}

#[test]
fn paired_odd_median_retains_the_outlier_and_ignores_input_order() -> Result<()> {
    for deltas in [[1.0, 20.0, -4.0, 0.0, -2.0], [-2.0, 0.0, -4.0, 20.0, 1.0]] {
        let s = summarize(&deltas)?;
        assert_eq!((s.better, s.tied, s.worse), (2, 1, 2));
        assert_eq!(s.mean, 3.0);
        assert_eq!(s.median, 0.0);
        assert_eq!(s.leave_one_out, Some((-1.25, 4.75)));
    }
    Ok(())
}
