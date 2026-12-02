//! `cards/sets/2013/src/gtc/gideon_champion_of_justice.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn gideon_champion_of_justice() -> CardIndex {
    card_index("5843bf12-27db-4e7d-81ee-98874bea72c7")
}

#[test]
fn gideon_champion_of_justice_gains_loyalty_per_opp_creature_animates_and_exiles_all_other() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(7_140, forest())
        .battlefield(0, &[gideon_champion_of_justice(), forest()])
        .battlefield(1, &[gray_ogre(), llanowar_elves(), plains()])
        .hand(0, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let gideon =
        on_battlefield(&engine, p0, gideon_champion_of_justice()).expect("Gideon deployed");

    // +1 puts loyalty equal to creatures target opponent controls (+1 cost + 2 creatures = 7).
    activate(&mut engine, p0, gideon_champion_of_justice(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, gideon, CounterKind::Loyalty), 7);

    // 0 becomes 7/7 Human Soldier creature with indestructible, prevents damage, stays walker.
    cross_into_the_next_own_main(&mut engine, p0);
    activate(&mut engine, p0, gideon_champion_of_justice(), 1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, gideon), (7, 7));
    assert!(keywords(&engine, gideon).contains(KeywordSet::INDESTRUCTIBLE));
    let chars = engine.state().object(gideon).unwrap().characteristics();
    assert!(chars.types.contains(TypeSet::CREATURE));
    assert!(chars.types.contains(TypeSet::PLANESWALKER));
    assert!(
        chars
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::HUMAN)
    );
    assert!(
        chars
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::SOLDIER)
    );

    float_mana(&mut engine, p0, ManaColor::Red, 1);
    cast_from_hand(&mut engine, p0, lightning_bolt());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![gideon],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, gideon, CounterKind::Loyalty), 7);

    // -15 exiles all other permanents.
    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, gideon, 9);
    activate(&mut engine, p0, gideon_champion_of_justice(), 2);
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, gideon_champion_of_justice()).is_some());
    assert!(on_battlefield(&engine, p0, forest()).is_none());
    assert!(on_battlefield(&engine, p1, gray_ogre()).is_none());
    assert!(on_battlefield(&engine, p1, plains()).is_none());
}
