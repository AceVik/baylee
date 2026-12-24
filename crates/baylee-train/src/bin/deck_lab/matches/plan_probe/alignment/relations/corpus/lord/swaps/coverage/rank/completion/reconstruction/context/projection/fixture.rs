//! Frozen synthetic cases for the independent CPU `PyTorch` check.
use super::{super::Axis, Features, Result, ensure, project};
use serde_json::{Value, json};

fn axis(known: usize, unknown: usize, hits: &[usize]) -> Axis {
    Axis {
        known,
        unknown,
        hits: (known != 0).then(|| hits.to_vec()),
    }
}

fn counts(a: &Axis) -> Value {
    let mut v = json!({"known": a.known, "unknown": a.unknown});
    if let Some(hits) = &a.hits {
        v["hits"] = json!(hits);
    }
    v
}

fn fixture() -> Result<Value> {
    let mut cases = Vec::new();
    for (name, options, outgoing, incoming, weights) in [
        (
            "copies",
            2,
            axis(3, 0, &[0, 0]),
            axis(3, 0, &[2, 1]),
            [2.0, 3.0],
        ),
        (
            "reversed",
            2,
            axis(3, 0, &[2, 1]),
            axis(3, 0, &[0, 0]),
            [2.0, 3.0],
        ),
        (
            "partial_tie",
            3,
            axis(4, 2, &[0, 1, 4]),
            axis(4, 2, &[2, 4, 0]),
            [2.0, -1.0],
        ),
        (
            "different_masks",
            4,
            axis(1, 3, &[1, 0, 1, 0]),
            axis(3, 1, &[1, 2, 1, 3]),
            [-1.0, 2.0],
        ),
        (
            "outgoing_only",
            3,
            axis(2, 1, &[2, 1, 0]),
            axis(0, 3, &[]),
            [2.0, 7.0],
        ),
        (
            "incoming_only",
            2,
            axis(0, 2, &[]),
            axis(2, 0, &[2, 0]),
            [5.0, 1000.0],
        ),
        (
            "all_masked",
            4,
            axis(0, 3, &[]),
            axis(0, 3, &[]),
            [3.0, 5.0],
        ),
        (
            "tied_positive",
            3,
            axis(2, 0, &[1, 1, 1]),
            axis(2, 0, &[2, 2, 2]),
            [-3.0, 7.0],
        ),
    ] {
        let input = Features {
            outgoing,
            incoming,
            excluded: 0,
        };
        let mut expected = Vec::new();
        for w in [[0.0; 2], weights] {
            let p = project(&input, options, w)?;
            let mut losses = Vec::new();
            for index in 0..options {
                let (nll, gradient) = p.loss(index)?;
                losses.push(json!({"nll":nll,"gradient":gradient}));
            }
            expected.push(json!({"logits":p.logits,"losses":losses}));
        }
        cases.push(
            json!({"name":name,"options":options,"outgoing":counts(&input.outgoing),
            "incoming":counts(&input.incoming),"weights":weights,"expected":expected}),
        );
    }
    Ok(json!({"schema":"deck_context_v1","cases":cases}))
}

// Transcendental functions may differ by a few ulps between CPU libraries.
// Check all exact zeros, including derivatives along a masked axis.
pub(in super::super::super) fn compare(actual: &Value, expected: &Value) -> Result<()> {
    match (actual, expected) {
        (Value::Array(a), Value::Array(b)) => {
            ensure!(a.len() == b.len());
            for (x, y) in a.iter().zip(b) {
                compare(x, y)?;
            }
        }
        (Value::Object(a), Value::Object(b)) => {
            ensure!(a.len() == b.len());
            for (k, v) in a {
                compare(v, b.get(k).ok_or_else(|| anyhow::anyhow!("missing {k}"))?)?;
            }
        }
        (Value::Number(a), Value::Number(b)) if a.is_f64() => {
            let x = a.as_f64().unwrap();
            let y = b.as_f64().unwrap();
            if x == 0.0 || y == 0.0 {
                ensure!(x == 0.0 && y == 0.0);
            } else {
                ensure!((x - y).abs() <= 1e-12 + 1e-12 * y.abs(), "{x} versus {y}");
            }
        }
        _ => ensure!(actual == expected),
    }
    Ok(())
}

#[test]
fn context_projection_fixture() -> Result<()> {
    let expected = serde_json::from_str(include_str!("fixture.json"))?;
    compare(&fixture()?, &expected)
}
