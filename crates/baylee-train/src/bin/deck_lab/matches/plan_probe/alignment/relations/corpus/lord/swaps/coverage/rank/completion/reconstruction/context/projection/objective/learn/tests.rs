use super::super::super::super::super::super::tests::row;
use super::{Partition, Result, prepare};
use baylee_core::generated::index::{
    ELVISH_ARCHDRUID as A, ELVISH_MYSTIC as M, FOREST, NORWOOD_RANGER as R, WOODLAND_DRUID as D,
};

fn synthetic() -> Partition {
    Partition {
        learn: vec![
            row(1, &[R, A, A], &[]),
            row(1, &[A, R, A, FOREST], &[]),
            row(2, &[A, A, D], &[]),
            // Both names are attested here, but neither can replace the
            // other in this registration. The final list has no creature.
            row(3, &[R, D], &[]),
            row(4, &[FOREST], &[]),
        ],
        diagnose: vec![row(5, &[R, A, A], &[]), row(6, &[M], &[])],
    }
}

#[test]
fn learn_shares_the_menu_and_weights_families_instead_of_registrations() -> Result<()> {
    let training = prepare(&synthetic())?.training;
    assert_eq!(training.lists.len(), 3);
    let ranger = usize::from(D < R);
    let mut expected = vec![[0.0, 0.0]; 2];
    expected[ranger] = [0.0, 1.0];
    let mut families = Vec::new();
    for list in &training.lists {
        families.push(list.family);
        assert_eq!(list.cases.len(), 1);
        let case = &list.cases[0];
        assert_eq!(case.rows, expected);
        assert_eq!(
            case.target,
            if list.family == 1 { ranger } else { 1 - ranger }
        );
    }
    families.sort_unstable();
    assert_eq!(families, [1, 1, 2]);
    // Two Ranger lists balance one Druid list under equal family weight.
    let stats = training.objective([0.0; 2])?;
    assert_eq!(stats.nll, 2_f64.ln());
    assert_eq!(stats.gradient, [0.0; 2]);
    assert_eq!(stats.hessian, [[0.0, 0.0], [0.0, 0.25]]);
    let shifted = training.objective([3.0, 3_f64.ln()])?;
    assert!((shifted.gradient[1] - 0.25).abs() < 1e-12);
    assert!((shifted.hessian[1][1] - 0.1875).abs() < 1e-12);
    Ok(())
}

#[test]
fn learn_never_imports_diagnosis_cases_or_donors() -> Result<()> {
    let mut split = synthetic();
    let before = prepare(&split)?.training;
    // Mystic would add a third option and unlock both slots of family 3.
    // The independently supported diagnosis slots also change targets.
    split.diagnose = vec![row(5, &[D, A, A], &[]), row(6, &[D], &[])];
    let after = prepare(&split)?.training;
    assert_eq!(before.lists.len(), 3);
    assert_eq!(after.lists.len(), 3);
    for (a, b) in before.lists.iter().zip(&after.lists) {
        assert_eq!(a.family, b.family);
        assert_eq!(a.cases.len(), b.cases.len());
        for (x, y) in a.cases.iter().zip(&b.cases) {
            assert_eq!(x.rows, y.rows);
            assert_eq!(x.target, y.target);
        }
    }
    for weights in [[0.0; 2], [-1.0, 2.0]] {
        assert_eq!(before.objective(weights)?, after.objective(weights)?);
    }
    Ok(())
}

#[test]
fn learn_rejects_diagnosis_overlap_even_for_an_uncovered_family() {
    let mut split = synthetic();
    split.diagnose.push(row(4, &[M], &[]));
    assert!(prepare(&split).is_err());
}

#[test]
fn learn_fit_stays_at_zero_for_balanced_families() -> Result<()> {
    let fit = prepare(&synthetic())?.training.fit()?;
    assert_eq!(fit.iterations, 0);
    assert_eq!(fit.weights, [0.0; 2]);
    assert_eq!(fit.objective.gradient, [0.0; 2]);
    assert_eq!(fit.objective.nll, 2_f64.ln());
    Ok(())
}

#[test]
fn learn_fit_uses_only_the_informative_direction_and_ignores_diagnosis() -> Result<()> {
    let mut split = synthetic();
    // Two independent families now choose Ranger and one chooses Druid.
    split.learn[1].0.family = 7;
    let fit = prepare(&split)?.training.fit()?;
    assert!((1..=24).contains(&fit.iterations));
    let [outgoing, incoming] = fit.weights;
    assert_eq!(outgoing, 0.0);
    assert!(incoming > 0.0 && incoming < 2_f64.ln());
    let probability = 1.0 / (1.0 + (-incoming).exp());
    assert!((probability - 2.0 / 3.0 + 1e-4 * incoming).abs() <= 1e-9);
    assert!(fit.objective.gradient.iter().all(|v| v.abs() <= 1e-9));
    assert!(fit.objective.nll < 2_f64.ln());

    split.diagnose = vec![row(5, &[D, A, A], &[]), row(6, &[D, A], &[])];
    let changed = prepare(&split)?.training.fit()?;
    assert_eq!(changed.weights, fit.weights);
    assert_eq!(changed.iterations, fit.iterations);
    assert_eq!(changed.objective, fit.objective);
    Ok(())
}

#[test]
fn learn_fit_requires_covered_training_cases() {
    let empty = super::Training { lists: Vec::new() };
    assert!(empty.fit().is_err());
}
