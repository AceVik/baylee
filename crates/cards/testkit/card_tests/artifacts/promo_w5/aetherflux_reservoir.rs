//! `cards/artifacts/.../aetherflux_reservoir.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn aetherflux_reservoir() -> CardIndex {
    card_index("5f15125e-ae89-471e-b055-226a783bc7c1")
}

/// Gains life equal to spells cast this turn each time you cast a spell, and
/// lets you pay 50 life to deal 50 damage to any target.
#[test]
fn aetherflux_reservoir_gains_scaling_life_and_pays_fifty_life_to_burn() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[aetherflux_reservoir(), mountain(), mountain()])
        .hand(0, &[lightning_bolt(), lightning_bolt()])
        .life(0, 52)
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // 1. First spell cast this turn: +1 life (52 -> 53); Bolt deals 3 to p1.
    let one_land: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(1).collect();
    tap_mana_where(&mut engine, p0, |id| one_land.contains(&id));
    cast_with_floating(&mut engine, p0, lightning_bolt());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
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
    assert_eq!(engine.state().players[0].life, 53);
    assert_eq!(engine.state().players[1].life, 17);

    // 2. Second spell cast this turn: +2 life (53 -> 55); Bolt deals 3 to p1.
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, lightning_bolt());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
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
    assert_eq!(engine.state().players[0].life, 55);
    assert_eq!(engine.state().players[1].life, 14);

    // 3. Pay 50 life (55 -> 5) to deal 50 damage to p1.
    activate(&mut engine, p0, aetherflux_reservoir(), 1);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| matches!(e.pending(), Pending::GameOver(_)));
    assert_eq!(engine.state().players[0].life, 5);
    assert_eq!(engine.state().players[1].life, -36);
}
