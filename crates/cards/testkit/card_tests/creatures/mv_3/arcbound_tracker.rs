//! Arcbound Tracker, played: every spell of the turn after the first adds a counter.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::P0;

fn card() -> CardIndex {
    card_index("ff86f385-dc3e-4bfe-83e7-9229afab4aa9")
}

#[test]
fn each_spell_after_the_first_adds_a_counter() {
    let mut e = kit::game_now(SEED, &[], &[], &[card(), ornithopter(), ornithopter()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    cast_with_floating(&mut e, P0, card());
    kit::settle(&mut e);
    let tracker = kit::obj(&e, P0, card());
    assert_eq!(
        pt(&e, tracker),
        (2, 2),
        "modular 2, and the first spell adds nothing"
    );
    for grown in [3, 4] {
        cast_with_floating(&mut e, P0, ornithopter());
        kit::settle(&mut e);
        assert_eq!(pt(&e, tracker), (grown, grown));
    }
}

#[test]
fn the_first_spell_of_a_turn_adds_nothing() {
    let mut e = kit::game_now(SEED, &[], &[], &[card(), ornithopter()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    cast_with_floating(&mut e, P0, card());
    kit::settle(&mut e);
    let tracker = kit::obj(&e, P0, card());
    kit::next_main(&mut e, P0);
    cast_with_floating(&mut e, P0, ornithopter());
    kit::settle(&mut e);
    assert_eq!(pt(&e, tracker), (2, 2));
}
