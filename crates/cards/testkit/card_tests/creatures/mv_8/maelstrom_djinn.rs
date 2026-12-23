//! `cards/creatures/mv_8/maelstrom_djinn.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// Turned up, it has two time counters and vanishing: gone at the second
/// upkeep.
#[test]
fn turned_face_up_it_vanishes_after_two_upkeeps() {
    let card = index::MAELSTROM_DJINN;
    let mut e = kit::game_now(SEED, &[], &[], &[card], &[]);
    let id = in_hand(&e, P0, card).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Blue, 6)]);
    e.apply(P0, PlayerAction::CastSpell { card: id }).unwrap();
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    kit::settle(&mut e);
    assert_eq!(pt(&e, id), (2, 2));
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source: id,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    kit::settle(&mut e);
    assert_eq!(pt(&e, id), (5, 6));
    assert_eq!(counters_on(&e, id, CounterKind::Time), 2);
    kit::next_main(&mut e, P0);
    assert_eq!(counters_on(&e, id, CounterKind::Time), 1);
    kit::next_main(&mut e, P0);
    assert_eq!(kit::zone_of(&e, id), Zone::Graveyard);
}
