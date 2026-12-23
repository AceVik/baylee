//! Miles Morales, and the Ultimate Spider-Man he becomes.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const MILES: CardIndex = index::MILES_MORALES;
const BEARS: CardIndex = index::GRIZZLY_BEARS;
const LEGEND: CardIndex = index::ISAMARU_HOUND_OF_KONDA;

/// Miles, two bodies and the mana to turn him over; he has done so.
#[track_caller]
fn turned() -> (Engine<RegistryLookup>, ObjectId) {
    let mut e = kit::game_now(SEED, &[MILES, BEARS, LEGEND], &[], &[], &[]);
    kit::float(
        &mut e,
        P0,
        &[
            (ManaColor::Red, 4),
            (ManaColor::Green, 1),
            (ManaColor::White, 1),
        ],
    );
    kit::use_ability(&mut e, P0, MILES, 1, &[], &[]);
    let miles = kit::obj(&e, P0, MILES);
    assert_eq!(pt(&e, miles), (4, 3));
    (e, miles)
}

/// "Put a +1/+1 counter on each of up to two target creatures."
#[test]
fn two_creatures_are_armed_as_he_enters() {
    let mut e = kit::game_now(SEED, &[BEARS], &[BEARS], &[MILES], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    e.apply(
        P0,
        PlayerAction::CastSpell {
            card: in_hand(&e, P0, MILES).unwrap(),
        },
    )
    .unwrap();
    pass_until_targets(&mut e, P0);
    let both = [kit::obj(&e, P0, BEARS), kit::obj(&e, P1, BEARS)];
    kit::aim(&mut e, &both, &[]);
    kit::settle(&mut e);
    assert_eq!(both.map(|id| pt(&e, id)), [(3, 3); 2]);
}

/// "Whenever you attack, double the number of each kind of counter on each
/// Spider and legendary creature you control": every kind, and not on a Bear.
#[test]
fn an_attack_doubles_the_counters_of_spiders_and_legends() {
    let (mut e, miles) = turned();
    let (bears, hound) = (kit::obj(&e, P0, BEARS), kit::obj(&e, P0, LEGEND));
    kit::set_counters(&mut e, miles, CounterKind::Charge, 1);
    kit::set_counters(&mut e, miles, CounterKind::P1P1, 2);
    kit::set_counters(&mut e, hound, CounterKind::P1P1, 1);
    kit::set_counters(&mut e, bears, CounterKind::P1P1, 1);
    kit::attack(&mut e, &[bears]);
    kit::through_combat(&mut e);
    let count = |id: ObjectId, kind| e.state().object(id).unwrap().counters.get(kind);
    assert_eq!(count(miles, CounterKind::Charge), 2);
    assert_eq!(count(miles, CounterKind::P1P1), 4);
    assert_eq!(count(hound, CounterKind::P1P1), 2);
    assert_eq!(count(bears, CounterKind::P1P1), 1);
}

/// "Camouflage — {2}: Put a +1/+1 counter on Ultimate Spider-Man. He gains
/// hexproof and becomes colorless until end of turn."
#[test]
fn camouflage_hides_him_for_the_turn() {
    let (mut e, miles) = turned();
    kit::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    kit::use_ability(&mut e, P0, MILES, 0, &[], &[]);
    assert_eq!(pt(&e, miles), (5, 4));
    let colors =
        |e: &Engine<RegistryLookup>| e.state().object(miles).unwrap().characteristics().colors;
    assert!(keywords(&e, miles).contains(KeywordSet::HEXPROOF) && colors(&e).is_empty());
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert!(!keywords(&e, miles).contains(KeywordSet::HEXPROOF) && !colors(&e).is_empty());
    assert_eq!(pt(&e, miles), (5, 4));
}
