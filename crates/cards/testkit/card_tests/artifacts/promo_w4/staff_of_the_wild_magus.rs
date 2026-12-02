//! `cards/artifacts/.../staff_of_the_wild_magus.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn staff_of_the_wild_magus() -> CardIndex {
    card_index("6bdff38d-0a52-42e5-86ea-edd7029b44f6")
}

/// Gains 1 life whenever you cast a green spell or a Forest you control
/// enters, ignoring opponent spells and Forests.
#[test]
fn staff_of_the_wild_magus_gains_life_for_your_green_spells_and_forests() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[staff_of_the_wild_magus()])
        .battlefield(1, &[forest()])
        .hand(0, &[forest(), llanowar_elves()])
        .hand(1, &[forest(), llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // 1. Your Forest enters (+1 -> 21) and your Llanowar Elves cast (+1 -> 22).
    let _ = play_land(&mut engine, p0, forest());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[0].life, 21);

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, llanowar_elves());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[0].life, 22);

    // 2. Opponent Forest and Llanowar Elves do NOT trigger your Staff.
    reach_their_main_phase(&mut engine, p1);
    let _ = play_land(&mut engine, p1, forest());
    tap_all_mana(&mut engine, p1);
    cast_with_floating(&mut engine, p1, llanowar_elves());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[0].life, 22);
}
