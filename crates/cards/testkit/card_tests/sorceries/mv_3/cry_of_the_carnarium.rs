//! Cry of the Carnarium: what dies this turn is exiled, before and after it.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("1b9a5170-39c0-4cbf-a041-f3c15f1359ae")
}

/// "Exile all creature cards in all graveyards that were put there from the
/// battlefield this turn" reaches both graveyards, not a card that came from a
/// hand; and what the -2/-2 kills never reaches a graveyard.
#[test]
fn what_died_this_turn_is_exiled() {
    let (bears, elf, giant) = (index::GRIZZLY_BEARS, llanowar_elves(), index::HILL_GIANT);
    let mut e = kit::game_now(SEED, &[bears, elf], &[bears, giant], &[card(), elf], &[]);
    let discarded = kit::into_graveyard(&mut e, P0, elf);
    let dead = [kit::obj(&e, P0, elf), kit::obj(&e, P1, bears)];
    for id in dead {
        kill(&mut e, id);
        assert_eq!(kit::zone_of(&e, id), Zone::Graveyard);
    }
    let (mine, giant) = (kit::obj(&e, P0, bears), kit::obj(&e, P1, giant));
    kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    for id in [dead[0], dead[1], mine] {
        assert_eq!(kit::zone_of(&e, id), Zone::Exile);
    }
    assert_eq!(kit::zone_of(&e, discarded), Zone::Graveyard);
    assert_eq!(pt(&e, giant), (1, 1), "a 3/3 lives through it");

    // "If a creature would die this turn, exile it instead": the rest of the turn.
    kill(&mut e, giant);
    assert_eq!(kit::zone_of(&e, giant), Zone::Exile);
}

/// Both effects end with the turn.
#[test]
fn the_next_turn_creatures_die_again() {
    let giant = index::HILL_GIANT;
    let mut e = kit::game_now(SEED, &[], &[giant], &[card()], &[]);
    let giant = kit::obj(&e, P1, giant);
    kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    reach_their_main_phase(&mut e, P1);
    assert_eq!(pt(&e, giant), (3, 3));
    kill(&mut e, giant);
    assert_eq!(kit::zone_of(&e, giant), Zone::Graveyard);
}
