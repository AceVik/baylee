//! `webstrike_elite.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// The X paid for cycling is the mana value of what the trigger may destroy.
#[test]
fn cycling_for_two_reaches_mana_value_two() {
    let elite = card_index("48a1d55e-0b71-4724-ab2a-6d2c87e86b5b");
    let board = [index::SOL_RING, index::MIND_STONE];
    let mut e = lk::game_now(SEED, &[], &board, &[elite], &[]);
    let (ring, stone) = (
        lk::obj(&e, P1, index::SOL_RING),
        lk::obj(&e, P1, index::MIND_STONE),
    );
    lk::float(&mut e, P0, &[(ManaColor::Green, 4)]);
    let card = in_hand(&e, P0, elite).unwrap();
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source: card,
            ability_index: 0,
        },
    )
    .unwrap();
    e.apply(P0, PlayerAction::ChooseNumber(2)).unwrap();
    lk::go_on(&mut e);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target was expected, got {:?}", e.pending());
    };
    assert_eq!(options, [stone]);
    lk::aim(&mut e, &[stone], &[]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, stone), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, ring), Zone::Battlefield);
}
