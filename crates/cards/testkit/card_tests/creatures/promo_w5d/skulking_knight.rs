#[allow(clippy::wildcard_imports)]
use super::*;

fn skulking_knight() -> CardIndex {
    card_index("11e4c731-4212-4aad-891f-fe066ed0436f")
}

#[test]
fn skulking_knight_sacrifices_when_targeted() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[skulking_knight(), forest()])
        .hand(0, &[giant_growth()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let knight = on_battlefield(&engine, p0, skulking_knight()).expect("Skulking Knight out");
    cast_from_hand(&mut engine, p0, giant_growth());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![knight],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, skulking_knight()).is_some());
}

#[test]
fn skulking_knight_flanking_weakens_nonflanking_blocker() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[skulking_knight()])
        .battlefield(1, &[grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let knight = on_battlefield(&engine, p0, skulking_knight()).expect("Skulking Knight out");
    let bear = on_battlefield(&engine, p1, grizzly_bears()).expect("Bear out");
    assert!(keywords(&engine, knight).contains(KeywordSet::FLANKING));

    let blockers = attack_and_collect_blocks(&mut engine, knight, p1);
    assert!(blockers.iter().any(|b| b.blocker == bear));
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(bear, knight)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.state().turn.phase, Phase::SecondMain)
    });

    assert!(on_battlefield(&engine, p0, skulking_knight()).is_some());
    assert!(in_graveyard(&engine, p1, grizzly_bears()).is_some());
}
