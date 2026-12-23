//! Rampaging Geoderm: a turn's strength against a player, a counter against
//! a battle.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("e536e0d2-7117-4ca8-bdb4-e7dd380113c6")
}
use baylee_card_testkit::card_tests::battle_damage_kit as siege;

/// The Geoderm attacks a Siege and Grizzly Bears attack its protector; the
/// trigger names `chosen`. Then it is the next turn.
fn rampage(chosen: fn() -> CardIndex) -> (Engine<RegistryLookup>, ObjectId) {
    let bears = index::GRIZZLY_BEARS;
    let (mut e, battle) = siege::game(SEED, &[card(), bears], &[]);
    kit::attackers_offered(&mut e);
    let geoderm = kit::obj(&e, P0, card());
    let bears = kit::obj(&e, P0, bears);
    let attackers = vec![
        (geoderm, Defender::Battle(battle)),
        (bears, Defender::Player(P1)),
    ];
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .expect("a Siege may be attacked");
    let chosen = kit::obj(&e, P0, chosen());
    let offered = aim_at(&mut e, P0, chosen);
    assert_eq!(offered.len(), 2, "either attacker");
    kit::settle(&mut e);
    (e, chosen)
}

/// "Target attacking creature gets +1/+1 until end of turn."
#[test]
fn an_attack_on_a_player_gives_a_turns_strength() {
    let (mut e, bears) = rampage(|| index::GRIZZLY_BEARS);
    assert_eq!(pt(&e, bears), (3, 3));
    assert_eq!(counters_on(&e, bears, CounterKind::P1P1), 0);
    kit::next_main(&mut e, P0);
    assert_eq!(pt(&e, bears), (2, 2));
}

/// "If it's attacking a battle, put a +1/+1 counter on it instead."
#[test]
fn an_attack_on_a_battle_leaves_a_counter() {
    let (mut e, geoderm) = rampage(card);
    assert_eq!(pt(&e, geoderm), (4, 4), "the counter and nothing beside it");
    assert_eq!(counters_on(&e, geoderm, CounterKind::P1P1), 1);
    kit::next_main(&mut e, P0);
    assert_eq!(pt(&e, geoderm), (4, 4));
}
