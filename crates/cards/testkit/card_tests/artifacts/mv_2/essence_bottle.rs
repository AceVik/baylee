//! Essence Bottle: every counter comes off, two life for each.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_cards_dsl::counters::ELIXIR;
use kit::P0;

fn card() -> CardIndex {
    card_index("76f839b0-1d4c-4ad9-b44f-a8a13d6d109f")
}

/// "{3}, {T}: Put an elixir counter on this artifact."
#[test]
fn three_mana_fill_the_bottle() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let bottle = kit::obj(&e, P0, card());
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 3)]);
    kit::use_ability(&mut e, P0, card(), 0, &[], &[]);
    assert_eq!(e.state().object(bottle).unwrap().counters.get(ELIXIR), 1);
    assert!(kit::tapped(&e, bottle));
}

/// "{T}, Remove all elixir counters from this artifact: You gain 2 life for each elixir counter
/// removed this way."
#[test]
fn all_counters_are_removed_and_none_is_kept_back() {
    for filled in [0, 3] {
        let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
        let bottle = kit::obj(&e, P0, card());
        kit::set_counters(&mut e, bottle, ELIXIR, filled);
        activate(&mut e, P0, card(), 1);
        assert_eq!(e.state().object(bottle).unwrap().counters.get(ELIXIR), 0);
        kit::settle(&mut e);
        assert_eq!(kit::life(&e, P0), 20 + 2 * i32::from(filled));
    }
}

/// Until rules revision 5 the counters stayed on it (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_only_fills_it() {
    let e = kit::game_at(5, SEED, &[card()], &[], &[], &[]);
    assert!(!kit::offered(&e, card(), P0, 1));
}
