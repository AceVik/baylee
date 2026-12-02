//! Behavioral tests for Necroskitter.

#[allow(clippy::wildcard_imports)]
use super::*;

fn necroskitter() -> CardIndex {
    card_index("536f7c92-2f1e-49e7-98de-47382a9488f1")
}

#[test]
fn necroskitter_reanimates_opponents_creature_that_dies_with_minus_counter_only() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[necroskitter()])
        .battlefield(1, &[llanowar_elves(), gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let skitter = on_battlefield(&engine, p0, necroskitter()).expect("necroskitter on board");
    let elf = on_battlefield(&engine, p1, llanowar_elves()).expect("opp elf on board");
    let ogre = on_battlefield(&engine, p1, gray_ogre()).expect("opp ogre on board");
    assert!(keywords(&engine, skitter).contains(KeywordSet::WITHER));

    // Necroskitter deals wither damage to blocking 1/1 Elf -> dies with a -1/-1 counter.
    let _ = attack_and_collect_blocks(&mut engine, skitter, p1);
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(elf, skitter)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });

    assert!(on_battlefield(&engine, p0, llanowar_elves()).is_some());
    assert!(on_battlefield(&engine, p1, llanowar_elves()).is_none());

    // Gray Ogre dying without a -1/-1 counter does not trigger Necroskitter.
    kill(&mut engine, ogre);
    assert!(on_battlefield(&engine, p0, gray_ogre()).is_none());
    assert!(in_graveyard(&engine, p1, gray_ogre()).is_some());
}
