//! `Frost Breath` — `{2}{U}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn frost_breath() -> CardIndex {
    card_index("382097b3-f753-493c-bde4-101c0538feb4")
}

/// Oracle: "Tap up to two target creatures. Those creatures don't untap during
/// their controller's next untap step."
#[test]
fn frost_breath_taps_up_to_two_and_keeps_both_tapped_across_one_untap_step() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .hand(0, &[frost_breath()])
        .battlefield(0, &[island(), island(), island()])
        .battlefield(
            1,
            &[
                index::GRIZZLY_BEARS,
                index::HILL_GIANT,
                index::SAVANNAH_LIONS,
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();
    let lions = on_battlefield(&engine, p1, index::SAVANNAH_LIONS).unwrap();

    cast_from_hand(&mut engine, p0, frost_breath());
    let Pending::ChooseTargets { min, max, .. } = engine.pending().clone() else {
        panic!("expected ChooseTargets");
    };
    assert_eq!((min, max), (0, 2));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bears, giant],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(is_tapped(&engine, bears));
    assert!(is_tapped(&engine, giant));
    assert!(!is_tapped(&engine, lions));

    // P1's first untap step leaves Bears and Giant tapped.
    reach_their_main_phase(&mut engine, p1);
    assert!(is_tapped(&engine, bears));
    assert!(is_tapped(&engine, giant));

    // P1's second untap step untaps both normally.
    partials_w1b_kit::walk_to_next_own_main(&mut engine, p1);
    assert!(!is_tapped(&engine, bears));
    assert!(!is_tapped(&engine, giant));
}
