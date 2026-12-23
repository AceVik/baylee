//! What a permanent returned to a hand costs its owner. Warped Devotion was a
//! stub below rules revision 6.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;
use lk::{P0, P1};

/// Warped Devotion (8ED #172): "Whenever a permanent is returned to a player's
/// hand, that player discards a card." The player is the one whose hand it is,
/// whoever returned it, and they choose the card.
#[test]
fn warped_devotion_makes_the_owner_discard() {
    for revision in [5, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::WARPED_DEVOTION],
            &[gray_ogre()],
            &[index::UNSUMMON],
            &[forest()],
        );
        let ogre = lk::obj(&e, P1, gray_ogre());
        let before = lk::cards_in_hand(&e, P1);
        lk::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
        cast_with_floating(&mut e, P0, index::UNSUMMON);
        lk::aim(&mut e, &[ogre], &[]);
        if revision < 6 {
            lk::settle(&mut e);
            assert_eq!(lk::cards_in_hand(&e, P1), before + 1);
            continue;
        }
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        assert!(matches!(
            e.pending(),
            Pending::ChooseCards {
                player: P1,
                min: 1,
                max: 1,
                ..
            }
        ));
        e.apply(
            P1,
            PlayerAction::ChooseObjects {
                objects: vec![ogre],
            },
        )
        .expect("a card of that hand may be discarded");
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, ogre), Zone::Graveyard);
        assert_eq!(lk::cards_in_hand(&e, P1), before);
    }
}
