//! `cards/instants/promo_w2b/pact_of_the_titan.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn pact_of_the_titan() -> CardIndex {
    card_index("cf4959bf-92ae-4c9b-b631-724ce100cbb8")
}

#[test]
fn pact_of_the_titan_creates_four_four_giant_and_survives_when_upkeep_paid() {
    let mut engine = lk::game(
        SEED,
        &[mountain(), mountain(), mountain(), mountain(), mountain()],
        &[],
        &[pact_of_the_titan()],
        &[],
    );

    cast_with_floating(&mut engine, lk::P0, pact_of_the_titan());
    lk::settle(&mut engine);
    assert_eq!(tokens_of(&engine, lk::P0).len(), 1);
    let giant = tokens_of(&engine, lk::P0)[0];
    assert_eq!(pt(&engine, giant), (4, 4));
    let cast_turn = engine.state().turn.number;

    pass_until(&mut engine, |e| {
        e.state().turn.number > cast_turn
            && matches!(e.pending(), Pending::YesNo { .. })
    });
    assert_eq!(engine.state().turn.active, lk::P0);
    assert_eq!(engine.state().turn.step, Step::Upkeep);

    engine.apply(lk::P0, PlayerAction::YesNo(true)).unwrap();
    if engine.payment_window().is_some() {
        tap_all_mana(&mut engine, lk::P0);
        engine.apply(lk::P0, PlayerAction::PassPriority).unwrap();
    }
    pass_until(&mut engine, stack_is_empty);

    assert!(!engine.state().players[0].has_lost());
}

#[test]
fn pact_of_the_titan_declining_upkeep_payment_loses_the_game() {
    let mut engine = lk::game(SEED, &[], &[], &[pact_of_the_titan()], &[]);
    cast_with_floating(&mut engine, lk::P0, pact_of_the_titan());
    lk::settle(&mut engine);
    let cast_turn = engine.state().turn.number;

    pass_until(&mut engine, |e| {
        e.state().turn.number > cast_turn
            && matches!(e.pending(), Pending::YesNo { .. })
    });
    engine.apply(lk::P0, PlayerAction::YesNo(false)).unwrap();
    assert!(engine.state().players[0].has_lost());
}
