//! `Dwell on the Past` (`TOR`), played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn dwell_on_the_past() -> CardIndex {
    card_index("08f361c5-bcb5-4a9b-9610-70609cdc047f")
}

/// `Dwell on the Past` shuffles up to four target cards from target player's
/// graveyard into their library, and still shuffles that player's library when
/// zero graveyard cards are chosen.
#[test]
fn dwell_on_the_past_shuffles_up_to_four_or_zero_and_still_shuffles() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(); 2])
        .hand(0, &[dwell_on_the_past(), dwell_on_the_past()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    seed_graveyard(&mut engine, p1, 5);
    let p1_gy = engine
        .state()
        .zones
        .list(ZoneLocation::Graveyard(p1))
        .clone();
    let p1_lib_before = library_size(&engine, p1);
    let log_start = engine.state().journal.entries().len();

    // Cast 1: target P1 and shuffle 4 of their 5 graveyard cards into P1's library.
    cast_from_hand(&mut engine, p0, dwell_on_the_past());
    engine.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();

    let Pending::ChooseTargets {
        options, min, max, ..
    } = engine.pending().clone()
    else {
        panic!("expected second_targets prompt, got {:?}", engine.pending());
    };
    assert_eq!((min, max, options.len()), (0, 4, 5));
    let chosen = vec![p1_gy[0], p1_gy[1], p1_gy[2], p1_gy[3]];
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

    assert_eq!(library_size(&engine, p1), p1_lib_before + 4);
    for card in &chosen {
        assert_eq!(engine.state().object(*card).unwrap().zone, Zone::Library);
    }
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(p1)),
        &[p1_gy[4]]
    );
    let p1_shuffled = engine.state().journal.entries()[log_start..]
        .iter()
        .any(|entry| matches!(entry.event, GameEvent::Shuffled { player, .. } if player == p1));
    assert!(p1_shuffled, "target player shuffles library");

    // Cast 2: target P0 with 0 graveyard cards chosen -> P0 still shuffles.
    let p0_lib_before = library_size(&engine, p0);
    let log_zero = engine.state().journal.entries().len();
    cast_with_floating(&mut engine, p0, dwell_on_the_past());
    engine.apply(p0, PlayerAction::ChoosePlayer(p0)).unwrap();
    let Pending::ChooseTargets { min, max, .. } = engine.pending().clone() else {
        panic!(
            "expected ChooseTargets for P0 gy, got {:?}",
            engine.pending()
        );
    };
    assert_eq!((min, max), (0, 1));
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

    assert_eq!(library_size(&engine, p0), p0_lib_before);
    let p0_shuffled = engine.state().journal.entries()[log_zero..]
        .iter()
        .any(|entry| matches!(entry.event, GameEvent::Shuffled { player, .. } if player == p0));
    assert!(
        p0_shuffled,
        "still shuffles target player's library with 0 targets"
    );
}
