//! Drach'Nyen, played: it takes a creature and lends its power.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("aaf4a72b-9606-4d8c-a286-fbce4aa08f97")
}

/// The sword has entered, aimed at `targets`, and hangs on your Bears.
fn worn_after(targets: &[CardIndex]) -> (Engine<RegistryLookup>, ObjectId) {
    let mut e = kit::game_now(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::COLOSSAL_DREADMAW],
        &[card()],
        &[],
    );
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let targets: Vec<_> = targets.iter().map(|&card| kit::obj(&e, P1, card)).collect();
    kit::float(&mut e, P0, &[(ManaColor::Black, 5), (ManaColor::Red, 3)]);
    cast_with_floating(&mut e, P0, card());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { min, max, .. } = e.pending() else {
        unreachable!()
    };
    assert_eq!((*min, *max), (0, 1), "up to one");
    kit::aim(&mut e, &targets, &[]);
    kit::settle(&mut e);
    for &gone in &targets {
        assert_eq!(kit::zone_of(&e, gone), Zone::Exile);
    }
    kit::use_ability(&mut e, P0, card(), 3, &[bears], &[]);
    (e, bears)
}

#[test]
fn the_equipped_creature_gets_the_exiled_cards_power_and_menace() {
    let (e, bears) = worn_after(&[index::COLOSSAL_DREADMAW]);
    assert_eq!(pt(&e, bears), (8, 2), "+6/+0");
    assert!(keywords(&e, bears).contains(KeywordSet::MENACE));
}

#[test]
fn without_an_exiled_card_it_lends_only_menace() {
    let (e, bears) = worn_after(&[]);
    assert_eq!(pt(&e, bears), (2, 2));
    assert!(keywords(&e, bears).contains(KeywordSet::MENACE));
}
