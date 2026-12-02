#[allow(clippy::wildcard_imports)]
use super::*;

fn wine_of_blood_and_iron() -> CardIndex {
    card_index("22d85711-485b-47a2-b161-eaed135f1ddc")
}

#[test]
fn wine_of_blood_and_iron_doubles_power_and_sacrifices_at_end_step() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                wine_of_blood_and_iron(),
                hill_giant(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let giant = on_battlefield(&engine, p0, hill_giant()).unwrap();
    let forests = all_on_battlefield(&engine, p0, forest());

    for land in &forests[..4] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *land })
            .unwrap();
    }
    activate(&mut engine, p0, wine_of_blood_and_iron(), 0);
    let _ = aim_at(&mut engine, p0, giant);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, giant), (6, 3));

    for land in &forests[4..] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *land })
            .unwrap();
    }
    activate(&mut engine, p0, wine_of_blood_and_iron(), 0);
    let _ = aim_at(&mut engine, p0, giant);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, giant), (12, 3));

    let blocks = attack_and_collect_blocks(&mut engine, giant, p1);
    assert!(blocks.legal_blockers.is_empty());
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);
    assert_eq!(legends_kit::life(&engine, p1), 8);

    reach_their_main_phase(&mut engine, p1);
    assert!(on_battlefield(&engine, p0, wine_of_blood_and_iron()).is_none());
    assert!(in_graveyard(&engine, p0, wine_of_blood_and_iron()).is_some());
    assert_eq!(pt(&engine, giant), (3, 3));
}
