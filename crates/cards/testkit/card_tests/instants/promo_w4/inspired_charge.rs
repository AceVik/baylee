//! `cards/instants/mv_4/inspired_charge.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "d465a3d6-5830-456c-8e7a-908b464db846"
fn inspired_charge() -> CardIndex {
    card_index("d465a3d6-5830-456c-8e7a-908b464db846")
}

/// Inspired Charge (`{2}{W}{W}`): gives creatures you control +2/+1 until end
/// of turn, leaving opponent's creatures unaffected and expiring at cleanup.
#[test]
fn inspired_charge_pumps_your_creatures_plus_2_1_until_end_of_turn() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::SAVANNAH_LIONS],
        &[index::HILL_GIANT],
        &[inspired_charge()],
        &[],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let lions = lk::obj(&engine, P0, index::SAVANNAH_LIONS);
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);

    lk::float(&mut engine, P0, &[(ManaColor::White, 4)]);
    cast_with_floating(&mut engine, P0, inspired_charge());
    lk::settle(&mut engine);

    assert_eq!(pt(&engine, bears), (4, 3));
    assert_eq!(pt(&engine, lions), (4, 2));
    assert_eq!(pt(&engine, giant), (3, 3), "opponent's creature unaffected");

    reach_their_main_phase(&mut engine, P1);
    reach_their_main_phase(&mut engine, P0);
    assert_eq!(pt(&engine, bears), (2, 2));
    assert_eq!(pt(&engine, lions), (2, 1));
}
