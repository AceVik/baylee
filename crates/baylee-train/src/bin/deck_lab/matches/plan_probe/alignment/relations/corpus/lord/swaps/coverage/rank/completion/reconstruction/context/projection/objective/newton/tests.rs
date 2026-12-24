use super::{Result, Stats, optimize};

#[test]
fn newton_fits_a_synthetic_menu_without_moving_the_masked_axis() -> Result<()> {
    use super::super::{Families, Projection, observation};
    let fit = optimize(|[_, w]| {
        let p = Projection {
            rows: vec![[0.0, 1.0], [0.0, 0.0]],
            logits: vec![w, 0.0],
        };
        let mut families = Families::default();
        let first = observation(&p, 0)?;
        families.record(1, &[first, first, first, observation(&p, 1)?])?;
        families.mean()
    })?;
    assert_eq!(fit.weights[0], 0.0);
    let w = fit.weights[1];
    assert!(w > 1.0 && w < 3.0_f64.ln());
    assert!((1.0 / (1.0 + (-w).exp()) - 0.75 + 0.0001 * w).abs() <= 1e-9);
    assert!(fit.objective.nll < 2.0_f64.ln());
    Ok(())
}

#[test]
fn newton_solves_coupled_quadratic_with_regularization() -> Result<()> {
    // (H + 0.0001 I) [1, -1] = [1.0001, -2.0001].
    let fit = optimize(|[x, y]| {
        Ok(Stats {
            nll: 5.0 + x * x + x * y + 1.5 * y * y - 1.0001 * x + 2.0001 * y,
            gradient: [2.0 * x + y - 1.0001, x + 3.0 * y + 2.0001],
            hessian: [[2.0, 1.0], [1.0, 3.0]],
        })
    })?;
    assert_eq!(fit.iterations, 1);
    assert!((fit.weights[0] - 1.0).abs() < 1e-12);
    assert!((fit.weights[1] + 1.0).abs() < 1e-12);
    assert!((fit.objective.nll - 3.4999).abs() < 1e-12);
    assert!(fit.objective.gradient.iter().all(|v| v.abs() <= 1e-9));
    assert_eq!(fit.objective.hessian, [[2.0001, 1.0], [1.0, 3.0001]]);
    Ok(())
}

#[test]
fn newton_stops_at_zero_for_flat_data() -> Result<()> {
    let fit = optimize(|w| {
        assert_eq!(w, [0.0; 2]);
        Ok(Stats {
            nll: 2_f64.ln(),
            ..Stats::default()
        })
    })?;
    assert_eq!(fit.iterations, 0);
    assert_eq!(fit.weights, [0.0; 2]);
    assert_eq!(fit.objective.nll, 2_f64.ln());
    Ok(())
}

#[test]
fn newton_rejects_bad_curvature_nonfinite_inputs_and_no_decrease() {
    let fixed = Stats {
        nll: 1.0,
        gradient: [1.0, 0.0],
        hessian: [[1.0, 0.0], [0.0, 1.0]],
    };
    for stats in [
        fixed, // Inconsistent derivatives: no trial step reduces this loss.
        Stats {
            hessian: [[1.0, 2.0], [2.0, 1.0]],
            ..fixed
        },
        Stats {
            nll: f64::NAN,
            ..fixed
        },
        Stats {
            gradient: [0.0, f64::INFINITY],
            ..fixed
        },
        Stats {
            hessian: [[1.0, 0.0], [0.0, f64::NAN]],
            ..fixed
        },
    ] {
        assert!(optimize(|_| Ok(stats)).is_err());
    }
}
