//! `cards/instants/promo_w1b/thermal_blast.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn thermal_blast() -> CardIndex {
    card_index("52ad1a31-3ad8-4ead-ba77-675cad7e4a14")
}

#[test]
fn thermal_blast_deals_three_below_threshold_even_when_opponent_has_seven() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::HORNED_TURTLE],
        &[
            thermal_blast(),
            forest(),
            forest(),
            forest(),
            forest(),
            forest(),
            forest(),
        ],
        &[
            island(),
            island(),
            island(),
            island(),
            island(),
            island(),
            island(),
        ],
    );
    for _ in 0..6 {
        hand_to_graveyard(&mut engine, lk::P0, forest());
    }
    for _ in 0..7 {
        hand_to_graveyard(&mut engine, lk::P1, island());
    }
    let turtle = lk::obj(&engine, lk::P1, index::HORNED_TURTLE);

    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 5)]);
    lk::cast_at(&mut engine, lk::P0, thermal_blast(), &[turtle], &[]);

    assert!(on_battlefield(&engine, lk::P1, index::HORNED_TURTLE).is_some());
    assert_eq!(lk::damage_on(&engine, turtle), 3);
}

#[test]
fn thermal_blast_threshold_deals_five_with_seven_cards_in_own_graveyard() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::EXALTED_ANGEL],
        &[
            thermal_blast(),
            forest(),
            forest(),
            forest(),
            forest(),
            forest(),
            forest(),
            forest(),
        ],
        &[],
    );
    for _ in 0..7 {
        hand_to_graveyard(&mut engine, lk::P0, forest());
    }
    let angel = lk::obj(&engine, lk::P1, index::EXALTED_ANGEL);

    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 5)]);
    lk::cast_at(&mut engine, lk::P0, thermal_blast(), &[angel], &[]);

    assert!(in_graveyard(&engine, lk::P1, index::EXALTED_ANGEL).is_some());
}
