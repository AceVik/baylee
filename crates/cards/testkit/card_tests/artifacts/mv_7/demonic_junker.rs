//! Demonic Junker: affinity, one creature of each player, and counters for
//! one of yours.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("88075828-a76e-412d-b738-182f50e3a133")
}

/// Casts it with one other artifact in play, which is one generic mana less.
#[track_caller]
fn cast(e: &mut Engine<RegistryLookup>, pick: &[ObjectId]) -> ObjectId {
    kit::float(e, P0, &[(ManaColor::Black, 1), (ManaColor::Colorless, 5)]);
    cast_with_floating(e, P0, card());
    kit::resolve_with(e, pick);
    assert_eq!(kit::pool_total(e, P0), 0);
    kit::obj(e, P0, card())
}

/// "For each player, destroy up to one target creature that player controls.
/// If a creature you controlled was destroyed this way, put two +1/+1
/// counters on this Vehicle."
#[test]
fn your_own_creature_pays_for_the_counters() {
    let (bears, elves) = (index::GRIZZLY_BEARS, index::LLANOWAR_ELVES);
    let mut e = kit::game_now(
        SEED,
        &[index::BONESPLITTER, bears],
        &[elves, bears],
        &[card()],
        &[],
    );
    let (mine, theirs) = (kit::obj(&e, P0, bears), kit::obj(&e, P1, elves));
    let junker = cast(&mut e, &[mine, theirs]);
    assert_eq!(kit::zone_of(&e, mine), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, theirs), Zone::Graveyard);
    assert!(
        on_battlefield(&e, P1, bears).is_some(),
        "one of each player"
    );
    assert_eq!(counters_on(&e, junker, CounterKind::P1P1), 2);
}

/// Without a creature of yours among them there are no counters.
#[test]
fn their_creature_alone_brings_none() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[index::BONESPLITTER], &[bears], &[card()], &[]);
    let theirs = kit::obj(&e, P1, bears);
    let junker = cast(&mut e, &[theirs]);
    assert_eq!(kit::zone_of(&e, theirs), Zone::Graveyard);
    assert_eq!(counters_on(&e, junker, CounterKind::P1P1), 0);
}
