//! `cards/creatures/jud/phantom_nishoba.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn phantom_nishoba() -> CardIndex {
    card_index("e43e06fb-52b7-4f38-8fac-f31973b043f7")
}

/// Phantom Nishoba ({5}{G}{W} 0/0 Cat Beast Spirit):
/// "Trample"
/// "This creature enters with seven +1/+1 counters on it."
/// "Whenever this creature deals damage, you gain that much life."
/// "If damage would be dealt to this creature, prevent that damage. Remove a
/// +1/+1 counter from this creature."
#[test]
fn phantom_nishoba_tramples_gains_life_on_damage_and_prevents_damage() {
    let mut e = lk::game(
        SEED,
        &[],
        &[grizzly_bears()],
        &[phantom_nishoba(), index::SHOCK],
        &[],
    );
    let bears = lk::obj(&e, lk::P1, grizzly_bears());

    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Green, 1),
            (ManaColor::White, 1),
            (ManaColor::Colorless, 5),
        ],
    );
    cast_with_floating(&mut e, lk::P0, phantom_nishoba());
    lk::settle(&mut e);

    let nishoba = lk::obj(&e, lk::P0, phantom_nishoba());
    assert!(keywords(&e, nishoba).contains(KeywordSet::TRAMPLE));
    assert_eq!(pt(&e, nishoba), (7, 7));
    assert_eq!(counters_on(&e, nishoba, CounterKind::P1P1), 7);

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);

    let _ = lk::attack(&mut e, &[nishoba]);
    lk::block(&mut e, &[(bears, nishoba)]);
    lk::through_combat(&mut e);

    assert!(in_graveyard(&e, lk::P1, grizzly_bears()).is_some());
    assert_eq!(lk::life(&e, lk::P1), 15);
    assert_eq!(lk::life(&e, lk::P0), 27);
    assert_eq!(counters_on(&e, nishoba, CounterKind::P1P1), 6);
    assert_eq!(pt(&e, nishoba), (6, 6));
    assert_eq!(lk::damage_on(&e, nishoba), 0);

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, index::SHOCK, &[nishoba], &[]);
    assert_eq!(counters_on(&e, nishoba, CounterKind::P1P1), 5);
    assert_eq!(pt(&e, nishoba), (5, 5));
    assert_eq!(lk::damage_on(&e, nishoba), 0);
    assert_eq!(lk::life(&e, lk::P0), 27);
}
