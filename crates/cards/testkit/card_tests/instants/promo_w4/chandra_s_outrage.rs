//! `cards/instants/mv_4/chandra_s_outrage.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "47437865-0032-4f47-b0ab-034cc841bb84"
fn chandra_s_outrage() -> CardIndex {
    card_index("47437865-0032-4f47-b0ab-034cc841bb84")
}

/// Chandra's Outrage (`{2}{R}{R}`): deals 4 damage to target creature and 2
/// damage to that creature's controller.
#[test]
fn chandra_s_outrage_deals_four_to_creature_and_two_to_its_controller() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::OBSIANUS_GOLEM],
        &[chandra_s_outrage()],
        &[],
    );
    let golem = lk::obj(&engine, P1, index::OBSIANUS_GOLEM);

    lk::float(&mut engine, P0, &[(ManaColor::Red, 4)]);
    lk::cast_at(&mut engine, P0, chandra_s_outrage(), &[golem], &[]);

    assert_eq!(lk::damage_on(&engine, golem), 4);
    assert_eq!(lk::life(&engine, P1), 18);
    assert_eq!(lk::life(&engine, P0), 20);
}
