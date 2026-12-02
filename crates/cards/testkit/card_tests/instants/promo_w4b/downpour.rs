//! `Downpour` — `{1}{U}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn downpour() -> CardIndex {
    card_index("78eb5fb1-cb91-4300-9056-4225a416aec0")
}

/// Oracle: "Tap up to three target creatures."
#[test]
fn downpour_taps_up_to_three_chosen_creatures_and_permits_zero() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .hand(0, &[downpour(), downpour()])
        .battlefield(0, &[island(), island(), island(), island()])
        .battlefield(
            1,
            &[
                index::GRIZZLY_BEARS,
                index::HILL_GIANT,
                index::ELITE_VANGUARD,
                index::SAVANNAH_LIONS,
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();
    let vanguard = on_battlefield(&engine, p1, index::ELITE_VANGUARD).unwrap();
    let lions = on_battlefield(&engine, p1, index::SAVANNAH_LIONS).unwrap();

    // First Downpour: choose 0 targets (up to three).
    cast_from_hand(&mut engine, p0, downpour());
    let Pending::ChooseTargets { min, max, .. } = engine.pending().clone() else {
        panic!("expected ChooseTargets");
    };
    assert_eq!((min, max), (0, 3));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    for c in [bears, giant, vanguard, lions] {
        assert!(!is_tapped(&engine, c));
    }

    // Second Downpour: tap 3 of P1's 4 creatures, leaving Savannah Lions untapped.
    cast_from_hand(&mut engine, p0, downpour());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bears, giant, vanguard],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(is_tapped(&engine, bears));
    assert!(is_tapped(&engine, giant));
    assert!(is_tapped(&engine, vanguard));
    assert!(!is_tapped(&engine, lions));
}
