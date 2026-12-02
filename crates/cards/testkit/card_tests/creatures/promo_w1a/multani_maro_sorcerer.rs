//! `cards/creatures/promo_w1a/multani_maro_sorcerer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn multani_maro_sorcerer() -> CardIndex {
    card_index("bce5b327-7da1-4136-b76f-069e2fef5d2a")
}

/// Multani, Maro-Sorcerer ({4}{G}{G} */* Legendary Elemental Sorcerer):
/// "Shroud (This creature can't be the target of spells or abilities.)
/// Multani's power and toughness are each equal to the total number of cards
/// in all players' hands."
#[test]
fn multani_counts_all_hands_and_has_shroud_even_from_controller() {
    let mut e = lk::game(
        SEED,
        &[multani_maro_sorcerer(), grizzly_bears()],
        &[],
        &[forest(), lightning_bolt()],
        &[forest(), forest(), forest()],
    );
    let multani = lk::obj(&e, lk::P0, multani_maro_sorcerer());
    let bears = lk::obj(&e, lk::P0, grizzly_bears());
    assert!(keywords(&e, multani).contains(KeywordSet::SHROUD));
    assert_eq!(
        pt(&e, multani),
        (5, 5),
        "2 cards in P0's hand + 3 cards in P1's hand"
    );

    play_land(&mut e, lk::P0, forest());
    assert_eq!(pt(&e, multani), (4, 4));

    // Shroud prevents even P0's own spell from targeting Multani.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P0, lightning_bolt());
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected target choice, got {:?}", e.pending());
    };
    assert!(options.contains(&bears));
    assert!(
        !options.contains(&multani),
        "Shroud keeps Multani off the target menu even for its controller"
    );
    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);

    // Casting Lightning Bolt emptied P0's hand; P1 still holds 3 cards -> 3/3.
    assert_eq!(pt(&e, multani), (3, 3));
}
