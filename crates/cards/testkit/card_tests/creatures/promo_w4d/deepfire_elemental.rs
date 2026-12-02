#[allow(clippy::wildcard_imports)]
use super::*;

fn deepfire_elemental() -> CardIndex {
    card_index("c8119ebe-aedd-4bdb-8f7f-368674a049fd")
}

#[test]
fn deepfire_elemental_destroys_creature_matching_chosen_x() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                deepfire_elemental(),
                mountain(),
                mountain(),
                mountain(),
                swamp(),
                swamp(),
            ],
        )
        .battlefield(1, &[grizzly_bears(), savannah_lions(), sol_ring()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bear = on_battlefield(&engine, p1, grizzly_bears()).expect("Bear out");
    let lions = on_battlefield(&engine, p1, savannah_lions()).expect("Lions out");
    let ring = on_battlefield(&engine, p1, sol_ring()).expect("Sol Ring out");

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, deepfire_elemental(), 0);
    let Pending::ChooseNumber {
        player, min, max, ..
    } = engine.pending().clone()
    else {
        panic!("expected ChooseNumber for X");
    };
    assert_eq!(player, p0);
    assert_eq!(min, 0);
    assert_eq!(max, 2);
    engine.apply(p0, PlayerAction::ChooseNumber(2)).unwrap();

    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseTargets after X chosen");
    };
    assert!(
        options.contains(&bear) && !options.contains(&lions) && !options.contains(&ring),
        "X=2 offers MV-2 Bear and excludes MV-1 permanents: {options:?}"
    );
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bear],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, grizzly_bears()).is_some());
}

#[test]
fn deepfire_elemental_destroys_artifact_matching_chosen_x() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[deepfire_elemental(), mountain(), mountain(), swamp()])
        .battlefield(1, &[sol_ring(), grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ring = on_battlefield(&engine, p1, sol_ring()).expect("Sol Ring out");
    let bear = on_battlefield(&engine, p1, grizzly_bears()).expect("Bear out");

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, deepfire_elemental(), 0);
    let Pending::ChooseNumber { max, .. } = engine.pending().clone() else {
        panic!("expected ChooseNumber");
    };
    assert_eq!(max, 1);
    engine.apply(p0, PlayerAction::ChooseNumber(1)).unwrap();

    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseTargets");
    };
    assert!(options.contains(&ring) && !options.contains(&bear));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![ring],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, sol_ring()).is_some());
}
