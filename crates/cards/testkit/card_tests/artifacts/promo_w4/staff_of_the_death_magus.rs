//! `cards/artifacts/.../staff_of_the_death_magus.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn staff_of_the_death_magus() -> CardIndex {
    card_index("c3fda16e-fd56-434e-91ac-561ae0482f43")
}

/// Gains 1 life whenever you cast a black spell or a Swamp you control
/// enters, ignoring opponent spells and Swamps.
#[test]
fn staff_of_the_death_magus_gains_life_for_your_black_spells_and_swamps() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[staff_of_the_death_magus()])
        .battlefield(1, &[swamp()])
        .hand(0, &[swamp(), dark_ritual()])
        .hand(1, &[swamp(), dark_ritual()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // 1. Your Swamp enters (+1 life -> 21) and your black spell Dark Ritual (+1 life -> 22).
    let _ = play_land(&mut engine, p0, swamp());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[0].life, 21);

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, dark_ritual());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[0].life, 22);

    // 2. Opponent Swamp and black spell must NOT trigger your Staff.
    reach_their_main_phase(&mut engine, p1);
    let _ = play_land(&mut engine, p1, swamp());
    tap_all_mana(&mut engine, p1);
    cast_with_floating(&mut engine, p1, dark_ritual());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[0].life, 22);
    assert_eq!(engine.state().players[1].life, 20);
}
