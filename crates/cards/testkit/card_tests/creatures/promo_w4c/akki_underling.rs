//! Akki Underling — {1}{R} — Creature — Goblin Warrior (2/1)
//! "As long as you have seven or more cards in hand, this creature gets +2/+1 and has
//!  first strike."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn akki_underling() -> CardIndex {
    card_index("91f95d83-3637-4cf8-af6c-56bc4e4b2591")
}

fn ornithopter() -> CardIndex {
    card_index("a3a98bc9-caa0-49b7-951c-fe4e4f54e4ba")
}

#[test]
fn akki_underling_gets_plus_2_1_and_first_strike_with_seven_or_more_cards_in_hand() {
    let mut e = lk::game(
        1,
        &[akki_underling()],
        &[],
        &[
            ornithopter(),
            mountain(),
            mountain(),
            mountain(),
            mountain(),
            mountain(),
            mountain(),
        ],
        &[],
    );
    let underling = lk::obj(&e, lk::P0, akki_underling());
    assert_eq!(pt(&e, underling), (4, 2));
    assert!(keywords(&e, underling).contains(KeywordSet::FIRST_STRIKE));

    cast_with_floating(&mut e, lk::P0, ornithopter());
    lk::settle(&mut e);
    assert_eq!(e.state().zones.list(ZoneLocation::Hand(lk::P0)).len(), 6);
    assert_eq!(pt(&e, underling), (2, 1));
    assert!(!keywords(&e, underling).contains(KeywordSet::FIRST_STRIKE));
}
