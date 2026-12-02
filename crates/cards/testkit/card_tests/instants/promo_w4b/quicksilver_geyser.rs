//! `Quicksilver Geyser` — `{4}{U}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn quicksilver_geyser() -> CardIndex {
    card_index("6ee7b00b-b875-48e2-92f2-889c154b0f82")
}

/// Oracle: "Return up to two target nonland permanents to their owners' hands."
#[test]
fn quicksilver_geyser_bounces_two_nonland_permanents_and_ignores_lands() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .hand(0, &[quicksilver_geyser()])
        .battlefield(
            0,
            &[
                island(),
                island(),
                island(),
                island(),
                island(),
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(1, &[island(), index::GLORIOUS_ANTHEM, sol_ring()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let p1_island = on_battlefield(&engine, p1, island()).unwrap();
    let anthem = on_battlefield(&engine, p1, index::GLORIOUS_ANTHEM).unwrap();
    let ring = on_battlefield(&engine, p1, sol_ring()).unwrap();

    cast_from_hand(&mut engine, p0, quicksilver_geyser());
    let Pending::ChooseTargets {
        min, max, options, ..
    } = engine.pending().clone()
    else {
        panic!("expected target choice, got {:?}", engine.pending());
    };
    assert_eq!((min, max), (0, 2));
    assert!(options.contains(&bears));
    assert!(options.contains(&anthem));
    assert!(options.contains(&ring));
    assert!(!options.contains(&p1_island));

    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![anthem, ring],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_hand(&engine, p1, index::GLORIOUS_ANTHEM).is_some());
    assert!(in_hand(&engine, p1, sol_ring()).is_some());
    assert!(on_battlefield(&engine, p1, island()).is_some());
    assert!(on_battlefield(&engine, p0, index::GRIZZLY_BEARS).is_some());
}

#[test]
fn quicksilver_geyser_can_be_cast_with_zero_targets() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .hand(0, &[quicksilver_geyser()])
        .battlefield(0, &[island(), island(), island(), island(), island()])
        .battlefield(1, &[island()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, quicksilver_geyser());
    let Pending::ChooseTargets {
        min, max, options, ..
    } = engine.pending().clone()
    else {
        panic!("expected target choice, got {:?}", engine.pending());
    };
    assert_eq!((min, max), (0, 2));
    assert!(options.is_empty());

    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, quicksilver_geyser()).is_some());
    assert!(on_battlefield(&engine, p1, island()).is_some());
}
