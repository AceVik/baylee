//! `Pistus Strike` — `{2}{G}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn pistus_strike() -> CardIndex {
    card_index("138f9daa-19d4-4290-94a7-09e00dbcebb0")
}

/// Oracle: "Destroy target creature with flying. Its controller gets a poison counter."
#[test]
fn pistus_strike_destroys_flier_and_poisons_its_controller() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .hand(0, &[pistus_strike()])
        .battlefield(0, &[forest(), forest(), forest()])
        .battlefield(1, &[index::AZURE_DRAKE, index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let drake = on_battlefield(&engine, p1, index::AZURE_DRAKE).unwrap();
    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();

    cast_from_hand(&mut engine, p0, pistus_strike());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected target choice, got {:?}", engine.pending());
    };
    assert_eq!(options, vec![drake]);
    assert!(!options.contains(&bears));

    aim_at(&mut engine, p0, drake);
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, index::AZURE_DRAKE).is_some());
    assert!(on_battlefield(&engine, p1, index::GRIZZLY_BEARS).is_some());
    assert_eq!(engine.state().players[1].poison, 1);
    assert_eq!(engine.state().players[0].poison, 0);
}

#[test]
fn pistus_strike_still_poisons_controller_of_indestructible_flier() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .hand(0, &[pistus_strike()])
        .battlefield(0, &[forest(), forest(), forest()])
        .battlefield(1, &[index::DARKSTEEL_GARGOYLE])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let gargoyle = on_battlefield(&engine, p1, index::DARKSTEEL_GARGOYLE).unwrap();
    cast_from_hand(&mut engine, p0, pistus_strike());
    aim_at(&mut engine, p0, gargoyle);
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p1, index::DARKSTEEL_GARGOYLE).is_some());
    assert_eq!(engine.state().players[1].poison, 1);
}
