//! Inferno Trap, played: two different creatures must have dealt you damage.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::seats_kit::{attack, priority_of};
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("83a71000-942b-4472-9521-0e1070a3343b")
}

/// Player 1 attacks with these, and player 0 holds one red mana after combat.
fn attacked_by(attackers: &[CardIndex]) -> Engine<RegistryLookup> {
    let mut e = kit::game_now(SEED, &[], attackers, &[card()], &[]);
    kit::next_main(&mut e, P1);
    let ids: Vec<ObjectId> = attackers.iter().map(|&c| kit::obj(&e, P1, c)).collect();
    let pairs: Vec<(ObjectId, Defender)> =
        ids.iter().map(|&id| (id, Defender::Player(P0))).collect();
    attack(&mut e, &pairs);
    kit::through_combat(&mut e);
    priority_of(&mut e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    e
}

#[test]
fn two_creatures_in_one_combat_are_enough_and_it_hits_any_creature() {
    let mut e = attacked_by(&[index::HILL_GIANT, gray_ogre()]);
    assert_eq!(kit::life(&e, P0), 15);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    kit::cast_at(&mut e, P0, card(), &[giant], &[]);
    assert_eq!(kit::zone_of(&e, giant), Zone::Graveyard, "four damage");
}

#[test]
fn one_creature_is_not_enough() {
    let e = attacked_by(&[index::HILL_GIANT]);
    assert!(!kit::castable(&e, P0, card()));
}

/// Burn is no creature: a Bolt and one creature are not two creatures.
#[test]
fn a_spell_is_not_the_second_creature() {
    let mut e = kit::game_now(
        SEED,
        &[],
        &[index::HILL_GIANT],
        &[card()],
        &[index::LIGHTNING_BOLT],
    );
    kit::next_main(&mut e, P1);
    kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P1, index::LIGHTNING_BOLT, &[], &[P0]);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    attack(&mut e, &[(giant, Defender::Player(P0))]);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P0), 14);
    priority_of(&mut e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    assert!(!kit::castable(&e, P0, card()));
}
