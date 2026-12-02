//! `cards/creatures/jud/phantom_nantuko.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn phantom_nantuko() -> CardIndex {
    card_index("0951b529-646c-4dfd-88ad-84ee117ce722")
}

/// Phantom Nantuko ({2}{G} 0/0 Insect Spirit):
/// "Trample"
/// "This creature enters with two +1/+1 counters on it."
/// "If damage would be dealt to this creature, prevent that damage. Remove a
/// +1/+1 counter from this creature."
/// "{T}: Put a +1/+1 counter on this creature."
#[test]
fn phantom_nantuko_grows_via_tap_tramples_and_prevents_damage() {
    let mut e = lk::game(
        SEED,
        &[],
        &[benalish_hero()],
        &[phantom_nantuko()],
        &[],
    );
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 3)]);
    cast_with_floating(&mut e, lk::P0, phantom_nantuko());
    lk::settle(&mut e);

    let nantuko = lk::obj(&e, lk::P0, phantom_nantuko());
    let hero = lk::obj(&e, lk::P1, benalish_hero());
    assert!(keywords(&e, nantuko).contains(KeywordSet::TRAMPLE));
    assert_eq!(pt(&e, nantuko), (2, 2));
    assert_eq!(counters_on(&e, nantuko, CounterKind::P1P1), 2);

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);

    activate(&mut e, lk::P0, phantom_nantuko(), 1);
    lk::settle(&mut e);
    assert!(lk::tapped(&e, nantuko));
    assert_eq!(counters_on(&e, nantuko, CounterKind::P1P1), 3);
    assert_eq!(pt(&e, nantuko), (3, 3));

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);

    let _ = lk::attack(&mut e, &[nantuko]);
    lk::block(&mut e, &[(hero, nantuko)]);
    lk::through_combat(&mut e);

    assert!(in_graveyard(&e, lk::P1, benalish_hero()).is_some());
    assert_eq!(lk::life(&e, lk::P1), 18);
    assert_eq!(counters_on(&e, nantuko, CounterKind::P1P1), 2);
    assert_eq!(pt(&e, nantuko), (2, 2));
    assert_eq!(lk::damage_on(&e, nantuko), 0);
}
