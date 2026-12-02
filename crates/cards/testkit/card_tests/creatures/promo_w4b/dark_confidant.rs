//! `crates/cards/sets/2005/src/rav/dark_confidant.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn dark_confidant() -> CardIndex {
    card_index("2068185c-1b50-47d0-aa3f-bf505d199428")
}

/// Dark Confidant ({1}{B} 2/1 Human Wizard):
/// "At the beginning of your upkeep, reveal the top card of your library and
/// put that card into your hand. You lose life equal to its mana value."
#[test]
fn dark_confidant_puts_top_card_into_hand_and_loses_life_equal_to_mv() {
    // Backing library is all Hill Giant (MV 4).
    let mut e = Duel::new(SEED, index::HILL_GIANT)
        .battlefield(0, &[dark_confidant()])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, lk::P0);

    assert_eq!(hand_size(&e, lk::P0), 1);
    assert!(in_hand(&e, lk::P0, index::HILL_GIANT).is_some());
    assert_eq!(lk::life(&e, lk::P0), 16, "lost 4 life for MV 4 Hill Giant");
}

#[test]
fn dark_confidant_loses_zero_life_for_revealed_land() {
    // Backing library is all Swamp (MV 0).
    let mut e = Duel::new(SEED, swamp())
        .battlefield(0, &[dark_confidant()])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, lk::P0);

    assert_eq!(hand_size(&e, lk::P0), 1);
    assert!(in_hand(&e, lk::P0, swamp()).is_some());
    assert_eq!(lk::life(&e, lk::P0), 20, "MV 0 land causes 0 life loss");
}
