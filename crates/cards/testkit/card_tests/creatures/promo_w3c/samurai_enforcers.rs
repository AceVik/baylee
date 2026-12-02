//! Samurai Enforcers — {4}{W}{W} — Creature — Human Samurai (4/4)
//! "Bushido 2"

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn samurai_enforcers() -> CardIndex {
    card_index("9d0d19e4-34f9-4bfa-9c8b-74356d223a18")
}

#[test]
fn samurai_enforcers_bushido_2_triggers_once_when_blocked_and_when_blocking() {
    let mut e = lk::game(
        38,
        &[samurai_enforcers()],
        &[grizzly_bears(), scathe_zombies(), dragon_engine()],
        &[],
        &[],
    );
    let enforcers = lk::obj(&e, lk::P0, samurai_enforcers());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());
    let zombies = lk::obj(&e, lk::P1, scathe_zombies());
    let engine = lk::obj(&e, lk::P1, dragon_engine());

    let _ = lk::attack(&mut e, &[enforcers]);
    lk::block(&mut e, &[(bears, enforcers), (zombies, enforcers)]);
    lk::settle(&mut e);
    assert_eq!(pt(&e, enforcers), (6, 6));

    through_multiblock_combat(&mut e);
    assert!(in_graveyard(&e, lk::P1, grizzly_bears()).is_some());
    assert!(in_graveyard(&e, lk::P1, scathe_zombies()).is_some());
    assert!(on_battlefield(&e, lk::P0, samurai_enforcers()).is_some());

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, enforcers), (4, 4));
    reach_their_main_phase(&mut e, lk::P0);
    reach_their_main_phase(&mut e, lk::P1);
    let _ = lk::attack(&mut e, &[engine]);
    lk::block(&mut e, &[(enforcers, engine)]);
    lk::settle(&mut e);
    assert_eq!(pt(&e, enforcers), (6, 6));
    lk::through_combat(&mut e);
    assert!(in_graveyard(&e, lk::P1, dragon_engine()).is_some());
}
