//! `cards/instants/mv_3/jund_charm.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "7bd2ac13-d598-4cf1-a483-2a6878aed93b"
fn jund_charm() -> CardIndex {
    card_index("7bd2ac13-d598-4cf1-a483-2a6878aed93b")
}

/// Jund Charm (`{B}{R}{G}`): mode 0 exiles target player's graveyard; mode 1
/// deals 2 damage to each creature; mode 2 puts two +1/+1 counters on target
/// creature.
#[test]
fn jund_charm_exercises_all_three_modes() {
    let mut engine = lk::game(
        SEED,
        &[index::SERRA_ANGEL, index::GRIZZLY_BEARS],
        &[index::SAVANNAH_LIONS],
        &[
            jund_charm(),
            jund_charm(),
            jund_charm(),
            index::SHOCK,
        ],
        &[index::FOREST, index::MOUNTAIN],
    );
    let angel = lk::obj(&engine, P0, index::SERRA_ANGEL);
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let lions = lk::obj(&engine, P1, index::SAVANNAH_LIONS);

    let p0_gy = hand_to_graveyard(&mut engine, P0, index::SHOCK);
    let p1_gy_a = hand_to_graveyard(&mut engine, P1, index::FOREST);
    let p1_gy_b = hand_to_graveyard(&mut engine, P1, index::MOUNTAIN);

    let brg = [
        (ManaColor::Black, 1),
        (ManaColor::Red, 1),
        (ManaColor::Green, 1),
    ];

    // Mode 0: exile target player's graveyard (P1 only; P0's graveyard stays).
    lk::float(&mut engine, P0, &brg);
    lk::cast_modal(&mut engine, P0, jund_charm(), 0, 0, &[], &[P1]);
    assert_eq!(lk::zone_of(&engine, p1_gy_a), Zone::Exile);
    assert_eq!(lk::zone_of(&engine, p1_gy_b), Zone::Exile);
    assert_eq!(lk::zone_of(&engine, p0_gy), Zone::Graveyard);

    // Mode 1: deal 2 damage to each creature (kills Bears and Lions; marks 2 on Angel).
    lk::float(&mut engine, P0, &brg);
    lk::cast_modal(&mut engine, P0, jund_charm(), 1, 0, &[], &[]);
    assert_eq!(lk::zone_of(&engine, bears), Zone::Graveyard);
    assert_eq!(lk::zone_of(&engine, lions), Zone::Graveyard);
    assert_eq!(lk::damage_on(&engine, angel), 2);

    // Mode 2: put two +1/+1 counters on target creature (Serra Angel -> 6/6).
    lk::float(&mut engine, P0, &brg);
    lk::cast_modal(&mut engine, P0, jund_charm(), 2, 0, &[angel], &[]);
    assert_eq!(counters_on(&engine, angel, CounterKind::P1P1), 2);
    assert_eq!(pt(&engine, angel), (6, 6));

    // Counters persist into the next turn.
    reach_their_main_phase(&mut engine, P1);
    reach_their_main_phase(&mut engine, P0);
    assert_eq!(counters_on(&engine, angel, CounterKind::P1P1), 2);
    assert_eq!(pt(&engine, angel), (6, 6));
}
