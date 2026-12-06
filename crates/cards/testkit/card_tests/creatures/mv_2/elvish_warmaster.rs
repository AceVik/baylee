//! `cards/creatures/mv_2/elvish_warmaster.rs`, played (report 01a2374d).
//!
//! Elvish Warmaster: "Whenever one or more other Elves you control enter,
//! create a 1/1 green Elf Warrior creature token. This ability triggers only
//! once each turn."

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn elvish_warmaster() -> CardIndex {
    card_index("bda83ef4-e345-495d-878c-4da171f997ba")
}

fn count_on_battlefield(engine: &Engine<RegistryLookup>, seat: PlayerId, card: CardIndex) -> usize {
    engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .filter(|id| {
            engine
                .state()
                .object(**id)
                .is_some_and(|o| o.controller == seat && o.card.is_some_and(|c| c.index == card))
        })
        .count()
}

/// Two other Elves enter one at a time in one turn and the ability makes
/// exactly one token (it triggers once each turn); the next turn another Elf
/// entering makes one more.
#[test]
fn elvish_warmaster_makes_one_token_per_turn_however_many_elves_enter() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[elvish_warmaster(), forest(), forest()])
        .hand(0, &[llanowar_elves(), llanowar_elves(), llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);
    assert!(tokens_of(&engine, p0).is_empty(), "no token to begin with");

    // Both Forests float {G}{G}; each Elf is cast off one of them and
    // resolved before the next one is cast.
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, llanowar_elves());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        tokens_of(&engine, p0).len(),
        1,
        "the first other Elf entering makes a token"
    );
    cast_with_floating(&mut engine, p0, llanowar_elves());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        count_on_battlefield(&engine, p0, llanowar_elves()),
        2,
        "both Elves entered"
    );
    let tokens = tokens_of(&engine, p0);
    assert_eq!(
        tokens.len(),
        1,
        "the second Elf of the same turn makes no second token"
    );
    assert_eq!(pt(&engine, tokens[0]), (1, 1), "a 1/1 Elf Warrior");

    // Next turn of p0's: the once-per-turn limit has reset.
    reach_their_main_phase(&mut engine, p1);
    reach_their_main_phase(&mut engine, p0);
    cast_from_hand(&mut engine, p0, llanowar_elves());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        tokens_of(&engine, p0).len(),
        2,
        "another Elf on a later turn makes one more token"
    );
}
