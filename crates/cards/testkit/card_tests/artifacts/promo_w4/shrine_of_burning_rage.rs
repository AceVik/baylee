//! `cards/artifacts/.../shrine_of_burning_rage.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn shrine_of_burning_rage() -> CardIndex {
    card_index("e2535383-79f5-4900-8dce-227b0b3650c4")
}

/// Gains a charge counter on your upkeep and whenever you cast a red spell
/// (ignoring opponent red spells), then deals that much damage to any target.
#[test]
fn shrine_of_burning_rage_charges_and_burns_any_target_for_charge_count() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                shrine_of_burning_rage(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .battlefield(1, &[mountain()])
        .hand(0, &[lightning_bolt()])
        .hand(1, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let shrine = on_battlefield(&engine, p0, shrine_of_burning_rage()).expect("Shrine on board");

    // 1. Cast your red spell -> +1 charge on cast (even while Bolt targets p1).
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
    assert_eq!(counters_on(&engine, shrine, CounterKind::Charge), 2);
    assert_eq!(engine.state().players[1].life, 17);

    // 2. Opponent red spell does NOT charge your Shrine.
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
                players: vec![p0],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, shrine, CounterKind::Charge), 2);

    // 3. p0 upkeep (+1 -> 3 counters), then {3}, {T}, Sacrifice deals 3 damage to p1.
    assert!(walk_to_own_main(&mut engine, p0));
    assert_eq!(counters_on(&engine, shrine, CounterKind::Charge), 3);

    let three_lands: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(3).collect();
    tap_mana_where(&mut engine, p0, |id| three_lands.contains(&id));
    activate(&mut engine, p0, shrine_of_burning_rage(), 2);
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

    assert_eq!(engine.state().object(shrine).unwrap().zone, Zone::Graveyard);
    assert_eq!(engine.state().players[1].life, 14);
}
