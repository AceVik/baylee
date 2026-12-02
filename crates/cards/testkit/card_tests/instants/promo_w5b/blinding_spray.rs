//! `Blinding Spray` — `{4}{U}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn blinding_spray() -> CardIndex {
    card_index("88ce2017-83a6-4b55-afba-371875bf2172")
}

/// Oracle: "Creatures your opponents control get -4/-0 until end of turn.
/// Draw a card."
#[test]
fn blinding_spray_shrinks_opponents_creatures_power_by_four_and_draws_one() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .hand(0, &[blinding_spray()])
        .battlefield(
            0,
            &[
                island(),
                island(),
                island(),
                island(),
                island(),
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(1, &[index::HILL_GIANT, index::CRAW_WURM])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let own_bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let opp_giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();
    let opp_wurm = on_battlefield(&engine, p1, index::CRAW_WURM).unwrap();
    let lib_before = library_size(&engine, p0);
    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();

    cast_from_hand(&mut engine, p0, blinding_spray());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, own_bears), (2, 2));
    assert_eq!(pt(&engine, opp_giant), (-1, 3));
    assert_eq!(pt(&engine, opp_wurm), (2, 4));
    assert_eq!(library_size(&engine, p0), lib_before - 1);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before
    );

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, opp_giant), (3, 3));
    assert_eq!(pt(&engine, opp_wurm), (6, 4));
}
