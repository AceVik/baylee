//! Ashnod's Intervention — {B} — Instant
//! For a turn, death and exile both lead back to the hand.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("c1a7d108-8073-42a5-ade0-a0643d078268")
}

/// "Until end of turn, target creature gets +2/+0 and gains "When this creature
/// dies or is put into exile from the battlefield, return it to its owner's
/// hand."" Bolted or exiled, theirs goes back to them.
#[test]
fn a_dead_or_exiled_creature_returns_to_its_owners_hand() {
    let bears = index::GRIZZLY_BEARS;
    for (removal, color) in [
        (index::LIGHTNING_BOLT, ManaColor::Red),
        (index::SWORDS_TO_PLOWSHARES, ManaColor::White),
    ] {
        let hand = [card(), removal];
        let mut e = kit::game_now(SEED, &[], &[bears], &hand, &[]);
        let theirs = kit::obj(&e, P1, bears);
        kit::float(&mut e, P0, &[(ManaColor::Black, 1), (color, 1)]);
        kit::cast_at(&mut e, P0, card(), &[theirs], &[]);
        assert_eq!(pt(&e, theirs), (4, 2));
        kit::cast_at(&mut e, P0, removal, &[theirs], &[]);
        assert_eq!(on_battlefield(&e, P1, bears), None);
        assert_eq!(in_hand(&e, P1, bears), Some(theirs));
    }
}

/// "Until end of turn": the next turn it stays dead.
#[test]
fn the_ability_is_gone_with_the_turn() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[bears], &[], &[card()], &[]);
    let mine = kit::obj(&e, P0, bears);
    kit::float(&mut e, P0, &[(ManaColor::Black, 1)]);
    kit::cast_at(&mut e, P0, card(), &[mine], &[]);
    kit::next_main(&mut e, P1);
    assert_eq!(pt(&e, mine), (2, 2));
    kill(&mut e, mine);
    assert_eq!(kit::zone_of(&e, mine), Zone::Graveyard);
}
