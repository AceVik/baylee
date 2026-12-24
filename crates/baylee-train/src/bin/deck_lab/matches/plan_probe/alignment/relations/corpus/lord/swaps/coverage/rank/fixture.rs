//! Fixed synthetic inputs for cross-language checks. No target, score or outcome.
use super::{Axis, CardIndex, List, Result, compare, list};
use baylee_core::generated::index::{
    ELVISH_ARCHDRUID, FOREST, GENERAL_KUDRO_OF_DRANNITH as KUDRO, NORWOOD_RANGER as RANGER,
    SHADY_INFORMANT, TRAINED_JACKAL, VETERAN_ARMORSMITH, WOODLAND_DRUID,
};
use serde_json::{Value, json};

fn axis(row: &Axis) -> Value {
    // The mask distinguishes zero-filled missing inputs from measured counts.
    let [gained, lost, unchanged] = row.known.as_ref().map_or([0; 3], |counts| {
        [counts.gained, counts.lost, counts.unchanged]
    });
    json!({
        "known": row.known.is_some(),
        "gained": gained, "lost": lost, "unchanged": unchanged, "unknown": row.unknown,
    })
}

fn case(base: &List, slot: usize, first: CardIndex, second: CardIndex) -> Result<Value> {
    let row = compare(base, slot, first, second)?;
    Ok(json!({
        "outgoing": axis(&row.outgoing),
        "incoming": axis(&row.incoming),
        "excluded": row.excluded,
    }))
}

#[test]
fn rank_input_fixture_matches_rust_comparisons() -> Result<()> {
    let duplicates = list(&[
        TRAINED_JACKAL,
        ELVISH_ARCHDRUID,
        WOODLAND_DRUID,
        WOODLAND_DRUID,
        FOREST,
    ]);
    let both = list(&[ELVISH_ARCHDRUID, KUDRO, TRAINED_JACKAL]);
    let partial = list(&[TRAINED_JACKAL, VETERAN_ARMORSMITH, ELVISH_ARCHDRUID]);
    let one_sided = list(&[TRAINED_JACKAL, VETERAN_ARMORSMITH]);
    let empty = list(&[RANGER, FOREST]);
    let actual = json!({
        "schema": "deck_plan_subtype_rank_v1",
        "cases": {
            "ranger_kudro": case(&duplicates, 0, RANGER, KUDRO)?,
            "kudro_ranger": case(&duplicates, 0, KUDRO, RANGER)?,
            "opposing": case(&both, 2, RANGER, WOODLAND_DRUID)?,
            "tie": case(&partial, 0, RANGER, RANGER)?,
            "one_sided": case(&one_sided, 0, RANGER, KUDRO)?,
            "masked": case(&partial, 0, SHADY_INFORMANT, KUDRO)?,
            "no_partner": case(&empty, 0, RANGER, KUDRO)?,
        },
    });
    let expected: Value = serde_json::from_str(include_str!("fixture.json"))?;
    assert_eq!(actual, expected);
    Ok(())
}
