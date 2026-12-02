#[allow(clippy::wildcard_imports)]
use super::*;

fn cutthroat_il_dal() -> CardIndex {
    card_index("c70526a6-9071-4f34-b5fb-9d075021f667")
}

#[test]
fn cutthroat_il_dal_gains_shadow_only_under_hellbent() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[cutthroat_il_dal()])
        .battlefield(1, &[grizzly_bears()])
        .hand(0, &[swamp()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let cutthroat = on_battlefield(&engine, p0, cutthroat_il_dal()).expect("Cutthroat out");
    assert_eq!(pt(&engine, cutthroat), (4, 1));
    assert!(!keywords(&engine, cutthroat).contains(KeywordSet::SHADOW));

    hand_to_graveyard(&mut engine, p0, swamp());
    assert_eq!(hand_size(&engine, p0), 0);
    assert!(keywords(&engine, cutthroat).contains(KeywordSet::SHADOW));

    let blockers = attack_and_collect_blocks(&mut engine, cutthroat, p1);
    assert!(blockers.is_empty());
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.state().turn.phase, Phase::SecondMain)
    });
    assert_eq!(engine.state().players[1].life, 16);
}
