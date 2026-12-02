//! `cards/creatures/jud/phantom_flock.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn phantom_flock() -> CardIndex {
    card_index("bcded242-6e54-416f-bdc8-093211c50e3f")
}

/// Phantom Flock ({3}{W}{W} 0/0 Bird Soldier Spirit):
/// "Flying"
/// "This creature enters with three +1/+1 counters on it."
/// "If damage would be dealt to this creature, prevent that damage. Remove a
/// +1/+1 counter from this creature."
#[test]
fn phantom_flock_flies_and_loses_one_counter_per_prevented_damage_event() {
    let mut e = lk::game(
        SEED,
        &[],
        &[grizzly_bears(), wind_drake()],
        &[phantom_flock(), index::SHOCK, index::SHOCK],
        &[],
    );
    let bears = lk::obj(&e, lk::P1, grizzly_bears());
    let drake = lk::obj(&e, lk::P1, wind_drake());

    lk::float(&mut e, lk::P0, &[(ManaColor::White, 5)]);
    cast_with_floating(&mut e, lk::P0, phantom_flock());
    lk::settle(&mut e);

    let flock = lk::obj(&e, lk::P0, phantom_flock());
    assert!(keywords(&e, flock).contains(KeywordSet::FLYING));
    assert_eq!(pt(&e, flock), (3, 3));
    assert_eq!(counters_on(&e, flock, CounterKind::P1P1), 3);

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);

    let offer = lk::attack(&mut e, &[flock]);
    assert!(!lk::may_block(&offer, bears, flock));
    assert!(lk::may_block(&offer, drake, flock));
    lk::block(&mut e, &[(drake, flock)]);
    lk::through_combat(&mut e);

    assert!(in_graveyard(&e, lk::P1, wind_drake()).is_some());
    assert_eq!(counters_on(&e, flock, CounterKind::P1P1), 2);
    assert_eq!(pt(&e, flock), (2, 2));
    assert_eq!(lk::damage_on(&e, flock), 0);

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, index::SHOCK, &[flock], &[]);
    assert_eq!(counters_on(&e, flock, CounterKind::P1P1), 1);
    assert_eq!(pt(&e, flock), (1, 1));

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, index::SHOCK, &[flock], &[]);
    assert!(in_graveyard(&e, lk::P0, phantom_flock()).is_some());
}
