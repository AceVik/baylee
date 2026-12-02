//! `crates/cards/sets/2019/src/mh1/wrenn_and_six.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("108ae90a-50fa-4cfd-b751-d630e41425fe")
}

#[test]
fn wrenn_and_six_all_three_abilities() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .hand(0, &[card(), forest(), lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let gy_forest = hand_to_graveyard(&mut engine, p0, forest());
    let gy_bolt = hand_to_graveyard(&mut engine, p0, lightning_bolt());

    float_mana(&mut engine, p0, ManaColor::Red, 1);
    float_mana(&mut engine, p0, ManaColor::Green, 1);
    cast_with_floating(&mut engine, p0, card());
    pass_until(&mut engine, stack_is_empty);
    let wrenn = on_battlefield(&engine, p0, card()).expect("Wrenn enters");

    // +1 returns target land card from your graveyard to your hand.
    activate(&mut engine, p0, card(), 0);
    target_objects(&mut engine, p0, &[gy_forest]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().object(gy_forest).unwrap().zone, Zone::Hand);

    // -1 deals 1 damage to any target.
    cross_into_the_next_own_main(&mut engine, p0);
    activate(&mut engine, p0, card(), 1);
    target_player(&mut engine, p0, p1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[1].life, 19);

    // -7 emblem grants retrace to instant and sorcery cards in your graveyard.
    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, wrenn, 4);
    activate(&mut engine, p0, card(), 2);
    pass_until(&mut engine, stack_is_empty);

    float_mana(&mut engine, p0, ManaColor::Red, 1);
    engine
        .apply(p0, PlayerAction::CastSpell { card: gy_bolt })
        .unwrap();
    target_player(&mut engine, p0, p1);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![gy_forest],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[1].life, 16);
    assert_eq!(
        engine.state().object(gy_forest).unwrap().zone,
        Zone::Graveyard
    );
    assert_eq!(
        engine.state().object(gy_bolt).unwrap().zone,
        Zone::Graveyard
    );
}
