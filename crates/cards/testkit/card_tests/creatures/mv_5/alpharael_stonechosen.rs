//! Alpharael: half of what is left, in a turn that lost something.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const ALPHARAEL: CardIndex = index::ALPHARAEL_STONECHOSEN;
const BEARS: CardIndex = index::GRIZZLY_BEARS;
const BOLT: CardIndex = index::LIGHTNING_BOLT;
const FOREST: CardIndex = index::FOREST;

/// Seat 1's life after Alpharael attacks at 15, once `victim` has left.
#[track_caller]
fn attacked_after_losing(victim: Option<CardIndex>) -> i32 {
    let mut e = kit::game_now(SEED, &[ALPHARAEL], &[BEARS, FOREST], &[], &[]);
    let state = e.dev_state_mut(P0).expect("the harness may set up");
    state.players[1].life = 15;
    e.refresh_offer();
    if let Some(card) = victim {
        let id = kit::obj(&e, P1, card);
        bury(&mut e, &[id]);
        e.refresh_offer();
    }
    let alpharael = kit::obj(&e, P0, ALPHARAEL);
    kit::attack(&mut e, &[alpharael]);
    kit::through_combat(&mut e);
    kit::life(&e, P1)
}

/// "If a nonland permanent left the battlefield this turn ..., defending
/// player loses half their life, rounded up": 8 of 15, then 3 damage.
#[test]
fn a_lost_permanent_costs_the_defender_half_their_life() {
    assert_eq!(attacked_after_losing(Some(BEARS)), 4);
    assert_eq!(attacked_after_losing(Some(FOREST)), 12, "a land is none");
    assert_eq!(attacked_after_losing(None), 12);
}

/// "Ward—Discard a card at random."
#[test]
fn a_random_card_is_the_price_of_touching_it() {
    for pays in [true, false] {
        let mut e = kit::game_now(SEED, &[ALPHARAEL], &[], &[], &[BOLT, BEARS]);
        let alpharael = kit::obj(&e, P0, ALPHARAEL);
        kit::to_step(&mut e, P1, Step::Upkeep);
        kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
        let hand = kit::cards_in_hand(&e, P1);
        e.apply(
            P1,
            PlayerAction::CastSpell {
                card: in_hand(&e, P1, BOLT).unwrap(),
            },
        )
        .unwrap();
        kit::aim(&mut e, &[alpharael], &[]);
        assert_eq!(kit::until_asked(&mut e), P1);
        kit::yes_no(&mut e, pays);
        pass_until(&mut e, stack_is_empty);
        assert_eq!(kit::cards_in_hand(&e, P1), hand - 1 - usize::from(pays));
        assert_eq!(kit::zone_of(&e, alpharael) == Zone::Graveyard, pays);
    }
}
