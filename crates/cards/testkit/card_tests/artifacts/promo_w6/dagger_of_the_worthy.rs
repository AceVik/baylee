//! Dagger of the Worthy behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn dagger_of_the_worthy() -> CardIndex {
    card_index("459d7385-11b9-4f81-a6c1-0a77d163a0e5")
}

fn benalish_hero() -> CardIndex {
    card_index("4c81cfb7-8765-4e28-ae33-4287fa9a86cc")
}

#[test]
fn dagger_of_the_worthy_boosts_power_and_grants_afflict_1() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[dagger_of_the_worthy(), benalish_hero(), plains(), plains()],
        )
        .battlefield(1, &[serra_angel()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let hero = on_battlefield(&engine, p0, benalish_hero()).expect("Hero on board");
    let angel = on_battlefield(&engine, p1, serra_angel()).expect("Angel on board");

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, dagger_of_the_worthy(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![hero],
                players: Vec::new(),
            },
        )
        .expect("equip Hero");
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, hero), (3, 1));
    assert!(keywords(&engine, hero).contains(KeywordSet::AFFLICT));

    let _ = attack_and_collect_blocks(&mut engine, hero, p1);
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(angel, hero)],
            },
        )
        .expect("block Hero with Serra Angel");
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::Priority { .. }) && stack_is_empty(e)
    });

    assert_eq!(
        engine.state().players[1].life,
        19,
        "afflict 1 causes defending player to lose 1 life on block"
    );
}
