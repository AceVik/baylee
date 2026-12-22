use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

#[test]
fn loss_belongs_to_the_inserted_turn_even_if_another_turn_goes_first() {
    let card = card_index("8d0adc5c-3fdd-4e22-b783-5651f8e57b65");
    let walk = card_index("d0209d3f-3f7e-4fd5-bce5-10bce6f29c86");
    let mut e = kit::game_now(SEED, &[], &[], &[card, walk], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 2), (ManaColor::Blue, 2)]);
    cast_with_floating(&mut e, P0, card);
    kit::settle(&mut e);
    cast_with_floating(&mut e, P0, walk);
    kit::settle(&mut e);
    for turn in [2, 3] {
        pass_until(&mut e, |e| e.state().turn.number == turn);
        assert_eq!(e.state().turn.active, P0);
    }
    pass_until(&mut e, |e| {
        !stack_is_empty(e) || e.state().turn.active == P1
    });
    assert_eq!(e.state().turn.number, 3);
    assert!(matches!(e.pending(), Pending::Priority { .. }));
    pass_until(&mut e, |e| matches!(e.pending(), Pending::GameOver(_)));
    assert!(e.state().players[0].has_lost());
}

#[test]
fn skipping_the_extra_turn_discards_its_loss_trigger() {
    let card = card_index("8d0adc5c-3fdd-4e22-b783-5651f8e57b65");
    let mut e = kit::game_now(SEED, &[], &[], &[card], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    cast_with_floating(&mut e, P0, card);
    kit::settle(&mut e);
    e.dev_state_mut(P0).unwrap().players[0].turns_to_skip = 1;
    reach_their_main_phase(&mut e, P1);
    reach_their_main_phase(&mut e, P0);
    assert!(e.state().delayed.is_empty());
}
