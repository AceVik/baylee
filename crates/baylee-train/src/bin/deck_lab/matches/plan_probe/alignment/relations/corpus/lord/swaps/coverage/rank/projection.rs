//! Exact integer reference for the seven synthetic edit comparisons.
use super::{Axis, Result, fixture};
use serde_json::{Value, json};

type Rows = [[i64; 3]; 2];
const ZERO: Rows = [[0; 3]; 2];
const WEIGHTS: Rows = [[2, 3, 5], [7, 11, 13]];

fn counts(axis: &Axis) -> Result<[i64; 3]> {
    let Some(known) = &axis.known else {
        return Ok([0; 3]);
    };
    Ok([
        i64::try_from(known.gained)?,
        i64::try_from(known.lost)?,
        i64::try_from(known.unchanged)?,
    ])
}

fn basis([gained, lost, unchanged]: [i64; 3]) -> [i64; 3] {
    let d = gained - lost;
    [d, d * (gained + lost), d * unchanged]
}

// Evaluate the expanded polynomial independently of the gradient basis.
fn evaluate(inputs: Rows, weights: Rows) -> [i64; 2] {
    std::array::from_fn(|axis| {
        let [gain, loss, same] = inputs[axis];
        let [linear, changed, unchanged] = weights[axis];
        linear * (gain - loss)
            + changed * (gain * gain - loss * loss)
            + unchanged * (gain * same - loss * same)
    })
}

fn check_derivatives(key: &str, inputs: Rows, weights: Rows, gradients: Rows) {
    // The response is linear in each weight. With unit steps the numerator
    // is exactly twice the derivative, including every off-axis zero.
    for (axis, row) in gradients.iter().enumerate() {
        for (column, &slope) in row.iter().enumerate() {
            let mut plus = weights;
            let mut minus = weights;
            plus[axis][column] += 1;
            minus[axis][column] -= 1;
            let high = evaluate(inputs, plus);
            let low = evaluate(inputs, minus);
            let mut expected = [0; 2];
            expected[axis] = 2 * slope;
            let actual = [high[0] - low[0], high[1] - low[1]];
            assert_eq!(actual, expected, "{key} weight [{axis},{column}]");
        }
    }
}

#[test]
fn rank_input_projection_matches_exact_outputs_and_derivatives() -> Result<()> {
    let mut rows = serde_json::Map::new();
    for (key, input) in fixture::cases()? {
        let inputs = [counts(&input.outgoing)?, counts(&input.incoming)?];
        let gradients = inputs.map(basis);
        for weights in [ZERO, WEIGHTS] {
            check_derivatives(key, inputs, weights, gradients);
        }
        let zero = evaluate(inputs, ZERO);
        assert_eq!(zero, [0; 2], "{key}");
        let output = evaluate(inputs, WEIGHTS);
        let value = json!({"zero": zero, "output": output, "gradients": gradients});
        assert!(rows.insert(key.into(), value).is_none());
    }
    let actual = json!({
        "schema": "deck_plan_subtype_projection_v1",
        "weights": WEIGHTS,
        "cases": rows,
    });
    let expected: Value = serde_json::from_str(include_str!("projection.json"))?;
    assert_eq!(actual, expected);
    Ok(())
}
