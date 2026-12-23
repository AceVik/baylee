//! Split the Spoils — {2}{G} — Sorcery
//! You make the piles, they say which one you get.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::partials_w1b_kit::drive;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("48ad5bd6-9568-4813-be29-99aef8b9327a")
}

/// "Exile up to five target permanent cards from your graveyard and separate
/// them into two piles. An opponent chooses one of those piles. Put that pile
/// into your hand and the other into your graveyard." An instant is no
/// permanent card.
#[test]
fn the_opponents_pile_comes_back_to_your_hand() {
    let permanents = [index::GRIZZLY_BEARS, index::SOL_RING, index::SWAMP];
    let bolt = index::LIGHTNING_BOLT;
    for picked in [0, 1] {
        let mut hand = vec![card(), bolt];
        hand.extend(permanents);
        let mut e = kit::game_now(SEED, &[], &[], &hand, &[]);
        let spent = kit::into_graveyard(&mut e, P0, bolt);
        let cards = permanents.map(|c| kit::into_graveyard(&mut e, P0, c));
        let mana = [(ManaColor::Green, 1), (ManaColor::Colorless, 2)];
        kit::float(&mut e, P0, &mana);
        cast_with_floating(&mut e, P0, card());
        let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
            panic!("targets were expected, got {:?}", e.pending())
        };
        assert_eq!(options.len(), 3);
        assert!(!options.contains(&spent));
        kit::aim(&mut e, &cards, &[]);
        let (first, second) = (vec![cards[0]], vec![cards[1], cards[2]]);
        drive(&mut e, stack_is_empty, |e, pending| match pending {
            Pending::ChooseCards {
                player, options, ..
            } => {
                assert_eq!(*player, P0, "you separate them");
                assert_eq!(options.len(), 3);
                assert!(cards.iter().all(|c| kit::zone_of(e, *c) == Zone::Exile));
                Some(PlayerAction::ChooseObjects {
                    objects: first.clone(),
                })
            }
            Pending::ChoosePile { player, piles, .. } => {
                assert_eq!(*player, P1, "an opponent chooses");
                assert_eq!((piles[0].len(), piles[1].len()), (1, 2));
                Some(PlayerAction::ChooseMode(picked))
            }
            _ => None,
        });
        let (taken, left) = if picked == 0 {
            (&first, &second)
        } else {
            (&second, &first)
        };
        assert!(taken.iter().all(|c| kit::zone_of(&e, *c) == Zone::Hand));
        assert!(left.iter().all(|c| kit::zone_of(&e, *c) == Zone::Graveyard));
    }
}
