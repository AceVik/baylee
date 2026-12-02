//! Dusk Legion Dreadnought behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn dusk_legion_dreadnought() -> CardIndex {
    card_index("7278f382-8249-4981-9d87-47cef7dc13dd")
}

fn venerable_knight() -> CardIndex {
    card_index("ef027846-be81-4959-a6b5-56bd01b1e68a")
}

#[test]
fn dusk_legion_dreadnought_crews_2_and_attacks_with_vigilance() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[dusk_legion_dreadnought(), venerable_knight()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let boat =
        on_battlefield(&engine, p0, dusk_legion_dreadnought()).expect("Dreadnought on board");
    let knight = on_battlefield(&engine, p0, venerable_knight()).expect("Knight on board");
    assert!(!types(&engine, boat).contains(TypeSet::CREATURE));

    activate(&mut engine, p0, dusk_legion_dreadnought(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![knight],
            },
        )
        .expect("crew with power-2 Knight");
    pass_until(&mut engine, stack_is_empty);

    assert!(is_tapped(&engine, knight));
    assert!(types(&engine, boat).contains(TypeSet::CREATURE));
    assert_eq!(pt(&engine, boat), (4, 6));
    assert!(keywords(&engine, boat).contains(KeywordSet::VIGILANCE));

    let _ = attack_and_collect_blocks(&mut engine, boat, p1);
    assert!(
        !is_tapped(&engine, boat),
        "vigilance keeps Vehicle untapped"
    );
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .expect("no blockers");
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[1].life, 16);
}
