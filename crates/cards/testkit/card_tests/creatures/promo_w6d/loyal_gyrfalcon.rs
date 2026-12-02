//! Behavioral tests for Loyal Gyrfalcon.

#[allow(clippy::wildcard_imports)]
use super::*;

fn loyal_gyrfalcon() -> CardIndex {
    card_index("f693cf76-0919-4b89-92de-e619be006abb")
}

#[test]
fn loyal_gyrfalcon_loses_defender_when_you_cast_white_spell() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[loyal_gyrfalcon(), plains()])
        .hand(0, &[silence()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let falcon = on_battlefield(&engine, p0, loyal_gyrfalcon()).expect("falcon on board");
    assert!(keywords(&engine, falcon).contains(KeywordSet::FLYING));
    assert!(keywords(&engine, falcon).contains(KeywordSet::DEFENDER));

    cast_from_hand(&mut engine, p0, silence());
    pass_until(&mut engine, stack_is_empty);

    assert!(!keywords(&engine, falcon).contains(KeywordSet::DEFENDER));

    let _ = attack_and_collect_blocks(&mut engine, falcon, p1);
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert_eq!(engine.state().players[1].life, 17);

    // Defender returns at end of turn.
    pass_until(&mut engine, |e| e.state().turn.number >= 2);
    assert!(keywords(&engine, falcon).contains(KeywordSet::DEFENDER));
}
