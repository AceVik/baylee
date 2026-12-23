//! Overburden (PCY #39), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// "Whenever a player puts a nontoken creature onto the battlefield, that
/// player returns a land they control to its owner's hand."
#[test]
fn overburden_returns_a_land_for_each_creature() {
    for revision in [5, baylee_core::preset::RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::OVERBURDEN, island(), swamp()],
            &[plains()],
            &[index::GRIZZLY_BEARS],
            &[],
        );
        let swamp = lk::obj(&e, lk::P0, swamp());
        let theirs = lk::obj(&e, lk::P1, plains());
        lk::float(&mut e, lk::P0, &[(ManaColor::Green, 2)]);
        cast_with_floating(&mut e, lk::P0, index::GRIZZLY_BEARS);
        if revision > 5 {
            let (player, options) = lk::card_choice(&mut e);
            assert_eq!(player, lk::P0);
            assert!(options.contains(&swamp) && !options.contains(&theirs));
            assert_eq!(options.len(), 2, "a land, and not the creature");
            lk::choose(&mut e, &[swamp]);
        }
        lk::settle(&mut e);
        let home = if revision > 5 {
            Zone::Hand
        } else {
            Zone::Battlefield
        };
        assert_eq!(lk::zone_of(&e, swamp), home, "revision {revision}");
    }
}
