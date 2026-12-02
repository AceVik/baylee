//! `cards/artifacts/.../staff_of_the_sun_magus.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn staff_of_the_sun_magus() -> CardIndex {
    card_index("bd8bc927-e50a-4fab-9803-0602a841c7c2")
}

fn benalish_hero() -> CardIndex {
    card_index("4c81cfb7-8765-4e28-ae33-4287fa9a86cc")
}

/// Gains 1 life whenever you cast a white spell or a Plains you control
/// enters, ignoring opponent spells and Plains.
#[test]
fn staff_of_the_sun_magus_gains_life_for_your_white_spells_and_plains() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[staff_of_the_sun_magus()])
        .battlefield(1, &[plains()])
        .hand(0, &[plains(), benalish_hero()])
        .hand(1, &[plains(), benalish_hero()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // 1. Your Plains enters (+1 -> 21) and your Benalish Hero cast (+1 -> 22).
    let _ = play_land(&mut engine, p0, plains());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[0].life, 21);

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, benalish_hero());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[0].life, 22);

    // 2. Opponent Plains and Benalish Hero do NOT trigger your Staff.
    reach_their_main_phase(&mut engine, p1);
    let _ = play_land(&mut engine, p1, plains());
    tap_all_mana(&mut engine, p1);
    cast_with_floating(&mut engine, p1, benalish_hero());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[0].life, 22);
}
