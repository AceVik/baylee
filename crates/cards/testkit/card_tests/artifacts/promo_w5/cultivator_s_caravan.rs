//! `cards/artifacts/.../cultivator_s_caravan.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn cultivator_s_caravan() -> CardIndex {
    card_index("c1eb530c-dd36-40ae-8617-6bb6969565e1")
}

/// `{T}` adds one mana of any color, and Crew 3 turns it into a 5/5 artifact
/// creature until end of turn.
#[test]
fn cultivator_s_caravan_adds_any_color_and_crews_three_as_five_five() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[cultivator_s_caravan(), hill_giant()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let caravan = on_battlefield(&engine, p0, cultivator_s_caravan()).expect("Caravan on board");
    let giant = on_battlefield(&engine, p0, hill_giant()).expect("Hill Giant on board");

    // Ability 1: {T}: Add one mana of any color.
    activate(&mut engine, p0, cultivator_s_caravan(), 1);
    engine
        .apply(p0, PlayerAction::ChooseColor(ManaColor::Blue))
        .unwrap();
    assert!(is_tapped(&engine, caravan));
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Blue),
        1
    );

    // Next p0 turn: Crew 3 to swing for 5 damage.
    assert!(walk_to_own_main(&mut engine, p1));
    assert!(walk_to_own_main(&mut engine, p0));
    activate(&mut engine, p0, cultivator_s_caravan(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![giant],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(types(&engine, caravan).contains(TypeSet::CREATURE));
    assert_eq!(pt(&engine, caravan), (5, 5));

    let _ = attack_and_collect_blocks(&mut engine, caravan, p1);
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(engine.state().players[1].life, 15);
    assert!(!types(&engine, caravan).contains(TypeSet::CREATURE));
}
