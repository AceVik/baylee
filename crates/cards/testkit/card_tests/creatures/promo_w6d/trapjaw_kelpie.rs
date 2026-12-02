//! Behavioral tests for Trapjaw Kelpie.

#[allow(clippy::wildcard_imports)]
use super::*;

fn trapjaw_kelpie() -> CardIndex {
    card_index("0d6fccd5-ec14-4da6-972e-b2f5502818a4")
}

#[test]
fn trapjaw_kelpie_flashes_in_on_opponents_turn_and_persists_once() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, island())
        .battlefield(
            0,
            &[island(), island(), island(), island(), island(), island()],
        )
        .hand(0, &[trapjaw_kelpie()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);
    reach_their_main_phase(&mut engine, p1);

    // Opponent passes priority in their main phase; p0 casts Trapjaw Kelpie with Flash.
    engine.apply(p1, PlayerAction::PassPriority).unwrap();
    cast_from_hand(&mut engine, p0, trapjaw_kelpie());
    pass_until(&mut engine, stack_is_empty);

    let kelpie = on_battlefield(&engine, p0, trapjaw_kelpie()).expect("kelpie flashed in");
    assert_eq!(pt(&engine, kelpie), (3, 3));
    assert!(keywords(&engine, kelpie).contains(KeywordSet::FLASH));
    assert!(keywords(&engine, kelpie).contains(KeywordSet::PERSIST));

    kill(&mut engine, kelpie);
    let persisted = on_battlefield(&engine, p0, trapjaw_kelpie()).expect("kelpie persisted");
    assert_eq!(counters_on(&engine, persisted, CounterKind::M1M1), 1);
    assert_eq!(pt(&engine, persisted), (2, 2));

    kill(&mut engine, persisted);
    assert!(on_battlefield(&engine, p0, trapjaw_kelpie()).is_none());
    assert!(in_graveyard(&engine, p0, trapjaw_kelpie()).is_some());
}
