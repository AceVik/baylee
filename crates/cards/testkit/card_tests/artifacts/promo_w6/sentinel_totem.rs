//! Sentinel Totem behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn sentinel_totem() -> CardIndex {
    card_index("5432bd43-e92c-464b-9ad2-3515f3042799")
}

#[test]
fn sentinel_totem_scries_1_on_etb_and_exiles_all_graveyards() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[plains()])
        .hand(0, &[sentinel_totem(), ornithopter()])
        .hand(1, &[mountain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_gy = hand_to_graveyard(&mut engine, p0, ornithopter());
    let p1_gy = hand_to_graveyard(&mut engine, p1, mountain());

    // Cast Sentinel Totem -> ETB scry 1: push top card to bottom.
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, sentinel_totem());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::Arrange { .. })
    });
    let Pending::Arrange { cards, .. } = engine.pending().clone() else {
        panic!("expected Arrange for scry 1, got {:?}", engine.pending());
    };
    let scried = cards[0];
    engine
        .apply(p0, look_answer(&cards, &[scried]))
        .expect("put scried card on bottom");
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Library(p0))
            .first()
            .copied(),
        Some(scried),
        "scried card moved to bottom of library"
    );

    // {T}, Exile this artifact: Exile all graveyards.
    activate(&mut engine, p0, sentinel_totem(), 1);
    assert!(on_battlefield(&engine, p0, sentinel_totem()).is_none());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().object(p0_gy).unwrap().zone, Zone::Exile);
    assert_eq!(engine.state().object(p1_gy).unwrap().zone, Zone::Exile);
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Graveyard(p0))
            .is_empty()
    );
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Graveyard(p1))
            .is_empty()
    );
}
