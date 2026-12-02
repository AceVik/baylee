//! `crates/cards/sets/2002/src/tor/krosan_restorer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn krosan_restorer() -> CardIndex {
    card_index("ea845951-0158-4646-acd9-3b0b28da40b1")
}

/// Krosan Restorer ({2}{G} 1/2 Human Druid):
/// "{T}: Untap target land."
/// "Threshold — {T}: Untap up to three target lands. Activate only if there are
/// seven or more cards in your graveyard."
#[test]
fn krosan_restorer_untaps_one_land_normally_and_up_to_three_at_threshold() {
    // Below threshold (6 cards in graveyard): ability 0 untaps one land, ability 1 is withheld.
    let mut e = lk::game(
        SEED,
        &[krosan_restorer(), forest(), island(), plains()],
        &[],
        &[],
        &[],
    );
    seed_graveyard(&mut e, lk::P0, 6);
    assert!(lk::offered(&e, krosan_restorer(), lk::P0, 0));
    assert!(
        !lk::offered(&e, krosan_restorer(), lk::P0, 1),
        "threshold ability is withheld with 6 cards in graveyard"
    );

    let f = lk::obj(&e, lk::P0, forest());
    let i = lk::obj(&e, lk::P0, island());
    let p = lk::obj(&e, lk::P0, plains());
    tap_all_mana(&mut e, lk::P0);
    assert!(lk::tapped(&e, f) && lk::tapped(&e, i) && lk::tapped(&e, p));

    lk::use_ability(&mut e, lk::P0, krosan_restorer(), 0, &[f], &[]);
    assert!(!lk::tapped(&e, f), "target land untapped");
    assert!(lk::tapped(&e, i) && lk::tapped(&e, p));

    // At threshold (7 cards in graveyard): ability 1 untaps up to three target lands.
    let mut e_th = lk::game(
        SEED,
        &[krosan_restorer(), forest(), island(), plains()],
        &[],
        &[],
        &[],
    );
    seed_graveyard(&mut e_th, lk::P0, 7);
    assert!(lk::offered(&e_th, krosan_restorer(), lk::P0, 1));

    let f2 = lk::obj(&e_th, lk::P0, forest());
    let i2 = lk::obj(&e_th, lk::P0, island());
    let p2 = lk::obj(&e_th, lk::P0, plains());
    tap_all_mana(&mut e_th, lk::P0);
    lk::use_ability(&mut e_th, lk::P0, krosan_restorer(), 1, &[f2, i2, p2], &[]);

    assert!(!lk::tapped(&e_th, f2));
    assert!(!lk::tapped(&e_th, i2));
    assert!(!lk::tapped(&e_th, p2));
}
