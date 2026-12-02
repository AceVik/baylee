//! `cards/creatures/promo_w1a/sylvan_yeti.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn sylvan_yeti() -> CardIndex {
    card_index("6493960b-4bbb-4ef0-8efb-abb122b1697d")
}

/// Sylvan Yeti ({2}{G}{G} */4 Yeti):
/// "Sylvan Yeti's power is equal to the number of cards in your hand."
#[test]
fn sylvan_yeti_power_tracks_your_hand_size_while_toughness_stays_four() {
    let mut e = lk::game(
        SEED,
        &[sylvan_yeti()],
        &[],
        &[forest(), grizzly_bears(), lightning_bolt()],
        &[forest(), forest(), forest(), forest(), forest()],
    );
    let yeti = lk::obj(&e, lk::P0, sylvan_yeti());
    assert_eq!(
        pt(&e, yeti),
        (3, 4),
        "power equals P0's hand size (3), ignoring P1's 5 cards; toughness is 4"
    );

    play_land(&mut e, lk::P0, forest());
    assert_eq!(pt(&e, yeti), (2, 4));

    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 2)]);
    lk::cast_at(&mut e, lk::P0, grizzly_bears(), &[], &[]);
    assert_eq!(pt(&e, yeti), (1, 4));

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[], &[lk::P1]);
    assert_eq!(pt(&e, yeti), (0, 4));
    assert!(on_battlefield(&e, lk::P0, sylvan_yeti()).is_some());
}
