//! `crates/cards/sets/2019/src/m20/chandra_novice_pyromancer.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("882619f7-69b4-4ce0-be4e-1e34e608f925")
}

#[test]
fn chandra_novice_pyromancer_all_three_abilities() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[earth_elemental(), gray_ogre()])
        .hand(0, &[card()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    float_mana(&mut engine, p0, ManaColor::Red, 4);
    cast_with_floating(&mut engine, p0, card());
    pass_until(&mut engine, stack_is_empty);

    let elem = on_battlefield(&engine, p0, earth_elemental()).expect("elemental");
    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("ogre");
    activate(&mut engine, p0, card(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, elem), (6, 5));
    assert_eq!(pt(&engine, ogre), (2, 2));

    cross_into_the_next_own_main(&mut engine, p0);
    let red_before = engine.state().players[0]
        .mana_pool
        .available(ManaColor::Red);
    activate(&mut engine, p0, card(), 1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Red),
        red_before + 2
    );

    cross_into_the_next_own_main(&mut engine, p0);
    activate(&mut engine, p0, card(), 2);
    target_player(&mut engine, p0, p1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[1].life, 18);
}
