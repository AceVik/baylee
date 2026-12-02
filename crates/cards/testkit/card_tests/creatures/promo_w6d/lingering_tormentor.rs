//! Behavioral tests for Lingering Tormentor.

#[allow(clippy::wildcard_imports)]
use super::*;

fn lingering_tormentor() -> CardIndex {
    card_index("276b1bd8-8918-4226-bab3-100cf5aa3c24")
}

#[test]
fn lingering_tormentor_evades_nonblack_nonartifact_blockers_and_persists() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[lingering_tormentor()])
        .battlefield(1, &[gray_ogre(), triskelion()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let tormentor = on_battlefield(&engine, p0, lingering_tormentor()).expect("tormentor on board");
    let ogre = on_battlefield(&engine, p1, gray_ogre()).expect("red ogre on board");
    let trisk = on_battlefield(&engine, p1, triskelion()).expect("artifact creature on board");
    assert!(keywords(&engine, tormentor).contains(KeywordSet::FEAR));
    assert!(keywords(&engine, tormentor).contains(KeywordSet::PERSIST));

    // Only artifact creature (Triskelion) may block Fear; nonblack Gray Ogre cannot.
    let blockers = attack_and_collect_blocks(&mut engine, tormentor, p1);
    assert!(blockers.iter().any(|b| b.blocker == trisk));
    assert!(!blockers.iter().any(|b| b.blocker == ogre));

    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert_eq!(engine.state().players[1].life, 18);

    // First death persists with a -1/-1 counter; second death goes to graveyard.
    kill(&mut engine, tormentor);
    let persisted = on_battlefield(&engine, p0, lingering_tormentor()).expect("persisted back");
    assert_eq!(counters_on(&engine, persisted, CounterKind::M1M1), 1);
    assert_eq!(pt(&engine, persisted), (1, 1));

    kill(&mut engine, persisted);
    assert!(on_battlefield(&engine, p0, lingering_tormentor()).is_none());
    assert!(in_graveyard(&engine, p0, lingering_tormentor()).is_some());
}
