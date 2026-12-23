//! Reins of Power: two boards change hands at once, untapped and hasty, for a turn.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("96381388-1e82-411c-8290-1f3e909d3b5f")
}

/// "Untap all creatures you control and all creatures target opponent controls. You and that
/// opponent each gain control of all creatures the other controls until end of turn. Those
/// creatures gain haste until end of turn."
#[test]
fn the_creatures_change_sides_until_end_of_turn() {
    let mut e = kit::game_now(
        SEED,
        &[llanowar_elves()],
        &[gray_ogre(), swamp()],
        &[card()],
        &[],
    );
    let (elves, ogre) = (
        kit::obj(&e, P0, llanowar_elves()),
        kit::obj(&e, P1, gray_ogre()),
    );
    tap_all_mana(&mut e, P0);
    assert!(kit::tapped(&e, elves));
    kit::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
    kit::announce(&mut e, P0, card(), 0, 0, &[], &[P1]);
    kit::settle(&mut e);

    let controller = |e: &Engine<RegistryLookup>, id| e.state().object(id).unwrap().controller;
    assert_eq!((controller(&e, elves), controller(&e, ogre)), (P1, P0));
    assert!(!kit::tapped(&e, elves));
    for creature in [elves, ogre] {
        assert!(keywords(&e, creature).contains(KeywordSet::HASTE));
    }

    kit::to_step(&mut e, P1, Step::Upkeep);
    assert_eq!((controller(&e, elves), controller(&e, ogre)), (P0, P1));
}

/// Until rules revision 5 the card was a stub, and a game below 6 plays it as
/// one (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_plays_the_stub() {
    assert!(kit::silent_at(5, card()));
}
