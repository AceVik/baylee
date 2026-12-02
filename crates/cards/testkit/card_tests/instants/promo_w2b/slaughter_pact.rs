//! `cards/instants/promo_w2b/slaughter_pact.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn slaughter_pact() -> CardIndex {
    card_index("67c4b1d5-757c-46cf-8bb1-9889d9ed1a1f")
}

#[test]
fn slaughter_pact_destroys_nonblack_creature_and_survives_when_upkeep_paid() {
    let mut engine = lk::game(
        SEED,
        &[swamp(), swamp(), swamp()],
        &[grizzly_bears(), scathe_zombies()],
        &[slaughter_pact()],
        &[],
    );
    let bears = lk::obj(&engine, lk::P1, grizzly_bears());
    let zombie = lk::obj(&engine, lk::P1, scathe_zombies());

    cast_with_floating(&mut engine, lk::P0, slaughter_pact());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected nonblack creature target choice");
    };
    assert!(options.contains(&bears));
    assert!(!options.contains(&zombie), "black creature excluded");
    lk::aim(&mut engine, &[bears], &[]);
    lk::settle(&mut engine);
    assert!(in_graveyard(&engine, lk::P1, grizzly_bears()).is_some());
    let cast_turn = engine.state().turn.number;

    pass_until(&mut engine, |e| {
        e.state().turn.number > cast_turn
            && matches!(e.pending(), Pending::YesNo { .. })
    });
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
fn slaughter_pact_declining_upkeep_payment_loses_the_game() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[grizzly_bears()],
        &[slaughter_pact()],
        &[],
    );
    let bears = lk::obj(&engine, lk::P1, grizzly_bears());

    lk::cast_at(&mut engine, lk::P0, slaughter_pact(), &[bears], &[]);
    let cast_turn = engine.state().turn.number;

    pass_until(&mut engine, |e| {
        e.state().turn.number > cast_turn
            && matches!(e.pending(), Pending::YesNo { .. })
    });
    engine.apply(lk::P0, PlayerAction::YesNo(false)).unwrap();
    assert!(engine.state().players[0].has_lost());
}
