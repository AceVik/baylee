//! Aspirant's Ascent: +1/+3, flying and toxic 1 until end of turn.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("ed9c488a-9d44-4d2d-bcf8-81352193b8c2")
}

#[test]
fn the_creature_flies_and_poisons_this_turn_only() {
    let hand = [card()];
    let theirs = [index::HILL_GIANT];
    let mut e = kit::game_now(SEED, &[index::GRIZZLY_BEARS], &theirs, &hand, &[]);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
    kit::cast_at(&mut e, P0, card(), &[bears], &[]);
    assert_eq!(pt(&e, bears), (3, 5));
    let offer = kit::attack(&mut e, &[bears]);
    assert!(!kit::may_block(&offer, giant, bears));
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 17);
    assert_eq!(e.state().players[1].poison, 1);
    kit::next_main(&mut e, P0);
    assert_eq!(pt(&e, bears), (2, 2));
    let offer = kit::attack(&mut e, &[bears]);
    assert!(kit::may_block(&offer, giant, bears));
    kit::block(&mut e, &[]);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 15);
    assert_eq!(e.state().players[1].poison, 1, "toxic ended with the turn");
}
