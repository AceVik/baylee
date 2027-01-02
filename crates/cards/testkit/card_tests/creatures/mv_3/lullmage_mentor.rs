//! `lullmage_mentor.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "Whenever a spell or ability you control counters a spell, you may create a
/// 1/1 blue Merfolk creature token."
#[test]
fn a_countered_spell_makes_a_merfolk() {
    let mentor = card_index("752566b4-d3f5-4f10-b6f5-7185809f7a9d");
    let (bears, counter) = (index::GRIZZLY_BEARS, index::COUNTERSPELL);
    let mut e = lk::game_now(SEED, &[mentor], &[], &[counter], &[bears]);
    lk::next_main(&mut e, P1);
    lk::float(&mut e, P1, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut e, P1, bears);
    let spell = e.state().zones.list(ZoneLocation::Stack)[0];
    lk::pass_once(&mut e);
    lk::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut e, P0, counter);
    lk::aim(&mut e, &[spell], &[]);
    lk::go_on(&mut e);
    lk::may(&mut e, P0, true);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, spell), Zone::Graveyard);
    assert_eq!(lk::token_names(&e, P0), ["Merfolk"]);
}
