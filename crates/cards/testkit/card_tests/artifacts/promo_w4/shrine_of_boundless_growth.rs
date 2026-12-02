//! `cards/artifacts/.../shrine_of_boundless_growth.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn shrine_of_boundless_growth() -> CardIndex {
    card_index("6047a38c-ec03-428d-9f4f-15d767f8176e")
}

/// Gains a charge counter on your upkeep and when you cast a green spell
/// (ignoring opponent spells), then sacrifices to add `{C}` per counter.
#[test]
fn shrine_of_boundless_growth_charges_on_upkeep_and_your_green_spells_and_adds_mana() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                shrine_of_boundless_growth(),
                forest(),
                forest(),
                gray_ogre(),
            ],
        )
        .battlefield(1, &[forest()])
        .hand(0, &[giant_growth()])
        .hand(1, &[llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let shrine =
        on_battlefield(&engine, p0, shrine_of_boundless_growth()).expect("Shrine on board");
    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("Gray Ogre on board");

    // 1. Your green spell (+1 charge).
    let one_land: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(1).collect();
    tap_mana_where(&mut engine, p0, |id| one_land.contains(&id));
    cast_with_floating(&mut engine, p0, giant_growth());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![ogre],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, shrine, CounterKind::Charge), 2);

    // 2. Opponent's green spell does NOT add a charge counter.
    reach_their_main_phase(&mut engine, p1);
    tap_all_mana(&mut engine, p1);
    cast_with_floating(&mut engine, p1, llanowar_elves());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, shrine, CounterKind::Charge), 2);

    // 3. Cycle to p0's upkeep (+1 charge -> 3 total), then sacrifice for {C}{C}{C}.
    assert!(walk_to_own_main(&mut engine, p0));
    assert_eq!(counters_on(&engine, shrine, CounterKind::Charge), 3);

    activate(&mut engine, p0, shrine_of_boundless_growth(), 2);
    assert_eq!(engine.state().object(shrine).unwrap().zone, Zone::Graveyard);
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Colorless),
        3
    );
}
