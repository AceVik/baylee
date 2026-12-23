//! Hedron Alignment: four copies in four zones, and a hand shown for it.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("7cdc9df9-ac6c-49c7-a521-921588696b17")
}
use baylee_engine::win::{GameResult, Victor};

/// P0 has the Alignment on the battlefield, one in hand, one in the graveyard
/// and, with `exiled`, one in exile; `reveal` is the answer at P0's upkeep.
/// Whether P0 won.
fn wins(exiled: bool, reveal: bool) -> bool {
    let mut e = kit::game_now(SEED, &[card()], &[], &[card(), card(), card()], &[]);
    kit::into_graveyard(&mut e, P0, card());
    if exiled {
        hand_to(&mut e, P0, card(), ZoneLocation::Exile(P0));
        e.refresh_offer();
    }
    assert!(in_hand(&e, P0, card()).is_some());
    assert_eq!(kit::until_asked(&mut e), P0);
    assert_eq!(e.state().turn.step, Step::Upkeep);
    kit::yes_no(&mut e, reveal);
    pass_until(&mut e, |e| {
        e.state().game_end.is_some() || e.state().turn.step == Step::Draw
    });
    match e.state().game_end {
        None => false,
        Some(GameResult { winner, .. }) => winner == Some(Victor::Player(P0)),
    }
}

#[test]
fn all_four_zones_and_the_hand_shown() {
    assert!(wins(true, true));
    assert!(!wins(false, true), "none in exile");
    assert!(!wins(true, false), "only if the hand is revealed");
}

/// What Disenchant cast by `seat` may be pointed at.
fn disenchant_offers(seat: PlayerId) -> Vec<ObjectId> {
    let hand = [index::DISENCHANT];
    let board = [card(), index::GLORIOUS_ANTHEM];
    let mut e = kit::game_now(SEED, &board, &[], &hand, &hand);
    if seat == P1 {
        reach_their_main_phase(&mut e, P1);
    }
    kit::float(&mut e, seat, &[(ManaColor::White, 2)]);
    cast_with_floating(&mut e, seat, index::DISENCHANT);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target is chosen: {:?}", e.pending())
    };
    let printed = |id: &ObjectId| e.state().object(*id).unwrap().card.unwrap().index;
    options
        .into_iter()
        .filter(|id| printed(id) == card())
        .collect()
}

#[test]
fn only_its_controller_can_target_it() {
    assert_eq!(disenchant_offers(P0).len(), 1);
    assert!(disenchant_offers(P1).is_empty(), "hexproof");
}
