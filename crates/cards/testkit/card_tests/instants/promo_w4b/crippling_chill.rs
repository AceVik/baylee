//! `Crippling Chill` — `{2}{U}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn crippling_chill() -> CardIndex {
    card_index("4459117a-d11c-44f4-9aac-caefc5b2d6f2")
}

/// Oracle: "Tap target creature. It doesn't untap during its controller's next
/// untap step. Draw a card."
#[test]
fn crippling_chill_taps_target_skips_one_untap_step_and_draws_a_card() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .hand(0, &[crippling_chill()])
        .battlefield(0, &[island(), island(), island()])
        .battlefield(1, &[index::HILL_GIANT])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();
    let lib_before = library_size(&engine, p0);
    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();

    cast_from_hand(&mut engine, p0, crippling_chill());
    aim_at(&mut engine, p0, giant);
    pass_until(&mut engine, stack_is_empty);

    assert!(is_tapped(&engine, giant));
    assert_eq!(library_size(&engine, p0), lib_before - 1);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before
    );

    // P1's first untap step skips untapping Hill Giant.
    reach_their_main_phase(&mut engine, p1);
    assert!(
        is_tapped(&engine, giant),
        "Hill Giant stayed tapped during P1's next untap step"
    );

    // On P1's second turn, Hill Giant untaps normally.
    partials_w1b_kit::walk_to_next_own_main(&mut engine, p1);
    assert!(!is_tapped(&engine, giant));
}
