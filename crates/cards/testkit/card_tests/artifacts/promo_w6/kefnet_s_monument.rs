//! Kefnet's Monument behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn kefnet_s_monument() -> CardIndex {
    card_index("b6294891-79e6-4f2a-a82d-6cffce968356")
}

#[test]
fn kefnets_monument_discounts_blue_creatures_and_freezes_opponent_creature() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(
            0,
            &[kefnet_s_monument(), island(), island(), island(), island()],
        )
        .battlefield(1, &[hill_giant()])
        .hand(0, &[air_elemental()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let opp_giant = on_battlefield(&engine, p1, hill_giant()).expect("Hill Giant on board");
    tap_creature_for_test(&mut engine, p0, opp_giant);

    // Air Elemental ({3}{U}{U}) costs only {2}{U}{U} with Kefnet's Monument.
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, air_elemental());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![opp_giant],
                players: Vec::new(),
            },
        )
        .expect("target opponent creature");
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, air_elemental()).is_some());
    assert!(is_tapped(&engine, opp_giant));

    reach_their_main_phase(&mut engine, p1);
    assert!(
        is_tapped(&engine, opp_giant),
        "target creature does not untap during opponent next untap step"
    );
}

fn tap_creature_for_test(engine: &mut Engine<RegistryLookup>, seat: PlayerId, creature: ObjectId) {
    engine
        .dev_state_mut(seat)
        .expect("dev state")
        .object_mut(creature)
        .expect("target creature")
        .status
        .insert(Status::TAPPED);
}
