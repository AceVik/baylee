use super::{parse, parse_bound};
use crate::authored::{opening, read};
use anyhow::Result;
use baylee_core::preset::{BattlefieldSlot, ScenarioStartStep};
use baylee_train_ops::files::hex;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

fn scenario() -> Value {
    json!({
        "format": "sol_scenario_v1",
        "start_step": "first_main",
        "position": {
            "name": "slots", "life": [19, 17], "hand": ["Island"],
            "board": [["Grizzly Bears", "Grizzly Bears", "Forest"], ["Grizzly Bears"]],
            "library": ["Forest", "Plains"], "max_turns": 2
        },
        "starting_tapped": [],
        "starting_summoning_sick": []
    })
}

#[test]
fn empty_flags_preserve_legacy_presets_but_readers_stay_separate() -> Result<()> {
    let file = tempfile::NamedTempFile::new()?;
    let mut input = scenario();
    let position = serde_json::to_vec(&input["position"])?;
    assert!(parse(&position).is_err());
    std::fs::write(file.path(), position)?;
    assert_eq!(
        parse(&serde_json::to_vec(&input)?)?.preset(),
        &read(file.path())?.1
    );
    for step in [ScenarioStartStep::FirstMain, ScenarioStartStep::CombatBegin] {
        input["start_step"] = json!(step);
        let mut pinned = input["position"].clone();
        pinned["start_step"] = json!(step);
        let pinned = serde_json::to_vec(&pinned)?;
        let bytes = serde_json::to_vec(&input)?;
        let prepared = parse(&bytes)?;
        assert_eq!(prepared.name(), "slots");
        assert_eq!(prepared.preset(), &opening(&pinned, step)?.1);
        assert_eq!(prepared.identity().start_step, step);
        assert!(parse(&pinned).is_err());
        assert!(opening(&bytes, step).is_err());
        std::fs::write(file.path(), bytes)?;
        assert!(read(file.path()).is_err());
    }
    Ok(())
}

#[test]
fn flags_address_individual_copies_and_identity_binds_source_and_preset() -> Result<()> {
    let mut input = scenario();
    let mut expected = parse(&serde_json::to_vec(&input)?)?.preset().clone();
    let second = BattlefieldSlot {
        seat: 0,
        permanent: 1,
    };
    let land = BattlefieldSlot {
        seat: 0,
        permanent: 2,
    };
    let opponent = BattlefieldSlot {
        seat: 1,
        permanent: 0,
    };
    input["starting_tapped"] = json!([second, land]);
    input["starting_summoning_sick"] = json!([second, opponent]);
    let setup = expected.house_rules.scenario.as_mut().unwrap();
    setup.starting_tapped = vec![second, land];
    setup.starting_summoning_sick = vec![second, opponent];

    let bytes = format!("{input:#}\n");
    let prepared = parse(bytes.as_bytes())?;
    assert_eq!(prepared.preset(), &expected);
    let identity = prepared.identity();
    assert_eq!(identity.format, "sol_scenario_v1");
    assert_eq!(
        identity.position_sha256,
        hex(&Sha256::digest(bytes.as_bytes()))
    );
    assert_eq!(
        identity.preset_sha256,
        hex(&Sha256::digest(serde_json::to_vec(&expected)?))
    );
    Ok(())
}

#[test]
fn requires_all_fields_and_rejects_positional_objects_or_unsupported_setup() {
    let input = scenario();
    for key in input.as_object().unwrap().keys() {
        let mut incomplete = input.clone();
        incomplete.as_object_mut().unwrap().remove(key);
        assert!(parse(incomplete.to_string().as_bytes()).is_err(), "{key}");
    }
    let position = &input["position"];
    let array = json!(["sol_scenario_v1", "first_main", position, [], []]);
    assert!(parse(array.to_string().as_bytes()).is_err());
    for (field, value) in [
        ("format", json!("sol_scenario_v2")),
        ("start_step", json!("upkeep")),
        ("start_step", json!({"first_main": null})),
        ("prefix", json!([])),
        ("starting_mana", json!([1, 0])),
        ("starting_graveyards", json!([])),
        (
            "position",
            json!(["slots", [19, 17], [], [[], []], ["Forest", "Plains"], 2]),
        ),
    ] {
        let mut invalid = input.clone();
        invalid[field] = value;
        assert!(parse(invalid.to_string().as_bytes()).is_err(), "{invalid}");
    }
    let mut invalid = input;
    invalid["position"]["start_step"] = json!("first_main");
    assert!(parse(invalid.to_string().as_bytes()).is_err());
}

#[test]
fn rejects_duplicate_keys_before_json_can_collapse_them() {
    let mut input = scenario();
    input["starting_tapped"] = json!([{"seat":0, "permanent":1}]);
    let raw = input.to_string();
    for pair in [
        r#""format":"sol_scenario_v1""#,
        r#""name":"slots""#,
        r#""seat":0"#,
    ] {
        let duplicate = raw.replacen(pair, &format!("{pair},{pair}"), 1);
        assert!(parse(duplicate.as_bytes()).is_err(), "{duplicate}");
    }
}

#[test]
fn each_flag_requires_strictly_increasing_in_bounds_slots() {
    let first = json!({"seat":0, "permanent":0});
    let second = json!({"seat":0, "permanent":1});
    let opponent = json!({"seat":1, "permanent":0});
    for field in ["starting_tapped", "starting_summoning_sick"] {
        let mut input = scenario();
        for slots in [
            json!([first, first]),
            json!([second, first]),
            json!([opponent, second]),
            json!([{"seat":2, "permanent":0}]),
            json!([{"seat":1, "permanent":1}]),
            json!([{"seat":0, "permanent":-1}]),
            json!([{"seat":0, "permanent":0, "extra":false}]),
            json!([[0, 0]]),
        ] {
            input[field] = slots;
            assert!(parse(input.to_string().as_bytes()).is_err(), "{input}");
        }
    }
}

#[test]
fn pinned_identity_checks_each_field_and_exact_source_bytes() -> Result<()> {
    let input = scenario();
    let bytes = serde_json::to_vec(&input)?;
    let prepared = parse(&bytes)?;
    let binding = serde_json::to_vec(prepared.identity())?;
    assert_eq!(parse_bound(&bytes, &binding)?.preset(), prepared.preset());
    assert!(parse_bound(&serde_json::to_vec_pretty(&input)?, &binding).is_err());
    for (field, value) in [
        ("format", "sol_scenario_v2"),
        ("start_step", "combat_begin"),
        ("position_sha256", &prepared.identity().preset_sha256),
        ("preset_sha256", &prepared.identity().position_sha256),
        ("prefix", "pass"),
    ] {
        let mut changed = serde_json::to_value(prepared.identity())?;
        changed[field] = json!(value);
        assert!(
            parse_bound(&bytes, &serde_json::to_vec(&changed)?).is_err(),
            "{field}"
        );
    }
    let duplicate = format!(
        r#"{{"format":"sol_scenario_v1",{}"#,
        &serde_json::to_string(prepared.identity())?[1..]
    );
    assert!(parse_bound(&bytes, duplicate.as_bytes()).is_err());
    Ok(())
}
