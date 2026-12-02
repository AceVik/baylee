//! `cards/instants/mv_5/lost_in_the_mist.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "98014ad2-7a2b-45f5-808c-edd4d0b2c597"
fn lost_in_the_mist() -> CardIndex {
    card_index("98014ad2-7a2b-45f5-808c-edd4d0b2c597")
}

/// Lost in the Mist (`{3}{U}{U}`): counters target spell and returns target
/// permanent to its owner's hand.
#[test]
fn lost_in_the_mist_counters_spell_and_bounces_permanent() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::SOL_RING],
        &[lost_in_the_mist()],
        &[index::SHOCK],
    );
    let ring = lk::obj(&engine, P1, index::SOL_RING);

    reach_their_main_phase(&mut engine, P1);
    lk::float(&mut engine, P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut engine, P1, index::SHOCK);
    lk::aim(&mut engine, &[], &[P0]);
    let shock_id = on_stack(&engine, index::SHOCK).expect("Shock on stack");
    lk::pass_once(&mut engine);

    lk::float(&mut engine, P0, &[(ManaColor::Blue, 5)]);
    cast_with_floating(&mut engine, P0, lost_in_the_mist());
    lk::aim(&mut engine, &[shock_id], &[]);
    lk::aim(&mut engine, &[ring], &[]);
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, shock_id), Zone::Graveyard);
    assert_eq!(lk::life(&engine, P0), 20, "countered Shock dealt no damage");
    assert_eq!(lk::zone_of(&engine, ring), Zone::Hand);
}
