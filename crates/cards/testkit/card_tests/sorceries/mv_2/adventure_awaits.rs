//! An empty selection draws the next card after the five go underneath.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::{generated::index::GRIZZLY_BEARS, preset::RULES_REVISION};

#[test]
fn adventure_awaits_draws_only_when_no_creature_was_taken() {
    let spell = card_index("70235727-e330-46fa-b057-ddbb55cd1ac3");
    for (revision, take) in [(8, false), (RULES_REVISION, false), (RULES_REVISION, true)] {
        let mut e = lk::game_at(
            revision,
            728,
            &[forest(), forest()],
            &[],
            &[spell, GRIZZLY_BEARS],
            &[],
        );
        let bear = lk::put_on_top(&mut e, lk::P0, GRIZZLY_BEARS);
        let next = lk::top_of(&e, lk::P0, 6)[5];
        cast_from_hand(&mut e, lk::P0, spell);
        let (who, choices) = lk::card_choice(&mut e);
        assert_eq!(who, lk::P0);
        assert_eq!(choices, [bear]);
        if take {
            lk::choose(&mut e, &[bear]);
        } else {
            lk::choose(&mut e, &[]);
        }
        lk::settle(&mut e);
        let hand = e.state.zones.list(ZoneLocation::Hand(lk::P0));
        if take {
            assert_eq!(hand.as_slice(), &[bear]);
        } else if revision == 8 {
            assert!(hand.is_empty());
        } else {
            assert_eq!(hand.as_slice(), &[next]);
        }
    }
}
