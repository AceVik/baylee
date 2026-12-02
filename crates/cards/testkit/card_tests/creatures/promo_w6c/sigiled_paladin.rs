//! `cards/sets/2008/src/ala/sigiled_paladin.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn sigiled_paladin() -> CardIndex {
    card_index("b68e99df-7899-493e-9453-59da14ff7de4")
}

#[test]
fn sigiled_paladin_wins_combat_against_three_three_via_first_strike_and_exalted() {
    let mut e = lk::game(
        SEED,
        &[sigiled_paladin()],
        &[index::HILL_GIANT],
        &[],
        &[],
    );
    let paladin = lk::obj(&e, lk::P0, sigiled_paladin());
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);
    assert!(keywords(&e, paladin).contains(KeywordSet::FIRST_STRIKE));

    let _ = lk::attack(&mut e, &[paladin]);
    assert_eq!(pt(&e, paladin), (3, 3));
    lk::block(&mut e, &[(giant, paladin)]);
    lk::through_combat(&mut e);

    assert!(in_graveyard(&e, lk::P1, index::HILL_GIANT).is_some());
    assert!(on_battlefield(&e, lk::P0, sigiled_paladin()).is_some());
}
