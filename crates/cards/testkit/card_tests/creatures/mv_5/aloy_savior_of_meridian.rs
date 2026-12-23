//! Aloy: the strongest machine of the attack says how far she discovers.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const ALOY: CardIndex = index::ALOY_SAVIOR_OF_MERIDIAN;
const ORNITHOPTER: CardIndex = index::ORNITHOPTER;
const GOLEM: CardIndex = index::STONE_GOLEM;
const SERRA: CardIndex = index::SERRA_ANGEL;

/// The mana value of what is discovered when `attackers` attack: a card of each
/// mana value from 1 on lies on the library, the dearest on top.
fn discovered(attackers: &[CardIndex]) -> Option<CardIndex> {
    let hand = [
        index::SOL_RING,
        index::GRIZZLY_BEARS,
        index::GRAY_OGRE,
        index::HILL_GIANT,
        SERRA,
    ];
    let mut e = kit::game_now(SEED, &[ALOY, ORNITHOPTER, GOLEM, SERRA], &[], &hand, &[]);
    for card in hand {
        kit::put_on_top(&mut e, P0, card);
    }
    kit::attackers_offered(&mut e);
    let attackers = attackers
        .iter()
        .map(|a| (kit::obj(&e, P0, *a), Defender::Player(P1)))
        .collect();
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    let before = in_play(&e);
    for _ in 0..40 {
        let (player, action) = match e.pending().clone() {
            Pending::Priority { .. } if e.state().zones.stack_is_empty() => break,
            Pending::Priority { player, .. } => (player, PlayerAction::PassPriority),
            Pending::YesNo { player, .. } => (player, PlayerAction::YesNo(true)),
            Pending::ChooseCastMode { player, .. } => (player, PlayerAction::ChooseMode(0)),
            Pending::ChooseCards {
                player,
                options,
                min,
                ..
            } => (
                player,
                PlayerAction::ChooseObjects {
                    objects: options.into_iter().take(usize::from(min)).collect(),
                },
            ),
            other => panic!("unexpected: {other:?}"),
        };
        e.apply(player, action).unwrap();
    }
    in_play(&e).into_iter().find(|card| !before.contains(card))
}

fn in_play(e: &Engine<RegistryLookup>) -> Vec<CardIndex> {
    let all = e.state().zones.list(ZoneLocation::Battlefield).iter();
    all.filter_map(|id| e.state().object(*id).unwrap().card.map(|c| c.index))
        .collect()
}

/// "Whenever one or more artifact creatures you control attack, discover X,
/// where X is the greatest power among them": once for both machines, and the
/// Angel beside them does not count.
#[test]
fn she_discovers_for_the_strongest_machine() {
    assert_eq!(
        discovered(&[ORNITHOPTER, GOLEM, SERRA]),
        Some(index::HILL_GIANT)
    );
    assert_eq!(discovered(&[SERRA]), None);
}
