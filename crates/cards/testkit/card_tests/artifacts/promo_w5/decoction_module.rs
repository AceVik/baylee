//! `cards/artifacts/.../decoction_module.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn decoction_module() -> CardIndex {
    card_index("1daba4f6-2a7d-426a-97d1-0298a7100c45")
}

/// Gives `{E}` whenever a creature you control enters (ignoring opponent's
/// creatures) and `{4}, {T}` bounces target creature you control.
#[test]
fn decoction_module_grants_energy_on_your_creature_etb_and_bounces() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                decoction_module(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
            ],
        )
        .battlefield(1, &[forest()])
        .hand(0, &[llanowar_elves()])
        .hand(1, &[llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // 1. Cast your creature -> +1 {E}.
    let one_land: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(1).collect();
    tap_mana_where(&mut engine, p0, |id| one_land.contains(&id));
    cast_with_floating(&mut engine, p0, llanowar_elves());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[0].energy, 1);

    let elf = on_battlefield(&engine, p0, llanowar_elves()).expect("p0 Elves on board");

    // 2. Opponent's creature entering gives no energy.
    reach_their_main_phase(&mut engine, p1);
    tap_all_mana(&mut engine, p1);
    cast_with_floating(&mut engine, p1, llanowar_elves());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[0].energy, 1);

    // 3. Back on p0's turn: {4}, {T} bounces your own Elves -> replay it for another {E}.
    assert!(walk_to_own_main(&mut engine, p0));
    let four_lands: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(4).collect();
    tap_mana_where(&mut engine, p0, |id| four_lands.contains(&id));
    activate(&mut engine, p0, decoction_module(), 1);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![elf],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_hand(&engine, p0, llanowar_elves()).is_some());

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, llanowar_elves());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[0].energy, 2);
}
