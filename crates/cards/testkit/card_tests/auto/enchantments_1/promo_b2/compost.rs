//! Compost (7ED #235), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// "Whenever a black card is put into an opponent's graveyard from anywhere,
/// you may draw a card": asked for the black Zombie and not for the red Ogre,
/// nor for the bolts in the own graveyard. Below rules revision 6 it was a
/// stub.
#[test]
fn compost_draws_for_a_black_card_of_an_opponent() {
    for revision in [5, baylee_core::preset::RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::COMPOST],
            &[index::SCATHE_ZOMBIES, gray_ogre()],
            &[index::LIGHTNING_BOLT, index::LIGHTNING_BOLT],
            &[],
        );
        for (card, black) in [(index::SCATHE_ZOMBIES, true), (gray_ogre(), false)] {
            let creature = lk::obj(&e, lk::P1, card);
            lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
            cast_with_floating(&mut e, lk::P0, index::LIGHTNING_BOLT);
            lk::aim(&mut e, &[creature], &[]);
            let held = lk::cards_in_hand(&e, lk::P0);
            pass_until(&mut e, |e| {
                matches!(e.pending(), Pending::YesNo { .. }) || stack_is_empty(e)
            });
            let asked = matches!(e.pending(), Pending::YesNo { player, .. } if *player == lk::P0);
            assert_eq!(asked, black && revision > 5, "revision {revision}");
            if asked {
                lk::yes_no(&mut e, true);
                lk::settle(&mut e);
            }
            assert_eq!(lk::zone_of(&e, creature), Zone::Graveyard);
            assert_eq!(lk::cards_in_hand(&e, lk::P0) - held, usize::from(asked));
        }
    }
}
