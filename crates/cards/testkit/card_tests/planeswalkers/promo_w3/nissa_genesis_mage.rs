//! `crates/cards/sets/2017/src/hou/nissa_genesis_mage.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("ac905661-37c4-495a-ac76-96032c23a144")
}

#[test]
fn nissa_genesis_mage_all_three_abilities() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[llanowar_elves(), gray_ogre(), forest(), plains()])
        .hand(0, &[card(), serra_angel(), island()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elf = on_battlefield(&engine, p0, llanowar_elves()).expect("elf");
    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("ogre");
    let my_forest = on_battlefield(&engine, p0, forest()).expect("forest");
    let my_plains = on_battlefield(&engine, p0, plains()).expect("plains");
    for perm in [elf, ogre, my_forest, my_plains] {
        engine.dev_state_mut(p0).unwrap().set_tapped(perm, true);
    }

    float_mana(&mut engine, p0, ManaColor::Green, 7);
    cast_with_floating(&mut engine, p0, card());
    pass_until(&mut engine, stack_is_empty);
    let nissa = on_battlefield(&engine, p0, card()).expect("Nissa enters");

    activate(&mut engine, p0, card(), 0);
    target_objects(&mut engine, p0, &[elf, ogre]);
    target_objects(&mut engine, p0, &[my_forest, my_plains]);
    pass_until(&mut engine, stack_is_empty);
    assert!(!is_tapped(&engine, elf));
    assert!(!is_tapped(&engine, ogre));
    assert!(!is_tapped(&engine, my_forest));
    assert!(!is_tapped(&engine, my_plains));

    cross_into_the_next_own_main(&mut engine, p0);
    activate(&mut engine, p0, card(), 1);
    target_objects(&mut engine, p0, &[elf]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, elf), (6, 6));

    cross_into_the_next_own_main(&mut engine, p0);
    let top_angel = hand_to_library_top(&mut engine, p0, serra_angel());
    let top_island = hand_to_library_top(&mut engine, p0, island());
    add_loyalty(&mut engine, p0, nissa, 6);
    activate(&mut engine, p0, card(), 2);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![top_angel, top_island],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine.state().object(top_angel).unwrap().zone,
        Zone::Battlefield
    );
    assert_eq!(
        engine.state().object(top_island).unwrap().zone,
        Zone::Battlefield
    );
}
