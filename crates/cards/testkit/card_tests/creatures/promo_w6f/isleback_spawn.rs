//! `cards/creatures/promo_w6f/isleback_spawn.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn isleback_spawn() -> CardIndex {
    card_index("05ad7ec4-f48d-4cbe-be58-f871dc19702b")
}

/// Isleback Spawn ({5}{U}{U} 4/8 Kraken):
/// "Shroud"
/// "This creature gets +4/+8 as long as a library has twenty or fewer cards in it."
#[test]
fn isleback_spawn_has_shroud_and_grows_when_any_library_reaches_twenty_cards() {
    let mut e = lk::game(SEED, &[isleback_spawn()], &[], &[unsummon()], &[]);
    let spawn = lk::obj(&e, lk::P0, isleback_spawn());

    assert!(keywords(&e, spawn).contains(KeywordSet::SHROUD));
    assert_eq!(pt(&e, spawn), (4, 8));

    // Shroud prevents targeting Isleback Spawn even with your own Unsummon.
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    assert!(
        !lk::castable(&e, lk::P0, unsummon()),
        "no legal creature target when only Isleback Spawn (shroud) is on board"
    );

    // Trim opponent's 60-card library down to 21 cards: still 4/8.
    let to_21 = library_size(&e, lk::P1) - 21;
    seed_graveyard(&mut e, lk::P1, to_21);
    assert_eq!(library_size(&e, lk::P1), 21);
    assert_eq!(pt(&e, spawn), (4, 8));

    // One more card out -> 20 cards in opponent's library -> +4/+8 (8/16).
    seed_graveyard(&mut e, lk::P1, 1);
    assert_eq!(library_size(&e, lk::P1), 20);
    assert_eq!(pt(&e, spawn), (8, 16));
}
