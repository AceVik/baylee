//! `will_of_the_jeskai.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// Who can't draw five cards can't choose to (CR 121.3), so Narset keeps the
/// other player's hand where it is. Below rules revision 10 they were asked.
#[test]
fn nobody_chooses_to_draw_what_they_cannot() {
    for (revision, at) in [(9, Zone::Graveyard), (10, Zone::Hand)] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::NARSET_PARTER_OF_VEILS],
            &[],
            &[index::WILL_OF_THE_JESKAI, index::CRAW_WURM],
            &[index::GRIZZLY_BEARS],
        );
        let bears = in_hand(&e, P1, index::GRIZZLY_BEARS).unwrap();
        let wurm = in_hand(&e, P0, index::CRAW_WURM).unwrap();
        lk::float(&mut e, P0, &[(ManaColor::Red, 4)]);
        lk::cast_modal(&mut e, P0, index::WILL_OF_THE_JESKAI, 0, 0, &[], &[]);
        assert_eq!(lk::zone_of(&e, bears), at, "revision {revision}");
        assert_eq!(lk::zone_of(&e, wurm), Zone::Graveyard);
        assert_eq!(lk::cards_in_hand(&e, P0), 5);
    }
}
