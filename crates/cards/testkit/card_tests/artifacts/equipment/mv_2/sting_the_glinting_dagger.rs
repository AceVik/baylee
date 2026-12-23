//! Sting, the Glinting Dagger: it glows when a Goblin is near.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("973c49a1-8425-40b9-8bdc-2c2434222314")
}

/// The bearer kills a Goblin first and trades blows with a Giant, and stands
/// up at the beginning of each combat.
#[test]
fn first_strike_against_a_goblin_only() {
    for (blocker, first) in [
        (index::GOBLIN_BALLOON_BRIGADE, true),
        (index::HILL_GIANT, false),
    ] {
        let bears = index::GRIZZLY_BEARS;
        let mut e = kit::game_now(SEED, &[card(), bears], &[blocker], &[], &[]);
        let bearer = kit::obj(&e, P0, bears);
        kit::float(&mut e, P0, &[(ManaColor::Colorless, 2)]);
        kit::use_ability(&mut e, P0, card(), 0, &[bearer], &[]);
        assert_eq!(pt(&e, bearer), (3, 3));
        e.dev_state_mut(P0).unwrap().set_tapped(bearer, true);
        let strikes =
            |e: &Engine<RegistryLookup>| keywords(e, bearer).contains(KeywordSet::FIRST_STRIKE);
        kit::attack(&mut e, &[bearer]);
        assert!(!strikes(&e), "nobody blocks yet");
        let other = kit::obj(&e, P1, blocker);
        kit::block(&mut e, &[(other, bearer)]);
        assert_eq!(strikes(&e), first, "{blocker:?}");
    }
}
