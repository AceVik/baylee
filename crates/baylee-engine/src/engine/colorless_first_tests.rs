//! `HouseRules::colorless_pays_generic_first` as a game carries it: read
//! off the preset at setup, folded into the continuation hash only when on,
//! and left out of a preset written with it off. What it does to a payment
//! is `casting::tests::colorless_first`.

use super::synthetic::{SyntheticLookup, keep_mulligans, preset_both};
use super::*;
use baylee_core::preset::{GamePreset, HouseRules};

fn started(preset: &GamePreset) -> Engine<SyntheticLookup> {
    let mut engine = Engine::new(preset, SyntheticLookup::new(vec![])).unwrap();
    keep_mulligans(&mut engine);
    engine
}

/// A preset from before the field reads the rule as off and writes what it
/// did, so a record replays to the hashes it holds; the rule on changes the
/// continuation hash and nothing on the board.
#[test]
fn the_rule_rides_the_preset_and_moves_no_old_hash() {
    let plain = preset_both(19, &[], &[]);
    let mut table = plain.clone();
    table.house_rules.colorless_pays_generic_first = true;

    let written = serde_json::to_value(&plain.house_rules).unwrap();
    assert!(
        written.get("colorless_pays_generic_first").is_none(),
        "{written}"
    );
    let read: HouseRules = serde_json::from_value(written).unwrap();
    assert_eq!(read, plain.house_rules);
    let written = serde_json::to_value(&table.house_rules).unwrap();
    assert_eq!(written["colorless_pays_generic_first"], true);

    let (off, on) = (started(&plain), started(&table));
    assert!(!off.state().colorless_pays_generic_first);
    assert!(on.state().colorless_pays_generic_first);
    assert_eq!(
        on.state().snapshot_hash(),
        off.state().snapshot_hash(),
        "the board is identical; only the payments to come differ"
    );
    assert_ne!(on.snapshot_hash(), off.snapshot_hash());
}
