//! `Into the Core` — `{2}{R}{R}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn into_the_core() -> CardIndex {
    card_index("ad08ad3a-bc58-43da-b7f3-4a478132da8a")
}

/// Oracle: "Exile two target artifacts."
#[test]
fn into_the_core_exiles_two_target_artifacts() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .hand(0, &[into_the_core()])
        .battlefield(
            0,
            &[mountain(), mountain(), mountain(), mountain(), sol_ring()],
        )
        .battlefield(1, &[index::MEMNITE, index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ring = on_battlefield(&engine, p0, sol_ring()).unwrap();
    let mem = on_battlefield(&engine, p1, index::MEMNITE).unwrap();
    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();

    cast_from_hand(&mut engine, p0, into_the_core());
    let Pending::ChooseTargets {
        min, max, options, ..
    } = engine.pending().clone()
    else {
        panic!("expected target choice, got {:?}", engine.pending());
    };
    assert_eq!((min, max), (2, 2));
    assert!(options.contains(&ring));
    assert!(options.contains(&mem));
    assert!(!options.contains(&bears), "non-artifact excluded");

    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![ring, mem],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(partials_w1b_kit::zone_of(&engine, ring), Zone::Exile);
    assert_eq!(partials_w1b_kit::zone_of(&engine, mem), Zone::Exile);
    assert!(on_battlefield(&engine, p1, index::GRIZZLY_BEARS).is_some());
}

#[test]
fn into_the_core_requires_two_artifacts_to_cast() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, mountain())
        .hand(0, &[into_the_core()])
        .battlefield(
            0,
            &[mountain(), mountain(), mountain(), mountain(), sol_ring()],
        )
        .battlefield(1, &[index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let card = in_hand(&engine, p0, into_the_core()).unwrap();
    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        panic!("expected priority, got {:?}", engine.pending());
    };
    assert!(
        !legal.castable.contains(&card),
        "only one artifact on the battlefield cannot satisfy two targets"
    );
    assert!(engine.apply(p0, PlayerAction::CastSpell { card }).is_err());
}
