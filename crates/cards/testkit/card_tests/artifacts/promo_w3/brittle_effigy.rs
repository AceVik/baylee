#[allow(clippy::wildcard_imports)]
use super::*;

fn brittle_effigy() -> CardIndex {
    card_index("34909cf0-780d-4bc7-9926-9f7625b8f200")
}

#[test]
fn brittle_effigy_exiles_itself_to_exile_target_indestructible_creature() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[brittle_effigy(), forest(), forest(), forest(), forest()],
        )
        .battlefield(1, &[darksteel_gargoyle()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let effigy = on_battlefield(&engine, p0, brittle_effigy()).unwrap();
    let gargoyle = on_battlefield(&engine, p1, darksteel_gargoyle()).unwrap();

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, brittle_effigy(), 0);
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(p0))
            .contains(&effigy),
        "exiling Brittle Effigy is part of the activation cost"
    );
    let _ = aim_at(&mut engine, p0, gargoyle);
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p1, darksteel_gargoyle()).is_none());
    assert!(in_graveyard(&engine, p1, darksteel_gargoyle()).is_none());
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(p1))
            .contains(&gargoyle)
    );
}
