//! Tests for `Training Grounds` (`8de3eabe-9a8f-4865-beef-a4888c081d39`).
use super::*;

fn training_grounds() -> CardIndex {
    card_index("8de3eabe-9a8f-4865-beef-a4888c081d39")
}

#[test]
fn training_grounds_reduces_activation_costs_but_not_below_one() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(649, island())
        .battlefield(
            0,
            &[
                training_grounds(),
                azure_mage(),
                hexdrinker(),
                island(),
                island(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let snake = on_battlefield(&engine, p0, hexdrinker()).unwrap();
    let hand_before = w6_hand_count(&engine, p0);

    // Azure Mage ({3}{U}) costs only {1}{U} with Training Grounds.
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, azure_mage(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(w6_hand_count(&engine, p0), hand_before + 1);

    // With 0 mana left, Hexdrinker's {1} ability cannot be reduced below 1.
    let Pending::Priority { legal, .. } = engine.pending() else {
        panic!("expected priority")
    };
    assert!(!legal.abilities.iter().any(|(id, _)| *id == snake));
}
