//! `cards/battles/mv_4/invasion_of_vryn.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

#[test]
fn it_draws_three_and_discards_one() {
    let card = index::INVASION_OF_VRYN;
    let mut e = kit::game_now(SEED, &[], &[], &[card], &[]);
    let id = in_hand(&e, P0, card).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
    cast_with_floating(&mut e, P0, card);
    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards { .. } | Pending::DiscardChoice { .. }
        )
    });
    let hand = e.state().zones.list(ZoneLocation::Hand(P0)).clone();
    assert_eq!(hand.len(), 3);
    e.apply(
        P0,
        PlayerAction::ChooseObjects {
            objects: vec![hand[0]],
        },
    )
    .unwrap();
    kit::settle(&mut e);
    assert_eq!(counters_on(&e, id, CounterKind::Defense), 4);
    assert!(
        e.state()
            .object(id)
            .unwrap()
            .riders
            .contains(&baylee_engine::object::Rider::BattleProtector(P1))
    );
}
