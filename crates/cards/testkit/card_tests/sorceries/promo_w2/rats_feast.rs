//! `Rats' Feast` (`JUD`), played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn rats_feast() -> CardIndex {
    card_index("327c5ca2-4eeb-49cb-84fb-f6a4b06b24bc")
}

/// `Rats' Feast` exiles `X` target cards from a single graveyard (never mixing
/// two graveyards) and resolves cleanly for `X = 0`.
#[test]
fn rats_feast_exiles_x_cards_from_a_single_graveyard_and_handles_zero() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(); 4])
        .hand(0, &[rats_feast(), rats_feast()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    seed_graveyard(&mut engine, p0, 2);
    seed_graveyard(&mut engine, p1, 3);
    let p0_gy = engine
        .state()
        .zones
        .list(ZoneLocation::Graveyard(p0))
        .clone();
    let p1_gy = engine
        .state()
        .zones
        .list(ZoneLocation::Graveyard(p1))
        .clone();

    // Cast 1: X = 2 ({2}{B}) targeting 2 of P1's 3 graveyard cards.
    let lands = all_on_battlefield(&engine, p0, swamp());
    tap_mana_where(&mut engine, p0, |id| lands[..3].contains(&id));
    cast_with_floating(&mut engine, p0, rats_feast());
    let Pending::ChooseNumber { min, max, .. } = engine.pending().clone() else {
        panic!("expected ChooseNumber for X, got {:?}", engine.pending());
    };
    assert_eq!(min, 0);
    assert!(max >= 2);
    engine.apply(p0, PlayerAction::ChooseNumber(2)).unwrap();

    let Pending::ChoosePlayer { options, .. } = engine.pending().clone() else {
        panic!(
            "expected single-graveyard player pick, got {:?}",
            engine.pending()
        );
    };
    assert!(options.contains(&p0) && options.contains(&p1));
    engine.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();

    let Pending::ChooseTargets {
        options, min, max, ..
    } = engine.pending().clone()
    else {
        panic!("expected ChooseTargets, got {:?}", engine.pending());
    };
    assert_eq!((min, max, options.len()), (2, 2, 3));
    for card in &p0_gy {
        assert!(!options.contains(card));
    }
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![p1_gy[0], p1_gy[1]],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert_eq!(engine.state().object(p1_gy[0]).unwrap().zone, Zone::Exile);
    assert_eq!(engine.state().object(p1_gy[1]).unwrap().zone, Zone::Exile);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(p1)),
        &[p1_gy[2]]
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(p0)).len(),
        3
    );

    // Cast 2: X = 0 ({B}) resolves without exiling anything.
    tap_mana_where(&mut engine, p0, |id| id == lands[3]);
    cast_with_floating(&mut engine, p0, rats_feast());
    engine.apply(p0, PlayerAction::ChooseNumber(0)).unwrap();
    if matches!(engine.pending(), Pending::ChoosePlayer { .. }) {
        engine.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();
    }
    if matches!(engine.pending(), Pending::ChooseTargets { .. }) {
        engine
            .apply(
                p0,
                PlayerAction::ChooseTargets {
                    objects: vec![],
                    players: vec![],
                },
            )
            .unwrap();
    }
    pass_until(&mut engine, |e| at_rest(e, p0));
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(p1)),
        &[p1_gy[2]]
    );
}
