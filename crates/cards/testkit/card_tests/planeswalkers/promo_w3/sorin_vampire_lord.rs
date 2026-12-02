//! `crates/cards/sets/2019/src/m20/sorin_vampire_lord.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("753dcc18-3697-49c5-80c6-2d8dc8ee8c9a")
}

#[test]
fn sorin_vampire_lord_all_three_abilities() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[arrogant_vampire()])
        .battlefield(1, &[serra_angel()])
        .hand(0, &[card()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    float_mana(&mut engine, p0, ManaColor::Black, 6);
    cast_with_floating(&mut engine, p0, card());
    pass_until(&mut engine, stack_is_empty);
    let sorin = on_battlefield(&engine, p0, card()).expect("Sorin enters");

    let vamp = on_battlefield(&engine, p0, arrogant_vampire()).expect("vampire");
    activate(&mut engine, p0, card(), 0);
    target_objects(&mut engine, p0, &[vamp]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, vamp), (6, 3));

    cross_into_the_next_own_main(&mut engine, p0);
    activate(&mut engine, p0, card(), 1);
    target_player(&mut engine, p0, p1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[1].life, 16);
    assert_eq!(engine.state().players[0].life, 24);

    // -8 grants Vampires you control "{T}: Gain control of target creature."
    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, sorin, 5);
    activate(&mut engine, p0, card(), 2);
    pass_until(&mut engine, stack_is_empty);

    let granted_idx = match engine.pending() {
        Pending::Priority { legal, .. } => legal
            .abilities
            .iter()
            .find(|&&(src, _)| src == vamp)
            .map(|&(_, idx)| idx)
            .expect("vampire has granted ability"),
        other => panic!("expected priority, got {other:?}"),
    };
    let angel = on_battlefield(&engine, p1, serra_angel()).expect("opp angel");
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: vamp,
                ability_index: granted_idx,
            },
        )
        .unwrap();
    target_objects(&mut engine, p0, &[angel]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().object(angel).unwrap().controller, p0);
}
