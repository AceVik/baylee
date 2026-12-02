//! Untethered Express behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn untethered_express() -> CardIndex {
    card_index("652f049d-770e-4bd7-b65f-fe56e618366a")
}

fn benalish_hero() -> CardIndex {
    card_index("4c81cfb7-8765-4e28-ae33-4287fa9a86cc")
}

fn grizzly_bears() -> CardIndex {
    card_index("14c8f55d-d177-4c25-a931-ebeb9e6062a0")
}

#[test]
fn untethered_express_crews_1_gains_counter_on_attack_and_tramples() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[untethered_express(), benalish_hero()])
        .battlefield(1, &[grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let express = on_battlefield(&engine, p0, untethered_express()).expect("Express on board");
    let hero = on_battlefield(&engine, p0, benalish_hero()).expect("Hero on board");
    let bear = on_battlefield(&engine, p1, grizzly_bears()).expect("Bear on board");

    assert!(keywords(&engine, express).contains(KeywordSet::TRAMPLE));

    activate(&mut engine, p0, untethered_express(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![hero],
            },
        )
        .expect("crew Untethered Express");
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, express), (4, 4));

    let _ = attack_and_collect_blocks(&mut engine, express, p1);
    assert_eq!(counters_on(&engine, express, CounterKind::P1P1), 1);
    assert_eq!(pt(&engine, express), (5, 5));

    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(bear, express)],
            },
        )
        .expect("block with 2/2 Bear");
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, grizzly_bears()).is_some());
    assert_eq!(
        engine.state().players[1].life,
        17,
        "5/5 tramples over 2/2 for 3"
    );
}
