//! Behavioral tests for Grazing Kelpie.

#[allow(clippy::wildcard_imports)]
use super::*;

fn grazing_kelpie() -> CardIndex {
    card_index("a2db1035-008e-4de3-b5e5-2a0de83082b2")
}

#[test]
fn grazing_kelpie_puts_graveyard_card_on_library_bottom_and_persists_once() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[grazing_kelpie(), forest()])
        .hand(1, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let opp_bolt = hand_to_graveyard(&mut engine, p1, lightning_bolt());
    let lib_before = library_size(&engine, p1);

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, grazing_kelpie(), 0);
    aim_at(&mut engine, p0, opp_bolt);
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, lightning_bolt()).is_none());
    assert_eq!(library_size(&engine, p1), lib_before + 1);
    assert_eq!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Library(p1))
            .first()
            .copied(),
        Some(opp_bolt)
    );

    let persisted = on_battlefield(&engine, p0, grazing_kelpie()).expect("kelpie persisted");
    assert_eq!(counters_on(&engine, persisted, CounterKind::M1M1), 1);
    assert_eq!(pt(&engine, persisted), (1, 2));

    kill(&mut engine, persisted);
    assert!(on_battlefield(&engine, p0, grazing_kelpie()).is_none());
    assert!(in_graveyard(&engine, p0, grazing_kelpie()).is_some());
}
