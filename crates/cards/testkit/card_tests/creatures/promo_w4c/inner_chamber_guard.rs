//! Inner-Chamber Guard — {1}{W} — Creature — Human Samurai (0/2)
//! "Bushido 2"

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn inner_chamber_guard() -> CardIndex {
    card_index("ea5e8920-1343-4335-b516-6db43c3bfeb0")
}

#[test]
fn inner_chamber_guard_bushido_2_boosts_when_blocked_and_when_blocking() {
    let mut e = lk::game(
        29,
        &[inner_chamber_guard()],
        &[grizzly_bears(), savannah_lions()],
        &[],
        &[],
    );
    let guard = lk::obj(&e, lk::P0, inner_chamber_guard());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());
    let lions = lk::obj(&e, lk::P1, savannah_lions());
    assert_eq!(pt(&e, guard), (0, 2));

    let _ = lk::attack(&mut e, &[guard]);
    lk::block(&mut e, &[(bears, guard)]);
    lk::settle(&mut e);
    assert_eq!(pt(&e, guard), (2, 4));
    lk::through_combat(&mut e);
    assert!(in_graveyard(&e, lk::P1, grizzly_bears()).is_some());
    assert!(on_battlefield(&e, lk::P0, inner_chamber_guard()).is_some());

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, guard), (0, 2));
    let _ = lk::attack(&mut e, &[lions]);
    lk::block(&mut e, &[(guard, lions)]);
    lk::settle(&mut e);
    assert_eq!(pt(&e, guard), (2, 4));
    lk::through_combat(&mut e);
    assert!(in_graveyard(&e, lk::P1, savannah_lions()).is_some());
}
