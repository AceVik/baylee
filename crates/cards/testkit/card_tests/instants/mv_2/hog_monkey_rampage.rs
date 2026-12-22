//! `cards/instants/mv_2/hog_monkey_rampage.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

#[test]
fn only_a_creature_of_power_four_gets_the_counter() {
    for (mine, counters) in [(index::SHIVAN_DRAGON, 1), (index::HILL_GIANT, 0)] {
        let card = index::HOG_MONKEY_RAMPAGE;
        let mut e = kit::game_now(SEED, &[mine], &[index::GRIZZLY_BEARS], &[card], &[]);
        let fighter = kit::obj(&e, P0, mine);
        let bears = kit::obj(&e, P1, index::GRIZZLY_BEARS);
        kit::float(&mut e, P0, &[(ManaColor::Red, 2)]);
        cast_with_floating(&mut e, P0, card);
        kit::resolve_with(&mut e, &[fighter, bears]);
        assert_eq!(counters_on(&e, fighter, CounterKind::P1P1), counters);
        assert_eq!(kit::zone_of(&e, bears), Zone::Graveyard);
        assert_eq!(kit::damage_on(&e, fighter), 2);
    }
}
