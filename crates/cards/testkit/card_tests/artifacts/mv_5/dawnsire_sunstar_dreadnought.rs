//! `cards/artifacts/mv_5/dawnsire_sunstar_dreadnought.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn dawnsire_sunstar_dreadnought() -> CardIndex {
    card_index("afc9436b-8cad-4916-929d-ff33a37b42d5")
}

/// Dawnsire, Sunstar Dreadnought (afc9436b-8cad-4916-929d-ff33a37b42d5) — {5} Legendary Artifact — Spacecraft (20/20):
/// "Station"
/// "10+ | Whenever you attack, Dawnsire deals 100 damage to up to one target creature or planeswalker."
/// "20+ | Flying"
#[test]
fn dawnsire_fires_hundred_damage_barrage_at_ten_and_animates_twenty_twenty_at_twenty() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[dawnsire_sunstar_dreadnought(), hill_giant(), gray_ogre()],
        )
        .battlefield(1, &[hill_giant()])
        .start();
    keep_mulligans(&mut engine);
    assert!(walk_to_own_main(&mut engine, p1));
    assert!(walk_to_own_main(&mut engine, p0));

    let dawnsire = on_battlefield(&engine, p0, dawnsire_sunstar_dreadnought()).unwrap();
    let my_giant = on_battlefield(&engine, p0, hill_giant()).unwrap();
    let my_ogre = on_battlefield(&engine, p0, gray_ogre()).unwrap();
    let opp_giant = on_battlefield(&engine, p1, hill_giant()).unwrap();

    // Station from 8 -> 11 using Hill Giant (3 power): reaches 10+ while remaining a non-creature artifact.
    set_counters(&mut engine, dawnsire, CounterKind::Charge, 8);
    activate(&mut engine, p0, dawnsire_sunstar_dreadnought(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![my_giant],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, dawnsire, CounterKind::Charge), 11);
    assert!(
        !engine
            .state()
            .object(dawnsire)
            .unwrap()
            .characteristics()
            .types
            .contains(TypeSet::CREATURE),
        "at 11 counters (< 20+) Dawnsire is still not a creature"
    );

    // Attack with Gray Ogre -> Dawnsire's 10+ attack trigger deals 100 damage to opponent's Hill Giant!
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(my_ogre, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![opp_giant],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    assert!(
        in_graveyard(&engine, p1, hill_giant()).is_some(),
        "100 damage destroys opponent's Hill Giant"
    );

    // Station from 17 -> 20 using Hill Giant (3 power): Dawnsire animates as a 20/20 flying creature.
    assert!(walk_to_own_main(&mut engine, p1));
    assert!(walk_to_own_main(&mut engine, p0));
    set_counters(&mut engine, dawnsire, CounterKind::Charge, 17);
    activate(&mut engine, p0, dawnsire_sunstar_dreadnought(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![my_giant],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, dawnsire, CounterKind::Charge), 20);
    assert!(
        engine
            .state()
            .object(dawnsire)
            .unwrap()
            .characteristics()
            .types
            .contains(TypeSet::CREATURE)
    );
    assert_eq!(pt(&engine, dawnsire), (20, 20));
    assert!(keywords(&engine, dawnsire).contains(KeywordSet::FLYING));
}
