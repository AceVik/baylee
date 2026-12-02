#[allow(clippy::wildcard_imports)]
use super::*;

fn frost_raptor() -> CardIndex {
    card_index("9ca01d83-7794-4952-8cd8-c2ecb32cffd5")
}

fn snow_covered_island() -> CardIndex {
    card_index("5b2460a5-6ae5-4cad-ba94-1a9e98e6e4c0")
}

#[test]
fn frost_raptor_flies_and_gains_shroud_for_two_snow_mana() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(
            0,
            &[
                frost_raptor(),
                grizzly_bears(),
                snow_covered_island(),
                snow_covered_island(),
            ],
        )
        .battlefield(1, &[mountain()])
        .hand(1, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let raptor = on_battlefield(&engine, p0, frost_raptor()).expect("Frost Raptor out");
    let bear = on_battlefield(&engine, p0, grizzly_bears()).expect("Bear out");
    assert!(keywords(&engine, raptor).contains(KeywordSet::FLYING));
    assert!(!keywords(&engine, raptor).contains(KeywordSet::SHROUD));

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, frost_raptor(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert!(keywords(&engine, raptor).contains(KeywordSet::SHROUD));

    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    cast_from_hand(&mut engine, p1, lightning_bolt());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseTargets for Lightning Bolt");
    };
    assert!(
        !options.contains(&raptor) && options.contains(&bear),
        "Shroud keeps Frost Raptor off Bolt's target list: {options:?}"
    );
}
