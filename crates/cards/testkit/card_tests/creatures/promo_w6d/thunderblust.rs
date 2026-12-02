//! Behavioral tests for Thunderblust.

#[allow(clippy::wildcard_imports)]
use super::*;

fn thunderblust() -> CardIndex {
    card_index("30d961f7-aae2-4e5a-8f83-9dc17c7dee47")
}

#[test]
fn thunderblust_has_haste_and_gains_trample_when_persisting_with_minus_counter() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[mountain(), mountain(), mountain(), mountain(), mountain()],
        )
        .battlefield(1, &[llanowar_elves()])
        .hand(0, &[thunderblust()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, thunderblust());
    pass_until(&mut engine, stack_is_empty);

    let blust = on_battlefield(&engine, p0, thunderblust()).expect("thunderblust on board");
    assert_eq!(pt(&engine, blust), (7, 2));
    assert!(keywords(&engine, blust).contains(KeywordSet::HASTE));
    assert!(keywords(&engine, blust).contains(KeywordSet::PERSIST));
    assert!(!keywords(&engine, blust).contains(KeywordSet::TRAMPLE));

    // Persist puts a -1/-1 counter on it -> 6/1 and unlocks Trample, still Hasty!
    kill(&mut engine, blust);
    let persisted = on_battlefield(&engine, p0, thunderblust()).expect("thunderblust persisted");
    assert_eq!(counters_on(&engine, persisted, CounterKind::M1M1), 1);
    assert_eq!(pt(&engine, persisted), (6, 1));
    assert!(keywords(&engine, persisted).contains(KeywordSet::TRAMPLE));

    // Attacks immediately with Haste; 6/1 Trample blocked by 1/1 Elf deals 5 trample damage.
    let _ = attack_and_collect_blocks(&mut engine, persisted, p1);
    let elf = on_battlefield(&engine, p1, llanowar_elves()).expect("elf on board");
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(elf, persisted)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });

    assert_eq!(engine.state().players[1].life, 15);
    assert!(in_graveyard(&engine, p0, thunderblust()).is_some());
    assert!(on_battlefield(&engine, p0, thunderblust()).is_none());
}
