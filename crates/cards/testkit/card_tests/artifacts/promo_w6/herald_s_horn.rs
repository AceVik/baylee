//! Herald's Horn behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn herald_s_horn() -> CardIndex {
    card_index("c02c5547-b9c9-4b2d-9d12-e87bfba8f2d2")
}

fn venerable_knight() -> CardIndex {
    card_index("ef027846-be81-4959-a6b5-56bd01b1e68a")
}

#[test]
fn heralds_horn_discounts_chosen_type_and_peeks_on_upkeep() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[plains(), plains(), plains(), mountain(), mountain()])
        .hand(0, &[herald_s_horn(), benalish_knight(), venerable_knight()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Cast Herald's Horn and choose Knight.
    let three_plains = all_on_battlefield(&engine, p0, plains());
    tap_mana_where(&mut engine, p0, |id| three_plains.contains(&id));
    cast_with_floating(&mut engine, p0, herald_s_horn());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseSubtype { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseSubtype(baylee_core::generated::subtypes::creature::KNIGHT),
        )
        .expect("choose Knight subtype");
    pass_until(&mut engine, stack_is_empty);

    // With Plains untapped? Wait: use remaining 2 Mountains? Wait: Benalish Knight is {2}{W}, wait - cast via next turn's Plains+Mountain = {1}{W}!
    assert!(walk_to_own_main(&mut engine, p0));
    let one_plains = on_battlefield(&engine, p0, plains()).expect("a Plains");
    let one_mountain = on_battlefield(&engine, p0, mountain()).expect("a Mountain");
    let discount_mana = [one_plains, one_mountain];
    tap_mana_where(&mut engine, p0, |id| discount_mana.contains(&id));
    cast_with_floating(&mut engine, p0, benalish_knight());
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, benalish_knight()).is_some());

    // Place a Knight on top of library; next upkeep Herald's Horn puts it into hand.
    let knight_top = hand_to_library_top(&mut engine, p0, venerable_knight());
    pass_until(&mut engine, |e| {
        e.state().turn.active == p0
            && e.state().turn.step == Step::Upkeep
            && matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        options, min, max, ..
    } = engine.pending().clone()
    else {
        panic!("expected ChooseCards in upkeep, got {:?}", engine.pending());
    };
    assert_eq!((min, max), (0, 1));
    assert_eq!(options, vec![knight_top]);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![knight_top],
            },
        )
        .expect("reveal Knight and put into hand");
    pass_until(&mut engine, |e| {
        e.state().turn.active == p0
            && e.state().turn.step == Step::Upkeep
            && stack_is_empty(e)
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == p0)
    });
    assert!(in_hand(&engine, p0, venerable_knight()).is_some());
}
