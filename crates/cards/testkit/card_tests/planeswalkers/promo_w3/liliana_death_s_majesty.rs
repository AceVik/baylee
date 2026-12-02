//! `crates/cards/sets/2017/src/akh/liliana_death_s_majesty.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("7fca595e-1902-40fd-a359-622caa612b6a")
}

#[test]
fn liliana_death_s_majesty_all_three_abilities() {
    use baylee_core::color::Color;
    use baylee_core::generated::subtypes::creature;

    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(1, &[serra_angel()])
        .hand(0, &[card(), gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let gy_ogre = hand_to_graveyard(&mut engine, p0, gray_ogre());
    float_mana(&mut engine, p0, ManaColor::Black, 5);
    cast_with_floating(&mut engine, p0, card());
    pass_until(&mut engine, stack_is_empty);
    let liliana = on_battlefield(&engine, p0, card()).expect("Liliana enters");

    let lib_before = library_size(&engine, p0);
    activate(&mut engine, p0, card(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(library_size(&engine, p0), lib_before - 2);
    assert_eq!(tokens_of(&engine, p0).len(), 1);
    let zombie = tokens_of(&engine, p0)[0];
    assert_eq!(pt(&engine, zombie), (2, 2));

    cross_into_the_next_own_main(&mut engine, p0);
    activate(&mut engine, p0, card(), 1);
    target_objects(&mut engine, p0, &[gy_ogre]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine.state().object(gy_ogre).unwrap().zone,
        Zone::Battlefield
    );
    let chars = engine.state().object(gy_ogre).unwrap().characteristics();
    assert!(chars.colors.contains(Color::Black));
    assert!(chars.colors.contains(Color::Red));
    assert!(chars.subtypes.contains(creature::ZOMBIE));

    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, liliana, 4);
    let angel = on_battlefield(&engine, p1, serra_angel()).expect("opp angel");
    activate(&mut engine, p0, card(), 2);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().object(angel).unwrap().zone, Zone::Graveyard);
    assert_eq!(
        engine.state().object(zombie).unwrap().zone,
        Zone::Battlefield
    );
    assert_eq!(
        engine.state().object(gy_ogre).unwrap().zone,
        Zone::Battlefield
    );
}
