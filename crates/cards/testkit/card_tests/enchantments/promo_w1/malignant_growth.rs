//! `cards/1997/src/mir/malignant_growth.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn malignant_growth() -> CardIndex {
    card_index("b3235d21-ce52-4a99-a2fe-99b0fe7cc8bc")
}

/// `Malignant Growth` ({3}{G}{U}, Enchantment):
/// Cumulative upkeep {1}; upkeep puts a growth counter on it; each opponent's
/// draw step draws 1 extra card per growth counter and takes that much damage.
#[test]
fn malignant_growth_scales_opponent_extra_draws_and_damage_with_growth_counters() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest(), forest(), forest(), island()])
        .hand(0, &[malignant_growth()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, malignant_growth());
    pass_until(&mut engine, stack_is_empty);
    let growth = on_battlefield(&engine, p0, malignant_growth()).unwrap();
    let forests = all_on_battlefield(&engine, p0, forest());

    // Turn 1: P1's first draw step happens with 0 growth counters (only normal draw, 0 dmg).
    let p1_lib_turn1 = library_size(&engine, p1);
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(library_size(&engine, p1), p1_lib_turn1 - 1);
    assert_eq!(life_of(&engine, p1), 20);

    // P0's turn 2 upkeep: pay cumulative upkeep {1}, growth counters reach 1.
    let mana1 = remora_upkeep_question(&mut engine, p0);
    assert_eq!(mana1, 1);
    assert_eq!(age_counters(&engine, growth), 1);
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    if engine.payment_window().is_some() {
        tap_mana_where(&mut engine, p0, |id| id == forests[0]);
        if engine.payment_window().is_some() {
            engine.apply(p0, PlayerAction::PassPriority).unwrap();
        }
    }
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, growth, counters::GROWTH), 1);

    // P1's draw step: 1 normal + 1 extra draw = 2 cards drawn, 1 damage ("this way").
    let p1_lib_turn2 = library_size(&engine, p1);
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(library_size(&engine, p1), p1_lib_turn2 - 2);
    assert_eq!(life_of(&engine, p1), 19);

    // P0's turn 3 upkeep: pay cumulative upkeep {2}, growth counters reach 2.
    let mana2 = remora_upkeep_question(&mut engine, p0);
    assert_eq!(mana2, 2);
    assert_eq!(age_counters(&engine, growth), 2);
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    if engine.payment_window().is_some() {
        tap_mana_where(&mut engine, p0, |id| id == forests[0] || id == forests[1]);
        if engine.payment_window().is_some() {
            engine.apply(p0, PlayerAction::PassPriority).unwrap();
        }
    }
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, growth, counters::GROWTH), 2);

    let p1_lib_turn3 = library_size(&engine, p1);
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(library_size(&engine, p1), p1_lib_turn3 - 3);
    assert_eq!(life_of(&engine, p1), 17);

    // Turn 4 upkeep: decline {3} -> sacrificed; opponent's next draw returns to normal.
    let mana3 = remora_upkeep_question(&mut engine, p0);
    assert_eq!(mana3, 3);
    engine.apply(p0, PlayerAction::YesNo(false)).unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p0, malignant_growth()).is_some());

    let p1_lib_turn4 = library_size(&engine, p1);
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(library_size(&engine, p1), p1_lib_turn4 - 1);
    assert_eq!(life_of(&engine, p1), 17);
}
