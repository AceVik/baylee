//! Karstoderm — {2}{G}{G} — Creature — Beast (0/0)
//! "This creature enters with five +1/+1 counters on it.
//!  Whenever an artifact enters, remove a +1/+1 counter from this creature."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn karstoderm() -> CardIndex {
    card_index("6025ce2f-d527-457c-866c-cb5c119d0bf4")
}

fn welding_jar() -> CardIndex {
    card_index("e4a6c421-bef1-4360-a2dc-ae9c61d86b2f")
}

fn ornithopter() -> CardIndex {
    card_index("a3a98bc9-caa0-49b7-951c-fe4e4f54e4ba")
}

#[test]
fn karstoderm_enters_with_five_counters_and_loses_one_per_artifact_entering() {
    let mut e = lk::game(
        14,
        &[],
        &[],
        &[karstoderm(), welding_jar(), welding_jar()],
        &[ornithopter(), ornithopter(), welding_jar()],
    );
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 4)]);
    cast_with_floating(&mut e, lk::P0, karstoderm());
    lk::settle(&mut e);
    let beast = lk::obj(&e, lk::P0, karstoderm());
    assert_eq!(counters_on(&e, beast, CounterKind::P1P1), 5);
    assert_eq!(pt(&e, beast), (5, 5));

    cast_with_floating(&mut e, lk::P0, welding_jar());
    lk::settle(&mut e);
    assert_eq!(counters_on(&e, beast, CounterKind::P1P1), 4);
    assert_eq!(pt(&e, beast), (4, 4));

    reach_their_main_phase(&mut e, lk::P1);
    cast_with_floating(&mut e, lk::P1, ornithopter());
    lk::settle(&mut e);
    assert_eq!(counters_on(&e, beast, CounterKind::P1P1), 3);

    cast_with_floating(&mut e, lk::P1, ornithopter());
    lk::settle(&mut e);
    cast_with_floating(&mut e, lk::P1, welding_jar());
    lk::settle(&mut e);
    assert_eq!(counters_on(&e, beast, CounterKind::P1P1), 1);

    reach_their_main_phase(&mut e, lk::P0);
    cast_with_floating(&mut e, lk::P0, welding_jar());
    lk::settle(&mut e);
    assert!(on_battlefield(&e, lk::P0, karstoderm()).is_none());
    assert!(in_graveyard(&e, lk::P0, karstoderm()).is_some());
}
