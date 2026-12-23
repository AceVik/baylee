//! Arsenal Thresher: a counter for each artifact card shown.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("76bdc626-f51b-420a-ac5c-5ab33772fabe")
}

/// Two artifact cards in hand and the Bears: none, one or both are shown, and
/// they stay in hand.
#[test]
fn each_artifact_shown_is_a_counter() {
    let (pearl, lotus) = (index::MOX_PEARL, index::BLACK_LOTUS);
    for shown in 0..3_usize {
        let hand = [card(), pearl, lotus, index::GRIZZLY_BEARS];
        let mut e = kit::game_now(SEED, &[], &[], &hand, &[]);
        cast_with_floating(&mut e, P0, card());
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        let (_, options) = kit::card_choice(&e);
        assert_eq!(options.len(), 2, "the artifact cards");
        let objects = options[..shown].to_vec();
        e.apply(P0, PlayerAction::ChooseObjects { objects })
            .unwrap();
        let own = kit::obj(&e, P0, card());
        let size = 2 + i16::try_from(shown).unwrap();
        assert_eq!(pt(&e, own), (size, size));
        assert_eq!(kit::cards_in_hand(&e, P0), 3);
    }
}
