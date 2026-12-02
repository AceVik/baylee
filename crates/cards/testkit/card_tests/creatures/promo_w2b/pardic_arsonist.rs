//! `crates/cards/sets/2002/src/tor/pardic_arsonist.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn pardic_arsonist() -> CardIndex {
    card_index("9ece4b78-9554-4e4e-8491-68a6091f9c6a")
}

/// Pardic Arsonist ({2}{R}{R} 3/3 Human Barbarian):
/// "Threshold — As long as there are seven or more cards in your graveyard,
/// this creature has 'When this creature enters, it deals 3 damage to any target.'"
#[test]
fn pardic_arsonist_deals_three_on_etb_only_with_threshold() {
    // Below threshold (6 cards in graveyard): enters with no ETB trigger.
    let mut e_low = lk::game(SEED, &[], &[], &[pardic_arsonist()], &[]);
    seed_graveyard(&mut e_low, lk::P0, 6);
    lk::float(
        &mut e_low,
        lk::P0,
        &[(ManaColor::Red, 2), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e_low, lk::P0, pardic_arsonist());
    lk::settle(&mut e_low);

    let low = lk::obj(&e_low, lk::P0, pardic_arsonist());
    assert_eq!(pt(&e_low, low), (3, 3));
    assert_eq!(lk::life(&e_low, lk::P1), 20, "no trigger below threshold");

    // At threshold (7 cards in graveyard): ETB trigger deals 3 damage to target creature or player.
    let mut e_hit = lk::game(
        SEED,
        &[],
        &[index::HILL_GIANT],
        &[pardic_arsonist()],
        &[],
    );
    seed_graveyard(&mut e_hit, lk::P0, 7);
    let giant = lk::obj(&e_hit, lk::P1, index::HILL_GIANT);
    lk::float(
        &mut e_hit,
        lk::P0,
        &[(ManaColor::Red, 2), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e_hit, lk::P0, pardic_arsonist());
    pass_until(&mut e_hit, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e_hit, &[giant], &[]);
    lk::settle(&mut e_hit);

    assert!(on_battlefield(&e_hit, lk::P0, pardic_arsonist()).is_some());
    assert!(
        in_graveyard(&e_hit, lk::P1, index::HILL_GIANT).is_some(),
        "Threshold ETB trigger dealt 3 damage to kill the 3/3 Hill Giant"
    );
}
