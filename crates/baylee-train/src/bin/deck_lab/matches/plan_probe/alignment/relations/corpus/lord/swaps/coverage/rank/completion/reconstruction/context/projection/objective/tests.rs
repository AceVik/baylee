use super::super::super::{Axis, Features};
use super::super::project;
use super::{Families, Result, Stats, observation};

fn sample(x: f64) -> Stats {
    Stats {
        nll: x,
        gradient: [x, -x],
        hessian: [[x, -x / 2.0], [-x / 2.0, x]],
    }
}

#[test]
fn objective_weights_cases_then_lists_then_families() -> Result<()> {
    let rows = [
        (7, vec![sample(1.0), sample(0.0)]),
        (7, vec![sample(0.0)]),
        (7, vec![]),
        (8, vec![sample(1.0)]),
        (9, vec![]),
    ];
    let mut families = Families::default();
    assert!(families.mean().is_err());
    families.record(4, &[])?;
    assert!(families.mean().is_err());
    for (family, cases) in &rows {
        families.record(*family, cases)?;
    }
    // Family 7 averages 1/2 and 0, family 8 has a single 1.
    assert_eq!(families.mean()?, sample(0.625));
    let mut reversed = Families::default();
    for (family, mut cases) in rows.into_iter().rev() {
        cases.reverse();
        reversed.record(family, &cases)?;
    }
    assert_eq!(reversed.mean()?, families.mean()?);
    Ok(())
}

#[test]
fn objective_rejects_nonfinite_components() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut loss = sample(0.5);
        loss.nll = bad;
        let mut gradient = sample(0.5);
        gradient.gradient[1] = bad;
        let mut curvature = sample(0.5);
        curvature.hessian[1][0] = bad;
        for invalid in [loss, gradient, curvature] {
            assert!(
                Families::default()
                    .record(7, &[sample(0.5), invalid])
                    .is_err()
            );
        }
    }
}

#[test]
fn objective_hessian_matches_both_gradient_derivatives_for_every_target() -> Result<()> {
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
    assert!(observation(&p, 3).is_err());
    for target in 0..3 {
        let stats = observation(&p, target)?;
        assert_eq!((stats.nll, stats.gradient), p.loss(target)?);
        let hessian = stats.hessian;
        assert!((hessian[0][1] - hessian[1][0]).abs() < 1e-14);
        assert!(hessian[0][1] < 0.0);
        for j in 0..2 {
            let derivative = |delta| -> Result<[f64; 2]> {
                let mut w = weights;
                w[j] += delta;
                Ok(project(&input, 3, w)?.loss(target)?.1)
            };
            let h = 1e-5;
            let plus = derivative(h)?;
            let minus = derivative(-h)?;
            for i in 0..2 {
                let approx = (plus[i] - minus[i]) / (2.0 * h);
                assert!((approx - hessian[i][j]).abs() < 1e-9);
            }
        }
    }
    Ok(())
}

#[test]
fn objective_masked_or_tied_axis_and_saturation() -> Result<()> {
    for outgoing in [
        Axis {
            known: 0,
            unknown: 2,
            hits: None,
        },
        Axis {
            known: 2,
            unknown: 0,
            hits: Some(vec![1, 1]),
        },
    ] {
        let input = Features {
            outgoing,
            incoming: Axis {
                known: 2,
                unknown: 0,
                hits: Some(vec![2, 0]),
            },
            excluded: 0,
        };
        let tied = observation(&project(&input, 2, [10.0, 0.0])?, 1)?;
        assert_eq!(tied.gradient, [0.0, 0.5]);
        assert_eq!(tied.hessian, [[0.0, 0.0], [0.0, 0.25]]);
        let saturated = observation(&project(&input, 2, [10.0, 1000.0])?, 1)?;
        assert_eq!(saturated.nll, 1000.0);
        assert_eq!(saturated.gradient, [0.0, 1.0]);
        assert_eq!(saturated.hessian, [[0.0; 2]; 2]);
    }
    Ok(())
}
