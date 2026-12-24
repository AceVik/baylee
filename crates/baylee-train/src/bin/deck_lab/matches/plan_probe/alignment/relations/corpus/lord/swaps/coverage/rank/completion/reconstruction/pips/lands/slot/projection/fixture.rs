//! Shared synthetic reference for CPU `PyTorch`. The menu is in offered
//! order and contains indices into WUBRG, never the missing answer.
use super::{BASICS, Main, Model, Result, Slot, rows, score};
use serde_json::{Value, json};

fn fixture() -> Result<Value> {
    let mut cases = Vec::new();
    for (name, basics, demand, menu) in [
        ("zeros", [0; 5], [0; 6], vec![1, 0]),
        (
            "excluded",
            [0, 1, 7, 3, 44],
            [6, 33, 22, 0, 9, 47],
            vec![3, 0],
        ),
        (
            "reversed",
            [0, 1, 7, 3, 44],
            [6, 33, 22, 0, 9, 47],
            vec![0, 3],
        ),
        (
            "tied_supply",
            [2, 8, 2, 7, 2],
            [5, 21, 0, 28, 2, 12],
            vec![2, 4, 0],
        ),
        (
            "mixed",
            [4, 0, 2, 7, 1],
            [0, 2, 4, 3, 9, 4],
            vec![3, 1, 0, 4, 2],
        ),
    ] {
        let slot = Slot {
            features: Main {
                basics,
                demand,
                ..Main::default()
            },
            menu: menu.iter().map(|&i| BASICS[i]).collect(),
        };
        for (use_demand, model) in [(false, Model::Remaining), (true, Model::Both)] {
            let input = rows(&slot, model)?;
            let mut expected = Vec::new();
            for weights in [[0.0; 2], [1.75, -0.5], [-1.0, 2.25]] {
                let p = score(&input, weights)?;
                let mut losses = Vec::new();
                for target in 0..menu.len() {
                    let (nll, gradient) = p.loss(target)?;
                    losses.push(json!({"nll":nll,"gradient":gradient}));
                }
                expected.push(json!({"weights":weights,"logits":p.logits,"losses":losses}));
            }
            cases.push(
                json!({"name":name,"basics":basics,"demand":demand,"menu":menu,
                 "use_demand":use_demand,"rows":input,"expected":expected}),
            );
        }
    }
    Ok(json!({"schema":"deck_land_v1","cases":cases}))
}

#[test]
fn land_projection_fixture() -> Result<()> {
    use super::super::super::super::super::context::projection::fixture::compare;
    let expected = serde_json::from_str(include_str!("fixture.json"))?;
    compare(&fixture()?, &expected)
}
