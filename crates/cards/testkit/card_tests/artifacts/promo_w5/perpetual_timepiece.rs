//! `cards/artifacts/.../perpetual_timepiece.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn perpetual_timepiece() -> CardIndex {
    card_index("17b4778b-82b1-4845-ad08-00f3ff66877b")
}

/// `{T}` mills two cards, and `{2}`, Exile Perpetual Timepiece shuffles any
/// chosen subset of target cards from your graveyard into your library.
#[test]
fn perpetual_timepiece_mills_two_then_shuffles_chosen_graveyard_cards_into_library() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[perpetual_timepiece(), plains(), plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let timepiece = on_battlefield(&engine, p0, perpetual_timepiece()).expect("Timepiece on board");
    let lib_before = library_size(&engine, p0);

    // Ability 0: {T} mills 2 cards.
    activate(&mut engine, p0, perpetual_timepiece(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert!(is_tapped(&engine, timepiece));
    assert_eq!(library_size(&engine, p0), lib_before - 2);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(p0)).len(),
        2
    );

    // Seed one more card into p0's graveyard and one into p1's graveyard.
    seed_graveyard(&mut engine, p0, 1);
    seed_graveyard(&mut engine, p1, 1);
    let gy_cards = engine
        .state()
        .zones
        .list(ZoneLocation::Graveyard(p0))
        .to_vec();
    assert_eq!(gy_cards.len(), 3);

    // Next p0 turn: {2}, Exile Timepiece shuffling 2 of the 3 chosen graveyard cards back.
    assert!(walk_to_own_main(&mut engine, p1));
    assert!(walk_to_own_main(&mut engine, p0));

    let chosen = vec![gy_cards[0], gy_cards[1]];
    let left_behind = gy_cards[2];
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, perpetual_timepiece(), 1);
    let Pending::ChooseTargets {
        options, min, max, ..
    } = engine.pending().clone()
    else {
        panic!("expected Timepiece graveyard targets");
    };
    assert_eq!(min, 0);
    assert!(max >= 3);
    assert_eq!(options.len(), 3);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: chosen.clone(),
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().object(timepiece).unwrap().zone, Zone::Exile);
    for id in chosen {
        assert_eq!(engine.state().object(id).unwrap().zone, Zone::Library);
    }
    assert_eq!(
        engine.state().object(left_behind).unwrap().zone,
        Zone::Graveyard
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(p1)).len(),
        1
    );
}
