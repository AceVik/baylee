//! `cards/creatures/promo_w3/edgewalker.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn edgewalker() -> CardIndex {
    card_index("71a7f695-06b9-461d-9646-ffb975b375fc")
}

/// Edgewalker ({1}{W}{B} 2/2 Human Cleric):
/// "Cleric spells you cast cost {W}{B} less to cast. This effect reduces only
/// the amount of colored mana you pay."
#[test]
fn edgewalker_reduces_only_colored_wb_mana_of_your_cleric_spells() {
    let mut e = lk::game(
        SEED,
        &[edgewalker()],
        &[],
        &[
            index::KEEPERS_OF_THE_FAITH,
            index::CABAL_EVANGEL,
            edgewalker(),
            grizzly_bears(),
        ],
        &[],
    );

    // Cabal Evangel ({1}{B}) drops to {1}; colored-only {W} does NOT reduce {1}.
    assert!(!lk::castable(&e, lk::P0, index::CABAL_EVANGEL));
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P0, index::CABAL_EVANGEL);
    lk::settle(&mut e);
    assert_eq!(lk::pool_total(&e, lk::P0), 0);

    // Keepers of the Faith ({1}{W}{W}) drops by one {W} to {1}{W}.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 1), (ManaColor::Red, 1)],
    );
    cast_with_floating(&mut e, lk::P0, index::KEEPERS_OF_THE_FAITH);
    lk::settle(&mut e);
    assert_eq!(lk::pool_total(&e, lk::P0), 0);

    // A second Edgewalker ({1}{W}{B}) drops by {W}{B} to {1}.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P0, edgewalker());
    lk::settle(&mut e);
    assert_eq!(lk::pool_total(&e, lk::P0), 0);

    // Non-Cleric Grizzly Bears ({1}{G}) is unaffected.
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 1)]);
    assert!(!lk::castable(&e, lk::P0, grizzly_bears()));
}
