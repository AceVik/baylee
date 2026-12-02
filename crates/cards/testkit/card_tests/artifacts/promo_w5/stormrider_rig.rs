//! `cards/artifacts/.../stormrider_rig.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn stormrider_rig() -> CardIndex {
    card_index("51c7beca-ca19-4a4d-9512-0255146a9cd0")
}

/// Gives `+1/+1`, may auto-attach when a creature you control enters (ignoring
/// opponents' creatures), and Equips for `{2}`.
#[test]
fn stormrider_rig_may_attach_on_your_creature_entry_and_equips() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[stormrider_rig(), forest(), forest(), forest()])
        .battlefield(1, &[forest()])
        .hand(0, &[llanowar_elves(), llanowar_elves()])
        .hand(1, &[llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let rig = on_battlefield(&engine, p0, stormrider_rig()).expect("Stormrider Rig on board");

    // 1. Cast first Llanowar Elves -> Rig triggers, YesNo(true) attaches (+1/+1 -> 2/2).
    let one_land: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(1).collect();
    tap_mana_where(&mut engine, p0, |id| one_land.contains(&id));
    cast_with_floating(&mut engine, p0, llanowar_elves());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    let first = on_battlefield(&engine, p0, llanowar_elves()).expect("first Elf on board");
    assert_eq!(engine.state().object(rig).unwrap().attached_to, Some(first));
    assert_eq!(pt(&engine, first), (2, 2));

    // 2. Opponent creature does not trigger p0's Stormrider Rig.
    reach_their_main_phase(&mut engine, p1);
    tap_all_mana(&mut engine, p1);
    cast_with_floating(&mut engine, p1, llanowar_elves());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().object(rig).unwrap().attached_to, Some(first));

    // 3. Decline second attach on p0 turn, then manually Equip {2}.
    assert!(walk_to_own_main(&mut engine, p0));
    let second_land: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(1).collect();
    tap_mana_where(&mut engine, p0, |id| second_land.contains(&id));
    cast_with_floating(&mut engine, p0, llanowar_elves());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    engine.apply(p0, PlayerAction::YesNo(false)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    let second = all_on_battlefield(&engine, p0, llanowar_elves())
        .into_iter()
        .find(|&id| id != first)
        .expect("second Elf on board");

    let two_lands: Vec<ObjectId> = lands_of(&engine, p0)
        .into_iter()
        .filter(|&id| !is_tapped(&engine, id))
        .take(2)
        .collect();
    tap_mana_where(&mut engine, p0, |id| two_lands.contains(&id));
    activate(&mut engine, p0, stormrider_rig(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![second],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().object(rig).unwrap().attached_to,
        Some(second)
    );
    assert_eq!(pt(&engine, first), (1, 1));
    assert_eq!(pt(&engine, second), (2, 2));
}
