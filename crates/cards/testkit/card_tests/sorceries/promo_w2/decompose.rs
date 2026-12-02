//! `Decompose` (`ODY`), played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn decompose() -> CardIndex {
    card_index("12c2b6bb-05f8-4291-b9a5-c4ddb7a69b9e")
}

/// `Decompose` exiles up to three target cards from a single graveyard (cannot
/// split across two graveyards, and may legally target zero cards).
#[test]
fn decompose_exiles_up_to_three_cards_from_a_single_graveyard() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(); 4])
        .hand(0, &[decompose(), decompose()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    seed_graveyard(&mut engine, p0, 2);
    seed_graveyard(&mut engine, p1, 4);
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

    // First cast: exile 3 of P1's 4 graveyard cards.
    cast_from_hand(&mut engine, p0, decompose());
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
    assert_eq!((min, max, options.len()), (0, 3, 4));
    for card in &p0_gy {
        assert!(
            !options.contains(card),
            "cannot mix cards from P0's graveyard with P1's"
        );
    }
    let chosen = vec![p1_gy[0], p1_gy[1], p1_gy[2]];
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: chosen.clone(),
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));

    for card in &chosen {
        assert_eq!(engine.state().object(*card).unwrap().zone, Zone::Exile);
    }
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(p1)),
        &[p1_gy[3]]
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(p0)).len(),
        3,
        "P0's two seeded cards remain plus resolved Decompose"
    );

    // Second cast: choose 0 targets cleanly.
    cast_with_floating(&mut engine, p0, decompose());
    if matches!(engine.pending(), Pending::ChoosePlayer { .. }) {
        engine.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();
    }
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(p1)),
        &[p1_gy[3]]
    );
}
