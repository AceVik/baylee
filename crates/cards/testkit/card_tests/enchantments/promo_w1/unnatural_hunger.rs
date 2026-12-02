//! `cards/1999/src/mmq/unnatural_hunger.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn unnatural_hunger() -> CardIndex {
    card_index("d37a361e-83e8-4f0a-bd09-3135fb918471")
}

/// `Unnatural Hunger` ({3}{B}{B}, Enchantment — Aura):
/// At enchanted creature's controller's upkeep, deals damage equal to that
/// creature's power unless they sacrifice another creature (enchanted creature
/// itself is never offered).
#[test]
fn unnatural_hunger_burns_controller_unless_another_creature_sacrificed() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(), swamp(), swamp(), swamp(), swamp()])
        .battlefield(1, &[earth_elemental(), grizzly_bears()])
        .hand(0, &[unnatural_hunger()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elemental = on_battlefield(&engine, p1, earth_elemental()).unwrap();
    let p1_bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();

    cast_from_hand(&mut engine, p0, unnatural_hunger());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![elemental],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    let aura = on_battlefield(&engine, p0, unnatural_hunger()).unwrap();
    assert_eq!(aura_kit::attached_to(&engine, aura), Some(elemental));

    // P1's first upkeep: decline sacrificing Bears -> P1 takes 4 damage (Earth Elemental's power).
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == p1),
    );
    let Pending::ChooseCards {
        options,
        min,
        max,
        prompt,
        ..
    } = engine.pending().clone()
    else {
        unreachable!()
    };
    assert!(matches!(prompt, ChoicePrompt::CostSacrifice));
    assert_eq!((min, max), (0, 1));
    assert_eq!(
        options,
        vec![p1_bears],
        "enchanted creature cannot be sacrificed to itself"
    );
    engine
        .apply(p1, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p1), 16);
    assert!(on_battlefield(&engine, p1, grizzly_bears()).is_some());

    // P1's next upkeep: sacrifice Bears -> P1 takes 0 damage (stays at 16).
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == p1),
    );
    engine
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: vec![p1_bears],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p1, grizzly_bears()).is_some());
    assert_eq!(life_of(&engine, p1), 16);

    // P1's third upkeep: no other creature left -> automatically deals 4 damage (16 -> 12).
    next_own_main(&mut engine, p1);
    assert_eq!(life_of(&engine, p1), 12);
}
