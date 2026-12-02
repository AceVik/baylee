//! `cards/instants/mv_3/grixis_charm.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "387ae7be-1cb5-4ae8-bb63-edf4941945a9"
fn grixis_charm() -> CardIndex {
    card_index("387ae7be-1cb5-4ae8-bb63-edf4941945a9")
}

/// Grixis Charm (`{U}{B}{R}`): mode 0 bounces target permanent; mode 1 gives
/// target creature -4/-4 until end of turn; mode 2 gives creatures you control
/// +2/+0 until end of turn.
#[test]
fn grixis_charm_exercises_all_three_modes() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::SOL_RING, index::SERRA_ANGEL, index::HILL_GIANT],
        &[grixis_charm(), grixis_charm(), grixis_charm()],
        &[],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let ring = lk::obj(&engine, P1, index::SOL_RING);
    let angel = lk::obj(&engine, P1, index::SERRA_ANGEL);
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);

    let ubr = [
        (ManaColor::Blue, 1),
        (ManaColor::Black, 1),
        (ManaColor::Red, 1),
    ];

    // Mode 0: return target permanent to owner's hand.
    lk::float(&mut engine, P0, &ubr);
    lk::cast_modal(&mut engine, P0, grixis_charm(), 0, 0, &[ring], &[]);
    assert_eq!(lk::zone_of(&engine, ring), Zone::Hand);

    // Mode 1: target creature gets -4/-4 until end of turn (kills 4/4 Angel).
    lk::float(&mut engine, P0, &ubr);
    lk::cast_modal(&mut engine, P0, grixis_charm(), 1, 0, &[angel], &[]);
    assert_eq!(lk::zone_of(&engine, angel), Zone::Graveyard);

    // Mode 2: creatures you control get +2/+0 until end of turn.
    lk::float(&mut engine, P0, &ubr);
    lk::cast_modal(&mut engine, P0, grixis_charm(), 2, 0, &[], &[]);
    assert_eq!(pt(&engine, bears), (4, 2));
    assert_eq!(pt(&engine, giant), (3, 3), "opponent's creature unaffected");

    reach_their_main_phase(&mut engine, P1);
    reach_their_main_phase(&mut engine, P0);
    assert_eq!(pt(&engine, bears), (2, 2));
}
