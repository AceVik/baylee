#[allow(clippy::wildcard_imports)]
use super::*;

fn venser_s_journal() -> CardIndex {
    card_index("f7907327-4df3-4bb2-a274-03d9e266af2f")
}

#[test]
fn vensers_journal_removes_only_your_max_hand_size_and_gains_life_on_upkeep() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let nine_cards = [
        forest(),
        forest(),
        forest(),
        plains(),
        plains(),
        plains(),
        island(),
        island(),
        island(),
    ];
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[venser_s_journal()])
        .hand(0, &nine_cards)
        .hand(1, &nine_cards)
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Advancing past P0's cleanup into P1's main skips discard for P0 (keeps all 9 cards).
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::DiscardChoice { .. })
            || (e.state().turn.active == p1 && e.state().turn.phase == Phase::FirstMain)
    });
    assert!(
        engine.state().turn.active == p1 && engine.state().turn.phase == Phase::FirstMain,
        "Venser's Journal prevents P0 from facing cleanup discard"
    );
    assert_eq!(engine.state().zones.list(ZoneLocation::Hand(p0)).len(), 9);

    // P1's own cleanup STILL enforces the 7-card limit (10 cards after draw -> discard 3).
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::DiscardChoice { player, .. } if *player == p1),
    );
    let Pending::DiscardChoice { count, .. } = engine.pending().clone() else {
        unreachable!();
    };
    assert_eq!(count, 3);
    let drop_cards: Vec<ObjectId> = engine
        .state()
        .zones
        .list(ZoneLocation::Hand(p1))
        .iter()
        .take(usize::from(count))
        .copied()
        .collect();
    engine
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: drop_cards,
            },
        )
        .unwrap();

    // P0 gained +9 on Turn 1 upkeep (29) and +9 on Turn 3 upkeep (38), then draws to 10 in hand.
    reach_their_main_phase(&mut engine, p0);
    assert_eq!(legends_kit::life(&engine, p0), 38);
    assert_eq!(engine.state().zones.list(ZoneLocation::Hand(p0)).len(), 10);
}
