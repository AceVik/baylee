//! Dance with Calamity — {7}{R} — Sorcery
//! Thirteen is a feast and fourteen is nothing.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::partials_w1b_kit::drive;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("615b4189-e800-408b-99e0-71ae7089b937")
}

/// A library of exactly `cards`, all of them exiled one by one; every free cast
/// takes the first of `wanted` that is still offered. Returns the cards in the
/// order of `cards` and how often a cast was offered.
fn dance(
    cards: &[CardIndex; 3],
    wanted: &[CardIndex],
) -> (Engine<RegistryLookup>, Vec<ObjectId>, usize) {
    let mut hand = vec![card()];
    hand.extend_from_slice(cards);
    let mut e = kit::game_now(SEED, &[], &[], &hand, &[]);
    let forests = library_size(&e, P0);
    seed_graveyard(&mut e, P0, forests);
    let deck: Vec<_> = cards
        .iter()
        .map(|c| kit::put_on_top(&mut e, P0, *c))
        .collect();
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 7)],
    );
    cast_with_floating(&mut e, P0, card());
    let (mut steps, mut offers) = (0, 0);
    drive(&mut e, stack_is_empty, |e, pending| match pending {
        Pending::YesNo { player, .. } => {
            assert_eq!(*player, P0);
            steps += 1;
            Some(PlayerAction::YesNo(steps <= 3))
        }
        Pending::ChooseCards { options, .. } => {
            offers += 1;
            let next = options.iter().copied().find(|id| {
                e.state()
                    .object(*id)
                    .and_then(|o| o.card)
                    .is_some_and(|c| wanted.contains(&c.index))
            });
            Some(PlayerAction::ChooseObjects {
                objects: next.into_iter().collect(),
            })
        }
        Pending::ChooseTargets { .. } => Some(PlayerAction::ChooseTargets {
            objects: vec![],
            players: vec![P1],
        }),
        _ => None,
    });
    (e, deck, offers)
}

/// "If the total mana value of the cards exiled this way is 13 or less, you may
/// cast any number of spells from among those cards without paying their mana
/// costs." Six, six and one are thirteen; two are cast and one is left.
#[test]
fn thirteen_is_still_in_step() {
    let (wurm, dino, bolt) = (
        index::CRAW_WURM,
        index::COLOSSAL_DREADMAW,
        index::LIGHTNING_BOLT,
    );
    let (mut e, deck, offers) = dance(&[wurm, dino, bolt], &[wurm, bolt]);
    kit::settle(&mut e);
    assert!(offers >= 2);
    assert_eq!(kit::zone_of(&e, deck[0]), Zone::Battlefield);
    assert_eq!(kit::zone_of(&e, deck[1]), Zone::Exile);
    assert_eq!(kit::zone_of(&e, deck[2]), Zone::Graveyard);
    assert_eq!(library_size(&e, P0), 0);
}

/// Six, six and four are too many, and nothing is offered.
#[test]
fn past_thirteen_everything_stays_in_exile() {
    let (wurm, dino, giant) = (
        index::CRAW_WURM,
        index::COLOSSAL_DREADMAW,
        index::HILL_GIANT,
    );
    let (e, deck, offers) = dance(&[wurm, dino, giant], &[wurm, dino, giant]);
    assert_eq!(offers, 0);
    for id in deck {
        assert_eq!(kit::zone_of(&e, id), Zone::Exile);
    }
}
