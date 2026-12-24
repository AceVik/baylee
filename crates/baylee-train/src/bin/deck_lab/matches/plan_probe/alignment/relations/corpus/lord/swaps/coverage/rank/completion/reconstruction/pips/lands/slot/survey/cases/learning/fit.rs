//! Separate zero starts on one immutable set of learning registrations.
use super::super::super::super::super::super::super::context::projection::copies::{
    Example, solve,
};
use super::super::super::super::projection::Model;
use super::super::frozen;
use super::{Result, ensure, prepare, uniform};

#[test]
#[ignore = "fit and reproduce both land models on the pinned learning side only"]
fn reproduce_land_training() -> Result<()> {
    let (lists, _) = prepare()?;
    let reference = uniform(&lists)?;
    for (name, model, expected, nll, objective) in [
        (
            "remaining",
            Model::Remaining,
            frozen::REMAINING,
            0.868_136_853_396_986_5,
            0.868_240_796_200_035_1,
        ),
        (
            "both",
            Model::Both,
            frozen::BOTH,
            0.825_628_350_516_793_7,
            0.825_687_101_377_402_1,
        ),
    ] {
        let mut data = Vec::with_capacity(lists.len());
        for list in &lists {
            let examples = list
                .cases
                .iter()
                .map(|case| Example {
                    rows: match model {
                        Model::Remaining => &case.remaining,
                        Model::Both => &case.both,
                    },
                    target: case.target,
                    copies: case.copies,
                })
                .collect();
            data.push((list.family, examples));
        }
        let first = solve(&data, reference)?;
        let second = solve(&data, reference)?;
        ensure!(
            first == second && first.weights.map(f64::to_bits) == second.weights.map(f64::to_bits)
        );
        ensure!(first.objective <= reference && first.gradient.iter().all(|v| v.abs() <= 1e-9));
        ensure!(
            first.iterations == 6
                && first
                    .weights
                    .iter()
                    .zip(expected)
                    .all(|(a, b)| (a - b).abs() < 1e-12)
                && (first.nll - nll).abs() < 1e-12
                && (first.objective - objective).abs() < 1e-12,
            "frozen {name} learning result changed"
        );
        if matches!(model, Model::Remaining) {
            ensure!(first.weights[1].to_bits() == 0);
        }
        println!("learn {name} uniform={reference:?} solution={first:?}");
    }
    Ok(())
}
