//! `cards/instants/mv_1/tainted_strike.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "95a53dd7-76dc-46f1-8833-fafd02ba49c4"
fn tainted_strike() -> CardIndex {
    card_index("95a53dd7-76dc-46f1-8833-fafd02ba49c4")
}

/// Tainted Strike (`{B}`): gives target creature +1/+0 and infect until end of
/// turn so combat damage gives the defending player poison counters instead of
/// life loss, then expires at cleanup.
#[test]
fn tainted_strike_pumps_grants_infect_for_poison_damage_and_expires() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[],
        &[tainted_strike()],
        &[],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);

    lk::float(&mut engine, P0, &[(ManaColor::Black, 1)]);
    lk::cast_at(&mut engine, P0, tainted_strike(), &[bears], &[]);
    assert_eq!(pt(&engine, bears), (3, 2));
    assert!(keywords(&engine, bears).contains(KeywordSet::INFECT));

    // Unblocked 3/2 with infect gives P1 3 poison counters and 0 life loss.
    let _ = lk::attack(&mut engine, &[bears]);
    lk::block(&mut engine, &[]);
    lk::through_combat(&mut engine);
    assert_eq!(lk::life(&engine, P1), 20);
    assert_eq!(engine.state().players[1].poison, 3);

    // Pump and infect wear off next turn.
    reach_their_main_phase(&mut engine, P1);
    reach_their_main_phase(&mut engine, P0);
    assert_eq!(pt(&engine, bears), (2, 2));
    assert!(!keywords(&engine, bears).contains(KeywordSet::INFECT));
}
