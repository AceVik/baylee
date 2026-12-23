//! Behemoth of Vault 0: four energy buy something small.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("7d05ffe2-e52b-42af-87ca-6aae488b9f41")
}

/// Casts the Behemoth, kills it and aims its last ability at this card.
#[track_caller]
fn avenge(target: CardIndex) -> (Engine<RegistryLookup>, ObjectId) {
    let mut e = kit::game_now(SEED, &[], &[target], &[card(), index::MURDER], &[]);
    let theirs = kit::obj(&e, P1, target);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 6)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    assert_eq!(e.state().players[0].energy, 4);
    let behemoth = kit::obj(&e, P0, card());
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Black, 2), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut e, P0, index::MURDER);
    kit::aim(&mut e, &[behemoth], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    kit::aim(&mut e, &[theirs], &[]);
    kit::resolve_with(&mut e, &[theirs]);
    (e, theirs)
}

/// "When this creature dies, you may pay an amount of {E} equal to target
/// nonland permanent's mana value. When you do, destroy that permanent."
#[test]
fn two_energy_destroy_a_bear() {
    let (e, theirs) = avenge(index::GRIZZLY_BEARS);
    assert_eq!(kit::zone_of(&e, theirs), Zone::Graveyard);
    assert_eq!(e.state().players[0].energy, 2);
}

#[test]
fn an_angel_costs_more_than_there_is() {
    let (e, theirs) = avenge(index::SERRA_ANGEL);
    assert_eq!(kit::zone_of(&e, theirs), Zone::Battlefield);
    assert_eq!(e.state().players[0].energy, 4);
}
