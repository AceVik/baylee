//! Corpseberry Cultivator, played: any foraging of yours feeds it, its own and another card's.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("5ded56df-c7d5-4043-85df-410f47219faa")
}

#[test]
fn it_grows_by_its_own_foraging_and_by_a_sentry_s() {
    let mut e = kit::game_now(
        SEED,
        &[card()],
        &[],
        &[
            index::TREETOP_SENTRIES,
            gray_ogre(),
            gray_ogre(),
            gray_ogre(),
            grizzly_bears(),
            grizzly_bears(),
            grizzly_bears(),
        ],
        &[],
    );
    let cultivator = kit::obj(&e, P0, card());
    for fodder in [gray_ogre(), grizzly_bears()] {
        for _ in 0..3 {
            kit::into_graveyard(&mut e, P0, fodder);
        }
    }
    let graveyard =
        |e: &Engine<RegistryLookup>| e.state().zones.list(ZoneLocation::Graveyard(P0)).to_vec();
    let six = graveyard(&e);
    let p1p1 = baylee_cards_dsl::CounterKind::P1P1;
    kit::float(&mut e, P0, &[(ManaColor::Green, 4)]);
    cast_with_floating(&mut e, P0, index::TREETOP_SENTRIES);
    forage(&mut e, &six[..3]);
    assert_eq!(
        counters_on(&e, cultivator, p1p1),
        1,
        "another card made you forage"
    );
    assert_eq!(graveyard(&e).len(), 3);
    pass_until(&mut e, |e| e.state().turn.phase == Phase::Combat);
    forage(&mut e, &six[3..]);
    assert_eq!(counters_on(&e, cultivator, p1p1), 2);
    assert!(graveyard(&e).is_empty());
}

#[test]
fn foraging_is_optional_and_never_the_opponent_s() {
    let mut e = kit::game_now(
        SEED,
        &[card()],
        &[],
        &[gray_ogre(), gray_ogre(), gray_ogre()],
        &[],
    );
    let cultivator = kit::obj(&e, P0, card());
    for _ in 0..3 {
        kit::into_graveyard(&mut e, P0, gray_ogre());
    }
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert_eq!(
        counters_on(&e, cultivator, baylee_cards_dsl::CounterKind::P1P1),
        0,
        "declined"
    );
    assert_eq!(e.state().zones.list(ZoneLocation::Graveyard(P0)).len(), 3);
}

/// Forages with these three cards when asked, and lets everything resolve.
fn forage(e: &mut Engine<RegistryLookup>, cards: &[ObjectId]) {
    kit::card_choice(e);
    kit::choose(e, cards);
    kit::settle(e);
}
