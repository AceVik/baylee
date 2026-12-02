//! `crates/cards/sets/2003/src/lgn/caller_of_the_claw.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::color::{Color, ColorSet};
use baylee_core::generated::{index, subtypes};

fn caller_of_the_claw() -> CardIndex {
    card_index("ec79255f-4b4d-4a0a-89d8-c59ba640275b")
}

/// Caller of the Claw ({2}{G} 2/2 Elf, Flash):
/// "When this creature enters, create a 2/2 green Bear creature token for each
/// nontoken creature put into your graveyard from the battlefield this turn."
#[test]
fn caller_of_the_claw_counts_only_your_nontoken_creatures_that_died_this_turn() {
    let mut e = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::SAVANNAH_LIONS],
        &[index::HILL_GIANT],
        &[
            index::RAISE_THE_ALARM,
            index::WRATH_OF_GOD,
            caller_of_the_claw(),
        ],
        &[],
    );

    // Create two 1/1 Soldier tokens, then destroy all creatures with Wrath of God:
    // P0 loses 2 nontoken creatures + 2 tokens; P1 loses 1 nontoken creature.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 1), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut e, lk::P0, index::RAISE_THE_ALARM);
    lk::settle(&mut e);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 2), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e, lk::P0, index::WRATH_OF_GOD);
    lk::settle(&mut e);

    // Cast Caller of the Claw on the same turn -> exactly 2 Bear tokens (tokens & P1 ignored).
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e, lk::P0, caller_of_the_claw());
    lk::settle(&mut e);

    let caller = lk::obj(&e, lk::P0, caller_of_the_claw());
    assert!(keywords(&e, caller).contains(KeywordSet::FLASH));
    let bears: Vec<ObjectId> = e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|&id| {
            e.state()
                .object(id)
                .is_some_and(|o| o.controller == lk::P0 && o.card.is_none())
        })
        .collect();
    assert_eq!(
        bears.len(),
        2,
        "creates one Bear per nontoken creature put into your graveyard from battlefield"
    );
    for tok in bears {
        let chars = e.state().object(tok).unwrap().characteristics();
        assert_eq!((chars.power, chars.toughness), (Some(2), Some(2)));
        assert_eq!(chars.colors, ColorSet::of(Color::Green));
        assert!(chars.subtypes.contains(subtypes::creature::BEAR));
    }

    // Flash check: casting on opponent's turn with no deaths that turn makes 0 tokens.
    let mut e_flash = lk::game(SEED, &[], &[], &[caller_of_the_claw()], &[]);
    reach_their_main_phase(&mut e_flash, lk::P1);
    lk::pass_once(&mut e_flash);
    lk::float(
        &mut e_flash,
        lk::P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e_flash, lk::P0, caller_of_the_claw());
    lk::settle(&mut e_flash);
    assert!(on_battlefield(&e_flash, lk::P0, caller_of_the_claw()).is_some());
    assert_eq!(
        e_flash.state().zones.list(ZoneLocation::Battlefield).len(),
        1,
        "zero creatures died this turn so zero Bear tokens created"
    );
}
