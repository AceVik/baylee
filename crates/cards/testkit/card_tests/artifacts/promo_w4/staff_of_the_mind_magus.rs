//! `cards/artifacts/.../staff_of_the_mind_magus.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn staff_of_the_mind_magus() -> CardIndex {
    card_index("1466687f-cfe1-4e6e-ad8e-dca5e8e4c06d")
}

fn storm_crow() -> CardIndex {
    card_index("000d5588-5a4c-434e-988d-396632ade42c")
}

/// Gains 1 life whenever you cast a blue spell or an Island you control
/// enters, ignoring opponent spells and Islands.
#[test]
fn staff_of_the_mind_magus_gains_life_for_your_blue_spells_and_islands() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[staff_of_the_mind_magus(), island()])
        .battlefield(1, &[island()])
        .hand(0, &[island(), storm_crow()])
        .hand(1, &[island(), storm_crow()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // 1. Your Island enters (+1 -> 21) and your Storm Crow cast (+1 -> 22).
    let _ = play_land(&mut engine, p0, island());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[0].life, 21);

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, storm_crow());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[0].life, 22);

    // 2. Opponent Island and Storm Crow do NOT trigger your Staff.
    reach_their_main_phase(&mut engine, p1);
    let _ = play_land(&mut engine, p1, island());
    tap_all_mana(&mut engine, p1);
    cast_with_floating(&mut engine, p1, storm_crow());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[0].life, 22);
}
