//! Osteomancer Adept: creature spells out of the graveyard, for a forage.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("791cbb7c-7935-4902-b050-9ea9d030e9fa")
}

/// "Until end of turn, you may cast creature spells from your graveyard by
/// foraging in addition to paying their other costs. If you cast a spell this
/// way, that creature enters with a finality counter on it."
#[test]
fn a_foraged_creature_enters_with_a_finality_counter() {
    let (bears, bolt) = (index::GRIZZLY_BEARS, index::LIGHTNING_BOLT);
    let mut e = kit::game_now(SEED, &[card()], &[], &[bears, bolt, bolt, bolt], &[]);
    let creature = kit::into_graveyard(&mut e, P0, bears);
    let food: Vec<ObjectId> = (0..3)
        .map(|_| kit::into_graveyard(&mut e, P0, bolt))
        .collect();
    kit::use_ability(&mut e, P0, card(), 0, &[], &[]);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 1)],
    );
    let Pending::Priority { legal, .. } = e.pending().clone() else {
        panic!("priority, got {:?}", e.pending());
    };
    assert!(legal.castable.contains(&creature));
    assert!(!legal.castable.contains(&food[0]), "creature spells only");
    e.apply(P0, PlayerAction::CastSpell { card: creature })
        .unwrap();
    kit::resolve_with(&mut e, &food);
    assert_eq!(kit::zone_of(&e, creature), Zone::Battlefield);
    assert_eq!(counters_on(&e, creature, CounterKind::Finality), 1);
    for id in food {
        assert_eq!(kit::zone_of(&e, id), Zone::Exile);
    }
}

/// Without the ability the graveyard stays closed.
#[test]
fn without_the_ability_nothing_is_offered() {
    let (bears, bolt) = (index::GRIZZLY_BEARS, index::LIGHTNING_BOLT);
    let mut e = kit::game_now(SEED, &[card()], &[], &[bears, bolt, bolt, bolt], &[]);
    let creature = kit::into_graveyard(&mut e, P0, bears);
    for _ in 0..3 {
        kit::into_graveyard(&mut e, P0, bolt);
    }
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 1)],
    );
    let Pending::Priority { legal, .. } = e.pending() else {
        panic!("priority, got {:?}", e.pending());
    };
    assert!(!legal.castable.contains(&creature));
}
