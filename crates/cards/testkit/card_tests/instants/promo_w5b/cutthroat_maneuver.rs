//! `Cutthroat Maneuver` — `{3}{B}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn cutthroat_maneuver() -> CardIndex {
    card_index("28a24aeb-1ede-4331-adae-6b2dfcd3e4da")
}

/// Oracle: "Up to two target creatures each get +1/+1 and gain lifelink until end of turn."
#[test]
fn cutthroat_maneuver_buffs_two_creatures_and_grants_lifelink_until_eot() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .hand(0, &[cutthroat_maneuver()])
        .battlefield(
            0,
            &[
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                index::GRIZZLY_BEARS,
                index::ELITE_VANGUARD,
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let vanguard = on_battlefield(&engine, p0, index::ELITE_VANGUARD).unwrap();

    cast_from_hand(&mut engine, p0, cutthroat_maneuver());
    let Pending::ChooseTargets { min, max, .. } = engine.pending().clone() else {
        panic!("expected target choice, got {:?}", engine.pending());
    };
    assert_eq!((min, max), (0, 2));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bears, vanguard],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, bears), (3, 3));
    assert!(keywords(&engine, bears).contains(KeywordSet::LIFELINK));
    assert_eq!(pt(&engine, vanguard), (3, 2));
    assert!(keywords(&engine, vanguard).contains(KeywordSet::LIFELINK));

    partials_w1b_kit::declare_attack(&mut engine, &[bears, vanguard], p1);
    pass_until(&mut engine, |e| e.state().turn.phase == Phase::SecondMain);

    assert_eq!(life_of(&engine, p1), 14);
    assert_eq!(life_of(&engine, p0), 26);

    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);
    assert_eq!(pt(&engine, bears), (2, 2));
    assert!(!keywords(&engine, bears).contains(KeywordSet::LIFELINK));
}
