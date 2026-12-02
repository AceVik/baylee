//! `cards/artifacts/.../prism_ring.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn prism_ring() -> CardIndex {
    card_index("129ee7d6-e3df-40ef-9502-7aad10183031")
}

/// Choosing a color on entry gains 1 life whenever you cast a spell of that
/// color (ignoring other colors and opponent spells).
#[test]
fn prism_ring_gains_life_only_on_your_spells_of_chosen_color() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(), mountain(), forest(), plains()])
        .battlefield(1, &[mountain()])
        .hand(0, &[prism_ring(), lightning_bolt(), llanowar_elves()])
        .hand(1, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Cast Prism Ring ({1}) and choose Red.
    let one_land: Vec<ObjectId> = lands_of(&engine, p0)
        .into_iter()
        .filter(|&id| {
            engine
                .state()
                .object(id)
                .is_some_and(|o| o.card.is_some_and(|c| c.index == plains()))
        })
        .take(1)
        .collect();
    tap_mana_where(&mut engine, p0, |id| one_land.contains(&id));
    cast_with_floating(&mut engine, p0, prism_ring());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    engine
        .apply(p0, PlayerAction::ChooseColor(ManaColor::Red))
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // 1. Your green spell (Llanowar Elves) gains 0 life.
    let forest_land: Vec<ObjectId> = lands_of(&engine, p0)
        .into_iter()
        .filter(|&id| {
            engine
                .state()
                .object(id)
                .is_some_and(|o| o.card.is_some_and(|c| c.index == forest()))
        })
        .take(1)
        .collect();
    tap_mana_where(&mut engine, p0, |id| forest_land.contains(&id));
    cast_with_floating(&mut engine, p0, llanowar_elves());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[0].life, 20);

    // 2. Your red spell (Lightning Bolt targeting p1) gains +1 life -> 21.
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
    assert_eq!(engine.state().players[0].life, 21);

    // 3. Opponent's red spell (Lightning Bolt targeting p1) gives p0 0 life.
    reach_their_main_phase(&mut engine, p1);
    tap_all_mana(&mut engine, p1);
    cast_with_floating(&mut engine, p1, lightning_bolt());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[0].life, 21);
}
