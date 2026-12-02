//! `Nightmarish End` — `{2}{B}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn nightmarish_end() -> CardIndex {
    card_index("70f5e932-0dc5-4c34-b7be-16cd80ec10b7")
}

/// Oracle: "Target creature gets -X/-X until end of turn, where X is the number of cards in your hand."
#[test]
fn nightmarish_end_gives_minus_x_equal_to_hand_size_on_resolution() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .hand(0, &[nightmarish_end(), plains(), island(), forest()])
        .battlefield(0, &[swamp(), swamp(), swamp()])
        .battlefield(1, &[index::CRAW_WURM])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let wurm = on_battlefield(&engine, p1, index::CRAW_WURM).unwrap();
    assert_eq!(engine.state().zones.list(ZoneLocation::Hand(p0)).len(), 4);

    // Nightmarish End leaves hand on cast, so 3 cards remain in hand at resolution -> -3/-3.
    cast_from_hand(&mut engine, p0, nightmarish_end());
    aim_at(&mut engine, p0, wurm);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, wurm), (3, 1));

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, wurm), (6, 4));
}
