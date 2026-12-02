//! `cards/sorceries/promo_w3/flow_of_ideas.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

// oracle_id = "dd397a32-06b0-4530-b075-412e2881aa53"
fn flow_of_ideas() -> CardIndex {
    card_index("dd397a32-06b0-4530-b075-412e2881aa53")
}

/// `Flow of Ideas` (`{5}{U}`): draws a card for each Island you control,
/// ignoring your non-Island lands and your opponent's Islands.
#[test]
fn flow_of_ideas_draws_equal_to_islands_you_control() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, island())
        .battlefield(
            0,
            &[island(), island(), island(), forest(), forest(), forest()],
        )
        .battlefield(1, &[island(), island()])
        .hand(0, &[flow_of_ideas()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let lib_before = library_size(&engine, p0);
    cast_from_hand(&mut engine, p0, flow_of_ideas());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        3,
        "drew exactly 3 cards for 3 controlled Islands"
    );
    assert_eq!(library_size(&engine, p0), lib_before - 3);
}
