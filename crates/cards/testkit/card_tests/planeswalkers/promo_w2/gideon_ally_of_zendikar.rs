//! `cards/sets/2015/src/bfz/gideon_ally_of_zendikar.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn gideon_ally_of_zendikar() -> CardIndex {
    card_index("51eae7ff-fed9-4afe-8053-7690379449dd")
}

#[test]
fn gideon_ally_of_zendikar_animates_with_prevention_makes_knight_and_emblem_anthens() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(7_130, forest())
        .battlefield(0, &[gideon_ally_of_zendikar()])
        .battlefield(1, &[gray_ogre()])
        .hand(0, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let gideon = on_battlefield(&engine, p0, gideon_ally_of_zendikar()).expect("Gideon deployed");
    let opp_ogre = on_battlefield(&engine, p1, gray_ogre()).expect("ogre deployed");

    // 0 creates a 2/2 white Knight Ally creature token.
    activate(&mut engine, p0, gideon_ally_of_zendikar(), 1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, gideon, CounterKind::Loyalty), 4);
    let knight = tokens_of(&engine, p0)[0];
    assert_eq!(pt(&engine, knight), (2, 2));
    let k_chars = engine.state().object(knight).unwrap().characteristics();
    assert!(
        k_chars
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::KNIGHT)
    );
    assert!(
        k_chars
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::ALLY)
    );

    // +1 animates Gideon into an indestructible 5/5 creature + prevents all damage to him.
    cross_into_the_next_own_main(&mut engine, p0);
    activate(&mut engine, p0, gideon_ally_of_zendikar(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, gideon, CounterKind::Loyalty), 5);
    assert_eq!(pt(&engine, gideon), (5, 5));
    assert!(keywords(&engine, gideon).contains(KeywordSet::INDESTRUCTIBLE));
    let g_chars = engine.state().object(gideon).unwrap().characteristics();
    assert!(g_chars.types.contains(TypeSet::CREATURE));
    assert!(g_chars.types.contains(TypeSet::PLANESWALKER));
    assert!(
        g_chars
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::ALLY)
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
    assert_eq!(counters_on(&engine, gideon, CounterKind::Loyalty), 5);

    reach_their_main_phase(&mut engine, p1);
    assert!(!types(&engine, gideon).contains(TypeSet::CREATURE));

    // -4 creates a +1/+1 emblem for your creatures only.
    cross_into_the_next_own_main(&mut engine, p0);
    activate(&mut engine, p0, gideon_ally_of_zendikar(), 2);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, knight), (3, 3));
    assert_eq!(pt(&engine, opp_ogre), (2, 2));
}
