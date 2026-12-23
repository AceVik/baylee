//! S.S. Botany Bay: it takes the dead aboard and wakes its owner's.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const BAY: CardIndex = index::S_S_BOTANY_BAY;
const BEARS: CardIndex = index::GRIZZLY_BEARS;
const BOLT: CardIndex = index::LIGHTNING_BOLT;
const ANGEL: CardIndex = index::SERRA_ANGEL;

/// "{T}: Each opponent exiles a card from their graveyard. You may exile a card
/// from your graveyard." At eight charge counters it flies, and its hit returns
/// "each creature card you own exiled with it".
#[test]
fn its_hit_wakes_the_creatures_its_controller_owns() {
    let mut e = kit::game_now(SEED, &[BAY], &[], &[ANGEL, BOLT], &[BEARS, BOLT]);
    let bay = kit::obj(&e, P0, BAY);
    let [angel, my_bolt] = [ANGEL, BOLT].map(|card| kit::into_graveyard(&mut e, P0, card));
    let [bears, their_bolt] = [BEARS, BOLT].map(|card| kit::into_graveyard(&mut e, P1, card));
    let creature_and_flying = |e: &Engine<RegistryLookup>| {
        let bay = e.state().object(bay).unwrap().characteristics();
        (
            bay.types.contains(TypeSet::CREATURE),
            bay.keywords.contains(KeywordSet::FLYING),
        )
    };

    activate(&mut e, P0, BAY, 0);
    assert_eq!(kit::card_choice(&mut e), (P1, vec![bears, their_bolt]));
    let none = PlayerAction::ChooseObjects { objects: vec![] };
    assert!(e.apply(P1, none).is_err(), "the opponent has to");
    kit::choose(&mut e, &[bears]);
    assert_eq!(kit::card_choice(&mut e), (P0, vec![angel, my_bolt]));
    kit::choose(&mut e, &[angel]);
    kit::settle(&mut e);
    assert_eq!(
        [bears, angel].map(|id| kit::zone_of(&e, id)),
        [Zone::Exile; 2]
    );

    kit::next_main(&mut e, P0);
    activate(&mut e, P0, BAY, 0);
    assert_eq!(kit::card_choice(&mut e), (P1, vec![their_bolt]));
    kit::choose(&mut e, &[their_bolt]);
    assert_eq!(kit::card_choice(&mut e), (P0, vec![my_bolt]));
    kit::choose(&mut e, &[my_bolt]);
    kit::settle(&mut e);

    kit::set_counters(&mut e, bay, CounterKind::Charge, 7);
    kit::next_main(&mut e, P1);
    assert_eq!(creature_and_flying(&e), (false, false));
    kit::set_counters(&mut e, bay, CounterKind::Charge, 8);
    kit::next_main(&mut e, P0);
    assert_eq!(creature_and_flying(&e), (true, true));
    kit::attack(&mut e, &[bay]);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 17);
    assert_eq!(kit::obj(&e, P0, ANGEL), angel);
    for (card, why) in [
        (bears, "their card"),
        (their_bolt, "their card"),
        (my_bolt, "no creature"),
    ] {
        assert_eq!(kit::zone_of(&e, card), Zone::Exile, "{why}");
    }
}

/// "You may": and an opponent without a graveyard is not asked.
#[test]
fn its_controller_may_keep_the_graveyard() {
    let mut e = kit::game_now(SEED, &[BAY], &[], &[ANGEL], &[]);
    let angel = kit::into_graveyard(&mut e, P0, ANGEL);
    activate(&mut e, P0, BAY, 0);
    assert_eq!(kit::card_choice(&mut e), (P0, vec![angel]));
    kit::choose(&mut e, &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, angel), Zone::Graveyard);
}

/// "Station": the power of the creature tapped for it, in charge counters.
#[test]
fn a_creature_is_tapped_for_its_power() {
    let mut e = kit::game_now(SEED, &[BAY, ANGEL], &[], &[], &[]);
    let [bay, angel] = [BAY, ANGEL].map(|card| kit::obj(&e, P0, card));
    activate(&mut e, P0, BAY, 1);
    kit::drive(&mut e, &[angel], true, 0);
    kit::settle(&mut e);
    assert!(kit::tapped(&e, angel));
    let counters = &e.state().object(bay).unwrap().counters;
    assert_eq!(counters.get(CounterKind::Charge), 4);
}
