//! `dis/grand_arbiter_augustin_iv.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn grand_arbiter_augustin_iv() -> CardIndex {
    card_index("1f8d4d5f-e82f-45f3-823e-1bb6b536eb18")
}

/// White spells you cast cost {1} less, blue spells cost {1} less (both apply for
/// {2} less on white-blue spells), and opponents' spells cost {1} more.
#[test]
fn grand_arbiter_discounts_white_and_blue_and_taxes_opponents() {
    let mut e = lk::game(
        SEED,
        &[grand_arbiter_augustin_iv()],
        &[],
        &[
            index::SEAL_OF_CLEANSING,
            index::PRODIGAL_SORCERER,
            grand_arbiter_augustin_iv(),
        ],
        &[lightning_bolt()],
    );

    // White+blue {2}{W}{U} is reduced by {2} to {W}{U}.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 1), (ManaColor::Blue, 1)],
    );
    assert!(
        lk::castable(&e, lk::P0, grand_arbiter_augustin_iv()),
        "white-and-blue spell gets both {{1}} reductions"
    );
    // White {1}{W} casts for just {W}; blue {2}{U} needs {1}{U}.
    lk::cast_at(&mut e, lk::P0, index::SEAL_OF_CLEANSING, &[], &[]);
    assert!(on_battlefield(&e, lk::P0, index::SEAL_OF_CLEANSING).is_some());
    assert!(
        !lk::castable(&e, lk::P0, index::PRODIGAL_SORCERER),
        "only {{U}} remains; Prodigal Sorcerer still needs {{1}}{{U}}"
    );
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 1)]);
    lk::cast_at(&mut e, lk::P0, index::PRODIGAL_SORCERER, &[], &[]);
    assert!(on_battlefield(&e, lk::P0, index::PRODIGAL_SORCERER).is_some());

    // Opponent's {R} Lightning Bolt costs {1}{R}.
    e.apply(lk::P0, PlayerAction::PassPriority).unwrap();
    lk::float(&mut e, lk::P1, &[(ManaColor::Red, 1)]);
    assert!(
        !lk::castable(&e, lk::P1, lightning_bolt()),
        "opponent's spell taxed by {{1}}"
    );
    lk::float(&mut e, lk::P1, &[(ManaColor::Colorless, 1)]);
    lk::cast_at(&mut e, lk::P1, lightning_bolt(), &[], &[lk::P0]);
    assert_eq!(lk::life(&e, lk::P0), 17);
}
