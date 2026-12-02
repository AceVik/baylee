//! `crates/cards/sets/1996/src/all/diminishing_returns.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn diminishing_returns() -> CardIndex {
    card_index("f9b02a7c-c122-4282-90e2-81fcfa663193")
}

/// Diminishing Returns ({2}{U}{U}): each player shuffles their hand and
/// graveyard into their library, the caster exiles the top ten cards of their
/// library, then each player draws up to seven cards (choosing a number from
/// 0 to 7 in APNAP order).
#[test]
fn diminishing_returns_shuffles_exiles_casters_top_ten_and_each_player_draws_up_to_seven() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(4011, forest())
        .battlefield(0, &[island(); 4])
        .hand(0, &[diminishing_returns(), plains(), mountain()])
        .hand(1, &[swamp(), sol_ring()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let _p0_gy = hand_to_graveyard(&mut engine, p0, mountain());
    let _p1_gy = hand_to_graveyard(&mut engine, p1, sol_ring());
    let p0_lib_start = library_size(&engine, p0);
    let p1_lib_start = library_size(&engine, p1);

    cast_from_hand(&mut engine, p0, diminishing_returns());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseNumber { .. })
    });

    // Before draws happen: hands and graveyards were shuffled in, and P0 exiled 10.
    assert_eq!(engine.state().zones.list(ZoneLocation::Hand(p0)).len(), 0);
    assert_eq!(engine.state().zones.list(ZoneLocation::Hand(p1)).len(), 0);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(p0)).len(),
        0
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(p1)).len(),
        0
    );
    assert_eq!(engine.state().zones.list(ZoneLocation::Exile(p0)).len(), 10);
    assert_eq!(engine.state().zones.list(ZoneLocation::Exile(p1)).len(), 0);

    let Pending::ChooseNumber {
        player, min, max, ..
    } = engine.pending().clone()
    else {
        unreachable!("stopped on ChooseNumber")
    };
    assert_eq!(player, p0, "active player chooses first (APNAP)");
    assert_eq!((min, max), (0, 7));
    engine.apply(p0, PlayerAction::ChooseNumber(5)).unwrap();

    let Pending::ChooseNumber {
        player, min, max, ..
    } = engine.pending().clone()
    else {
        panic!("expected opponent draw choice, got {:?}", engine.pending());
    };
    assert_eq!(player, p1);
    assert_eq!((min, max), (0, 7));
    engine.apply(p1, PlayerAction::ChooseNumber(3)).unwrap();

    pass_until(&mut engine, |e| at_rest(e, p0));

    assert_eq!(engine.state().zones.list(ZoneLocation::Hand(p0)).len(), 5);
    assert_eq!(engine.state().zones.list(ZoneLocation::Hand(p1)).len(), 3);
    assert_eq!(library_size(&engine, p0), p0_lib_start + 2 - 10 - 5);
    assert_eq!(library_size(&engine, p1), p1_lib_start + 2 - 3);
    assert_eq!(engine.state().zones.list(ZoneLocation::Exile(p0)).len(), 10);
    assert_eq!(engine.state().zones.list(ZoneLocation::Exile(p1)).len(), 0);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(p0)).len(),
        1,
        "only Diminishing Returns itself lands in P0's graveyard after resolving"
    );
    assert!(in_graveyard(&engine, p0, diminishing_returns()).is_some());
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Graveyard(p1))
            .is_empty()
    );
}
