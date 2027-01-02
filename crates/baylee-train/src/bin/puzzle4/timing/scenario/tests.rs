//! Static file checks only. The observations and action bytes are placeholders.
use super::read_static;
use crate::Args;
use anyhow::Result;
use baylee_core::ids::ObjectId;
use baylee_engine::choice::PlayerAction;
use baylee_train::authored::scenario::parse;
use baylee_train_ops::files::sha256;
use clap::Parser;
use serde_json::{Value, json};
use std::path::Path;

fn write(root: &Path, file: &str, data: &Value) -> Result<()> {
    std::fs::write(root.join(file), serde_json::to_vec(data)?)?;
    Ok(())
}

fn fixture(root: &Path, duplicate: bool) -> Result<(Value, Value)> {
    let mut pairs = Vec::new();
    let mut pins = Vec::new();
    let pass = PlayerAction::PassPriority;
    let tap = PlayerAction::ActivateManaAbility {
        source: ObjectId::new(1, 0),
    };
    for (split, win, loss) in [("fit", &pass, &tap), ("dev", &tap, &pass)] {
        let mut document = json!({
            "format":"sol_scenario_v1", "start_step":"first_main",
            "position":{
                "name":split, "life":[20,20], "hand":[],
                "board":[["Forest","Forest"],[]], "library":["Island","Forest"], "max_turns":1
            },
            "starting_tapped":[], "starting_summoning_sick":[]
        });
        if split == "dev" && !duplicate {
            document["starting_tapped"] = json!([{"seat":0,"permanent":1}]);
        }
        let position = format!("{split}.json");
        let good = format!("{split}-win.json");
        let bad = format!("{split}-loss.json");
        write(root, &position, &document)?;
        write(root, &good, &json!([win]))?;
        write(root, &bad, &json!([loss]))?;
        let prepared = parse(&std::fs::read(root.join(&position))?)?;
        let id = prepared.identity();
        pairs.push(json!({"split":split, "position":position, "win":good, "loss":bad}));
        pins.push(json!({"format":id.format, "opening":{
            "split":split, "start_step":id.start_step, "position_sha256":id.position_sha256,
            "preset_sha256":id.preset_sha256, "view_sha256":"a".repeat(64),
            "pending_sha256":"b".repeat(64), "win_sha256":sha256(&root.join(good))?,
            "loss_sha256":sha256(&root.join(bad))?
        }}));
    }
    Ok((Value::Array(pairs), Value::Array(pins)))
}

#[test]
fn preflight_binds_order_phase_and_resolved_start() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let pairs = root.join("pairs");
    let pins = root.join("pins");
    let (manifest, bindings) = fixture(root, false)?;
    write(root, "pairs", &manifest)?;
    write(root, "pins", &bindings)?;
    assert_eq!(read_static(&pairs, &pins)?.len(), 2);

    write(root, "pins", &json!([bindings[1], bindings[0]]))?;
    assert!(read_static(&pairs, &pins).is_err());
    write(
        root,
        "pins",
        &json!([bindings[0]["opening"], bindings[1]["opening"]]),
    )?;
    assert!(read_static(&pairs, &pins).is_err());
    for (field, wrong) in [
        ("start_step", json!("combat_begin")),
        ("preset_sha256", json!("f".repeat(64))),
        ("position_sha256", json!("c".repeat(64))),
    ] {
        let mut changed = bindings.clone();
        changed[1]["opening"][field] = wrong;
        write(root, "pins", &changed)?;
        assert!(read_static(&pairs, &pins).is_err(), "{field}");
    }
    let (renamed, duplicate) = fixture(root, true)?;
    write(root, "pairs", &renamed)?;
    write(root, "pins", &duplicate)?;
    assert!(read_static(&pairs, &pins).is_err());
    Ok(())
}

#[test]
fn preflight_rejects_extra_losses_changed_witnesses_and_rebound_prefixes() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let (pairs, mut pins) = fixture(root, false)?;
    let rejected = || read_static(&root.join("pairs"), &root.join("pins")).is_err();
    write(root, "pins", &pins)?;
    let mut extra = pairs.clone();
    extra[1]["additional_losses"] = json!(["fit-loss.json"]);
    write(root, "pairs", &extra)?;
    assert!(rejected());
    write(root, "pairs", &pairs)?;
    let pass = PlayerAction::PassPriority;
    let tap = PlayerAction::ActivateManaAbility {
        source: ObjectId::new(1, 0),
    };
    write(root, "dev-win.json", &json!([tap, pass]))?;
    assert!(rejected());
    write(root, "dev-win.json", &json!([pass, tap]))?;
    write(root, "dev-loss.json", &json!([pass, pass]))?;
    pins[1]["opening"]["win_sha256"] = json!(sha256(&root.join("dev-win.json"))?);
    pins[1]["opening"]["loss_sha256"] = json!(sha256(&root.join("dev-loss.json"))?);
    write(root, "pins", &pins)?;
    assert!(rejected());
    Ok(())
}

#[test]
fn scenario_pins_require_choice_pairs_and_exclude_legacy_pins() {
    let args = [
        "puzzle4",
        "--model=net",
        "--out=new",
        "--scenario-bindings=pins",
    ];
    assert!(Args::try_parse_from(args).is_err());
    let choice = args.into_iter().chain(["--choice-pairs=pairs"]);
    assert!(Args::try_parse_from(choice.clone()).is_ok());
    assert!(Args::try_parse_from(choice.chain(["--opening-bindings=old"])).is_err());
}
