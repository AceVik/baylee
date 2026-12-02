#[allow(clippy::wildcard_imports)]
use super::*;

fn credit_voucher() -> CardIndex {
    card_index("8496a8f1-f505-403a-8007-c35aedb90e2d")
}

#[test]
fn credit_voucher_shuffles_chosen_hand_cards_and_draws_that_many() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[credit_voucher(), forest(), forest()])
        .hand(0, &[plains(), island(), mountain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let plains_id = in_hand(&engine, p0, plains()).unwrap();
    let island_id = in_hand(&engine, p0, island()).unwrap();
    let mountain_id = in_hand(&engine, p0, mountain()).unwrap();
    let lib_before = library_size(&engine, p0);

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, credit_voucher(), 0);
    assert!(in_graveyard(&engine, p0, credit_voucher()).is_some());

    let choice = pass_to_card_choice(&mut engine);
    let Pending::ChooseCards {
        player,
        min,
        options,
        ..
    } = choice
    else {
        unreachable!();
    };
    assert_eq!(player, p0);
    assert_eq!(min, 0, "any number includes zero");
    assert_eq!(options.len(), 3);

    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![plains_id, island_id],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().zones.list(ZoneLocation::Hand(p0)).len(), 3);
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Hand(p0))
            .contains(&mountain_id),
        "unchosen card stays in hand"
    );
    assert_eq!(library_size(&engine, p0), lib_before);
}

#[test]
fn credit_voucher_choosing_zero_cards_draws_zero() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[credit_voucher(), forest(), forest()])
        .hand(0, &[plains(), island()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let plains_id = in_hand(&engine, p0, plains()).unwrap();
    let island_id = in_hand(&engine, p0, island()).unwrap();
    let lib_before = library_size(&engine, p0);

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, credit_voucher(), 0);
    let _ = pass_to_card_choice(&mut engine);
    engine
        .apply(p0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).as_slice(),
        &[plains_id, island_id]
    );
    assert_eq!(library_size(&engine, p0), lib_before);
}
