//! `cards/artifacts/.../staff_of_the_flame_magus.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn staff_of_the_flame_magus() -> CardIndex {
    card_index("fc71710a-8294-4370-89da-7ab1c2b38d19")
}

/// Gains 1 life whenever you cast a red spell or a Mountain you control
/// enters, ignoring opponent spells and Mountains.
#[test]
fn staff_of_the_flame_magus_gains_life_for_your_red_spells_and_mountains() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[staff_of_the_flame_magus()])
        .battlefield(1, &[mountain()])
        .hand(0, &[mountain(), lightning_bolt()])
        .hand(1, &[mountain(), lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // 1. Your Mountain enters (+1 -> 21) and your Lightning Bolt cast (+1 -> 22).
    let _ = play_land(&mut engine, p0, mountain());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[0].life, 21);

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
    assert_eq!(engine.state().players[0].life, 22);
    assert_eq!(engine.state().players[1].life, 17);

    // 2. Opponent's Mountain and Bolt (pinging p1 self to keep p0 life unambiguous) ignore Staff.
    reach_their_main_phase(&mut engine, p1);
    let _ = play_land(&mut engine, p1, mountain());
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
    assert_eq!(engine.state().players[0].life, 22);
}
