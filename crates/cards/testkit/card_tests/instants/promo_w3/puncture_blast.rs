//! `cards/instants/mv_3/puncture_blast.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "e296581d-01ac-43bf-898c-2edb4c81bcbe"
fn puncture_blast() -> CardIndex {
    card_index("e296581d-01ac-43bf-898c-2edb4c81bcbe")
}

/// Puncture Blast (`{2}{R}`, Wither): deals 3 damage to a creature in the form
/// of three persistent -1/-1 counters (no marked damage), and deals 3 normal
/// damage to a player.
#[test]
fn puncture_blast_deals_wither_counters_to_creature_and_life_loss_to_player() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::OBSIANUS_GOLEM],
        &[puncture_blast(), puncture_blast()],
        &[],
    );
    let golem = lk::obj(&engine, P1, index::OBSIANUS_GOLEM);

    // 3 wither damage to 4/6 Obsianus Golem -> three -1/-1 counters, 1/3, 0 marked damage.
    lk::float(&mut engine, P0, &[(ManaColor::Red, 3)]);
    lk::cast_at(&mut engine, P0, puncture_blast(), &[golem], &[]);
    assert_eq!(counters_on(&engine, golem, CounterKind::M1M1), 3);
    assert_eq!(lk::damage_on(&engine, golem), 0);
    assert_eq!(pt(&engine, golem), (1, 3));

    // 3 damage to P1 -> normal life loss (20 -> 17).
    lk::float(&mut engine, P0, &[(ManaColor::Red, 3)]);
    lk::cast_at(&mut engine, P0, puncture_blast(), &[], &[P1]);
    assert_eq!(lk::life(&engine, P1), 17);

    // -1/-1 counters persist across turns.
    reach_their_main_phase(&mut engine, P1);
    reach_their_main_phase(&mut engine, P0);
    assert_eq!(counters_on(&engine, golem, CounterKind::M1M1), 3);
    assert_eq!(pt(&engine, golem), (1, 3));
}
