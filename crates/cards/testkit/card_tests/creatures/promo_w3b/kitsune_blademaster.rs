//! `crates/cards/sets/2004/src/chk/kitsune_blademaster.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn kitsune_blademaster() -> CardIndex {
    card_index("2db73fff-1a89-4006-945d-a244ff2f0bef")
}

/// Kitsune Blademaster ({2}{W} 2/2 Fox Samurai):
/// "First strike. Bushido 1 (Whenever this creature blocks or becomes blocked,
/// it gets +1/+1 until end of turn.)"
#[test]
fn kitsune_blademaster_first_strike_and_bushido_1_beat_a_3_3_blocker_unharmed() {
    let mut e = lk::game(
        SEED,
        &[kitsune_blademaster()],
        &[index::HILL_GIANT],
        &[],
        &[],
    );
    let blademaster = lk::obj(&e, lk::P0, kitsune_blademaster());
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);

    assert_eq!(pt(&e, blademaster), (2, 2));

    let offer = lk::attack(&mut e, &[blademaster]);
    assert!(lk::may_block(&offer, giant, blademaster));
    lk::block(&mut e, &[(giant, blademaster)]);
    lk::through_combat(&mut e);

    // Bushido 1 makes it a 3/3 with First Strike, killing the 3/3 Hill Giant unharmed.
    assert_eq!(lk::zone_of(&e, giant), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, blademaster), Zone::Battlefield);
    assert_eq!(pt(&e, blademaster), (3, 3));
    assert_eq!(lk::damage_on(&e, blademaster), 0);

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, blademaster), (2, 2));
}
