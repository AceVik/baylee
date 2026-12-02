//! Sleek Schooner behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn sleek_schooner() -> CardIndex {
    card_index("3284010f-aeb2-493e-9252-3b953a192a94")
}

fn benalish_hero() -> CardIndex {
    card_index("4c81cfb7-8765-4e28-ae33-4287fa9a86cc")
}

#[test]
fn sleek_schooner_crews_1_and_reverts_at_end_of_turn() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[sleek_schooner(), benalish_hero()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let schooner = on_battlefield(&engine, p0, sleek_schooner()).expect("Schooner on board");
    let hero = on_battlefield(&engine, p0, benalish_hero()).expect("Hero on board");
    assert!(!types(&engine, schooner).contains(TypeSet::CREATURE));

    activate(&mut engine, p0, sleek_schooner(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![hero],
            },
        )
        .expect("crew Sleek Schooner");
    pass_until(&mut engine, stack_is_empty);

    assert!(is_tapped(&engine, hero));
    assert!(types(&engine, schooner).contains(TypeSet::ARTIFACT));
    assert!(types(&engine, schooner).contains(TypeSet::CREATURE));
    assert_eq!(pt(&engine, schooner), (4, 3));

    let _ = attack_and_collect_blocks(&mut engine, schooner, p1);
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .expect("no blockers");
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[1].life, 16);

    reach_their_main_phase(&mut engine, p1);
    assert!(!types(&engine, schooner).contains(TypeSet::CREATURE));
}
