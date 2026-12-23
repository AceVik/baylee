//! Redemptor Dreadnought, played: the warrior in the machine lends its power to every attack.

use super::*;
use baylee_card_testkit::card_tests::{legends_kit as kit, seats_kit as seats};
use baylee_core::generated::index;
use baylee_engine::choice::CastModeKind;
use kit::P0;

fn card() -> CardIndex {
    card_index("bcd48403-7c4b-4b57-8a28-4007b36fe4d7")
}

/// Cast with or without a Serra Angel card from the graveyard, and attacking
/// a turn later.
fn attacking(way: CastModeKind) -> (Engine<RegistryLookup>, ObjectId, ObjectId) {
    let mut e = kit::game_now(
        SEED,
        &[],
        &[],
        &[card(), index::DIVINATION, serra_angel()],
        &[],
    );
    let angel = kit::into_graveyard(&mut e, P0, serra_angel());
    kit::into_graveyard(&mut e, P0, index::DIVINATION);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 5)]);
    cast_with_floating(&mut e, P0, card());
    seats::cast_way(&mut e, way);
    if way == CastModeKind::OptionalCost {
        assert_eq!(kit::card_choice(&mut e).1, [angel], "a creature card");
        kit::choose(&mut e, &[angel]);
    }
    kit::settle(&mut e);
    let dreadnought = kit::obj(&e, P0, card());
    assert_eq!(pt(&e, dreadnought), (4, 4));
    assert!(keywords(&e, dreadnought).contains(KeywordSet::TRAMPLE));
    kit::next_main(&mut e, P0);
    kit::attack(&mut e, &[dreadnought]);
    (e, dreadnought, angel)
}

#[test]
fn the_exiled_cards_power_is_added_until_end_of_turn() {
    let (mut e, dreadnought, angel) = attacking(CastModeKind::OptionalCost);
    assert_eq!(kit::zone_of(&e, angel), Zone::Exile);
    kit::settle(&mut e);
    assert_eq!(pt(&e, dreadnought), (8, 8), "Serra Angel's 4");
    kit::next_main(&mut e, P0);
    assert_eq!(pt(&e, dreadnought), (4, 4));
}

#[test]
fn unpaid_it_attacks_as_it_is() {
    let (mut e, dreadnought, angel) = attacking(CastModeKind::Normal);
    assert_eq!(kit::zone_of(&e, angel), Zone::Graveyard);
    assert!(stack_is_empty(&e), "nothing is exiled with it: no trigger");
    kit::settle(&mut e);
    assert_eq!(pt(&e, dreadnought), (4, 4));
}
