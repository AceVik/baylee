#[allow(clippy::wildcard_imports)]
use super::*;

fn ivory_crane_netsuke() -> CardIndex {
    card_index("ab151429-0890-4231-a3a7-34e8455dac70")
}

#[test]
fn ivory_crane_netsuke_gains_four_at_seven_or_more_cards_and_skips_under_seven() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[ivory_crane_netsuke(), mountain()])
        .hand(
            0,
            &[
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Advance from Turn 1 -> P0 Turn 3 upkeep (still 6 cards in hand before draw step) -> 0 life gained.
    assert!(walk_to_own_main(&mut engine, p0));
    assert_eq!(legends_kit::life(&engine, p0), 20);
    // Draw step on Turn 3 brought P0's hand up to 7 cards!
    assert_eq!(engine.state().zones.list(ZoneLocation::Hand(p0)).len(), 7);

    // Pass cleanly on Turn 3 cleanup (7 cards <= max hand size 7), then Turn 5 upkeep has 7 cards -> +4 life!
    assert!(walk_to_own_main(&mut engine, p0));
    assert_eq!(legends_kit::life(&engine, p0), 24);
}
