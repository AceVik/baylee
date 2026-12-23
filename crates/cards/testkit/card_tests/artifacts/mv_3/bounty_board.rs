//! Bounty Board, played: whose creature it was decides who is paid.

use super::*;
use baylee_card_testkit::card_tests::{legends_kit as kit, seats_kit as seats};
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("e40c66cf-0a4a-4833-98bf-c685d35b9309")
}

fn bounties(e: &Engine<RegistryLookup>, id: ObjectId) -> u16 {
    e.state()
        .object(id)
        .unwrap()
        .counters
        .get(baylee_cards_dsl::counters::BOUNTY)
}

#[test]
fn the_opponents_of_the_dead_creatures_controller_are_paid() {
    let bolts = [index::LIGHTNING_BOLT, index::LIGHTNING_BOLT];
    let mut e = seats::table(
        SEED,
        &[
            (&[card()], &bolts),
            (&[index::GRIZZLY_BEARS, gray_ogre()], &[]),
            (&[], &[]),
        ],
    );
    let marked = kit::obj(&e, P1, index::GRIZZLY_BEARS);
    let plain = kit::obj(&e, P1, gray_ogre());
    kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    kit::use_ability(&mut e, P0, card(), 1, &[marked], &[]);
    assert_eq!(bounties(&e, marked), 1);
    let hands = seats::hands(&e);
    kit::cast_at(&mut e, P0, index::LIGHTNING_BOLT, &[plain], &[]);
    assert_eq!(seats::lives(&e), [20, 20, 20], "no bounty on that one");
    kit::cast_at(&mut e, P0, index::LIGHTNING_BOLT, &[marked], &[]);
    assert_eq!(kit::zone_of(&e, marked), Zone::Graveyard);
    assert_eq!(seats::lives(&e), [22, 20, 22]);
    assert_eq!(
        seats::hands(&e),
        [hands[0] - 2 + 1, hands[1], hands[2] + 1],
        "two bolts gone, one card each for the other two"
    );
}

#[test]
fn your_own_marked_creature_pays_everybody_else() {
    let mut e = seats::table(
        SEED,
        &[
            (&[card(), index::GRIZZLY_BEARS], &[index::LIGHTNING_BOLT]),
            (&[], &[]),
            (&[], &[]),
        ],
    );
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    kit::set_counters(&mut e, bears, baylee_cards_dsl::counters::BOUNTY, 1);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P0, index::LIGHTNING_BOLT, &[bears], &[]);
    assert_eq!(seats::lives(&e), [20, 22, 22]);
}

#[test]
fn a_bounty_is_placed_only_as_a_sorcery() {
    let mut e = kit::game_now(SEED, &[card(), index::GRIZZLY_BEARS], &[], &[], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    assert!(kit::offered(&e, card(), P0, 1));
    kit::to_step(&mut e, P0, baylee_engine::turn::Step::CombatBegin);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    assert!(!kit::offered(&e, card(), P0, 1));
}
