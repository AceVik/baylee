//! Shah of Naar Isle, played: the echo costs you nothing and your opponent draws for it.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("31c978b4-06d7-4e9d-82da-bfa4ef16f470")
}

fn at_the_echo(pay: bool) -> Engine<RegistryLookup> {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 4)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    pass_until(&mut e, |e| {
        e.state().turn.active == P0
            && e.state().turn.step == Step::Upkeep
            && matches!(e.pending(), Pending::YesNo { .. })
    });
    kit::yes_no(&mut e, pay);
    e
}

#[test]
fn the_echo_paid_lets_the_opponent_draw_up_to_three() {
    let mut e = at_the_echo(true);
    let hands = [P0, P1].map(|p| kit::cards_in_hand(&e, p));
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseNumber { .. })
    });
    let Pending::ChooseNumber {
        player, min, max, ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((player, min, max), (P1, 0, 3));
    e.apply(P1, PlayerAction::ChooseNumber(2)).unwrap();
    kit::settle(&mut e);
    assert_eq!(
        [P0, P1].map(|p| kit::cards_in_hand(&e, p)),
        [hands[0], hands[1] + 2]
    );
    assert!(on_battlefield(&e, P0, card()).is_some());
}

#[test]
fn the_echo_refused_is_a_sacrifice_and_no_cards() {
    let mut e = at_the_echo(false);
    let hand = kit::cards_in_hand(&e, P1);
    kit::settle(&mut e);
    assert!(on_battlefield(&e, P0, card()).is_none());
    assert_eq!(kit::cards_in_hand(&e, P1), hand);
}
