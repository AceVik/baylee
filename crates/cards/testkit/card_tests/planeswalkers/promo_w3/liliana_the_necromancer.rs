//! `crates/cards/sets/2018/src/m19/liliana_the_necromancer.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("f3ad60a6-05d0-48a1-a804-7900d306d613")
}

#[test]
fn liliana_the_necromancer_all_three_abilities() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(1, &[serra_angel(), llanowar_elves()])
        .hand(0, &[card(), gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let gy_ogre = hand_to_graveyard(&mut engine, p0, gray_ogre());
    float_mana(&mut engine, p0, ManaColor::Black, 5);
    cast_with_floating(&mut engine, p0, card());
    pass_until(&mut engine, stack_is_empty);
    let liliana = on_battlefield(&engine, p0, card()).expect("Liliana enters");

    activate(&mut engine, p0, card(), 0);
    target_player(&mut engine, p0, p1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[1].life, 18);

    cross_into_the_next_own_main(&mut engine, p0);
    activate(&mut engine, p0, card(), 1);
    target_objects(&mut engine, p0, &[gy_ogre]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().object(gy_ogre).unwrap().zone, Zone::Hand);

    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, liliana, 3);
    let angel = on_battlefield(&engine, p1, serra_angel()).expect("opp angel");
    let elf = on_battlefield(&engine, p1, llanowar_elves()).expect("opp elf");
    activate(&mut engine, p0, card(), 2);
    target_objects(&mut engine, p0, &[angel, elf]);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![angel, elf],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine.state().object(angel).unwrap().zone,
        Zone::Battlefield
    );
    assert_eq!(engine.state().object(angel).unwrap().controller, p0);
    assert_eq!(engine.state().object(elf).unwrap().controller, p0);
}
