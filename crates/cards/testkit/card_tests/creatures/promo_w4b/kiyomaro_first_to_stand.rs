//! `crates/cards/sets/2005/src/psok/kiyomaro_first_to_stand.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn kiyomaro_first_to_stand() -> CardIndex {
    card_index("340ec369-1761-4134-a96d-5537b4e08703")
}

/// Kiyomaro, First to Stand ({3}{W}{W} */* Legendary Spirit):
/// "Kiyomaro's power and toughness are each equal to the number of cards in
/// your hand."
/// "As long as you have four or more cards in hand, Kiyomaro has vigilance."
/// "Whenever Kiyomaro deals damage, if you have seven or more cards in hand,
/// you gain 7 life."
#[test]
fn kiyomaro_scales_pt_with_hand_and_gains_vigilance_at_four_cards() {
    let mut e = lk::game(
        SEED,
        &[kiyomaro_first_to_stand()],
        &[],
        &[index::DIVINATION, plains(), plains()],
        &[],
    );
    let kiyomaro = lk::obj(&e, lk::P0, kiyomaro_first_to_stand());

    // 3 cards in hand -> 3/3 without Vigilance.
    assert_eq!(pt(&e, kiyomaro), (3, 3));
    assert!(!keywords(&e, kiyomaro).contains(KeywordSet::VIGILANCE));

    // Cast Divination (-1 + 2 = 4 cards in hand) -> 4/4 with Vigilance.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 2)],
    );
    lk::cast_at(&mut e, lk::P0, index::DIVINATION, &[], &[]);
    assert_eq!(hand_size(&e, lk::P0), 4);
    assert_eq!(pt(&e, kiyomaro), (4, 4));
    assert!(keywords(&e, kiyomaro).contains(KeywordSet::VIGILANCE));

    // Attacks without tapping; deals 4 damage, but with < 7 cards gains no life.
    lk::attack(&mut e, &[kiyomaro]);
    assert!(!lk::tapped(&e, kiyomaro));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 16);
    assert_eq!(
        lk::life(&e, lk::P0),
        20,
        "below 7 cards in hand -> no lifegain"
    );
}

#[test]
fn kiyomaro_gains_7_life_when_dealing_damage_with_seven_cards_in_hand() {
    let mut e = lk::game(
        SEED,
        &[kiyomaro_first_to_stand()],
        &[],
        &[
            plains(),
            plains(),
            plains(),
            plains(),
            plains(),
            plains(),
            plains(),
        ],
        &[],
    );
    let kiyomaro = lk::obj(&e, lk::P0, kiyomaro_first_to_stand());
    assert_eq!(pt(&e, kiyomaro), (7, 7));
    assert!(keywords(&e, kiyomaro).contains(KeywordSet::VIGILANCE));

    lk::attack(&mut e, &[kiyomaro]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 13);
    assert_eq!(lk::life(&e, lk::P0), 27, "7+ cards in hand -> gain 7 life");
}
