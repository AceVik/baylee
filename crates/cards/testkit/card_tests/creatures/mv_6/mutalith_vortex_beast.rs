//! Mutalith Vortex Beast — {4}{U}{R} — Creature — Mutant Beast (6/6)
//! A coin for every opponent.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("7e6ca948-a66d-46a9-9174-ac7b75d7b348")
}

const P2: PlayerId = PlayerId::new(2);

/// A table of three under the rules of today.
fn three(mine: &[CardIndex], hand: &[CardIndex]) -> Engine<RegistryLookup> {
    let rules = baylee_core::preset::HouseRules {
        rules_revision: baylee_core::preset::RULES_REVISION,
        ..baylee_core::preset::HouseRules::default()
    };
    let mut e = Duel::table(SEED, forest(), 3)
        .house_rules(rules)
        .battlefield(0, mine)
        .hand(0, hand)
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    e
}

/// "When this creature enters, flip a coin for each opponent you have. For each
/// flip you win, draw a card. For each flip you lose, this creature deals 3
/// damage to that player." Two opponents are two flips, and a lost one hurts
/// only the player it was flipped for.
#[test]
fn each_opponent_has_a_coin_of_their_own() {
    let mut e = three(&[], &[card()]);
    let held = kit::cards_in_hand(&e, P0);
    let before = [P0, P1, P2].map(|seat| kit::life(&e, seat));
    let mana = [
        (ManaColor::Blue, 1),
        (ManaColor::Red, 1),
        (ManaColor::Colorless, 4),
    ];
    kit::float(&mut e, P0, &mana);
    let start = e.journal().entries().len();
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    let flips: Vec<bool> = e.journal().entries()[start..]
        .iter()
        .filter_map(|entry| match entry.event {
            baylee_engine::event::GameEvent::CoinFlipped { player, won } => {
                assert_eq!(player, P0);
                Some(won)
            }
            _ => None,
        })
        .collect();
    assert_eq!(flips.len(), 2);
    let wins = flips.iter().filter(|won| **won).count();
    assert_eq!(kit::cards_in_hand(&e, P0), held - 1 + wins);
    let lost = |won: bool| if won { 0 } else { 3 };
    let now = [P0, P1, P2].map(|seat| kit::life(&e, seat));
    let expected = [
        before[0],
        before[1] - lost(flips[0]),
        before[2] - lost(flips[1]),
    ];
    assert_eq!(now, expected);
}
