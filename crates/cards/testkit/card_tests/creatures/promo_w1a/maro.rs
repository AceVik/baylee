//! `cards/creatures/promo_w1a/maro.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn maro() -> CardIndex {
    card_index("ef32258a-d567-4fbc-ab85-8c00080f5b36")
}

/// Maro ({2}{G}{G} */* Elemental):
/// "Maro's power and toughness are each equal to the number of cards in your hand."
#[test]
fn maro_tracks_your_hand_size_and_dies_at_zero() {
    let mut e = lk::game(
        SEED,
        &[maro()],
        &[],
        &[forest(), grizzly_bears(), lightning_bolt()],
        &[forest(), forest(), forest(), forest(), forest()],
    );
    let id = lk::obj(&e, lk::P0, maro());
    assert_eq!(
        pt(&e, id),
        (3, 3),
        "3 cards in P0's hand (ignoring P1's 5 cards)"
    );

    play_land(&mut e, lk::P0, forest());
    assert_eq!(pt(&e, id), (2, 2));

    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 2)]);
    lk::cast_at(&mut e, lk::P0, grizzly_bears(), &[], &[]);
    assert_eq!(pt(&e, id), (1, 1));

    // Emptying P0's hand drops Maro to 0/0, killing it via state-based actions.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[], &[lk::P1]);
    assert!(in_graveyard(&e, lk::P0, maro()).is_some());
}
