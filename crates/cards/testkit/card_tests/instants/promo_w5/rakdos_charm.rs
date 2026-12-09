//! `sets/2012/src/rtr/rakdos_charm.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn rakdos_charm() -> CardIndex {
    card_index("5e62b51d-faec-4aa0-9504-cf2c282d08ea")
}

/// Rakdos Charm (`5e62b51d-faec-4aa0-9504-cf2c282d08ea`) — {B}{R} Instant:
/// Choose one — Exile target player's graveyard; or destroy target artifact; or each creature
/// deals 1 damage to its controller.
#[test]
fn rakdos_charm_mode_0_exiles_graveyard_and_mode_1_destroys_artifact() {
    let mut e = lk::game(
        SEED,
        &[],
        &[index::SOL_RING],
        &[rakdos_charm(), rakdos_charm()],
        &[index::SHOCK, index::OPT],
    );
    let ring = lk::obj(&e, P1, index::SOL_RING);
    let c1 = hand_to_graveyard(&mut e, P1, index::SHOCK);
    let c2 = hand_to_graveyard(&mut e, P1, index::OPT);

    // Mode 0: exile target player's graveyard.
    lk::float(&mut e, P0, &[(ManaColor::Black, 1), (ManaColor::Red, 1)]);
    lk::cast_modal(&mut e, P0, rakdos_charm(), 0, 0, &[], &[P1]);
    assert_eq!(lk::zone_of(&e, c1), Zone::Exile);
    assert_eq!(lk::zone_of(&e, c2), Zone::Exile);
    assert!(e.state().zones.list(ZoneLocation::Graveyard(P1)).is_empty());

    // Mode 1: destroy target artifact.
    lk::float(&mut e, P0, &[(ManaColor::Black, 1), (ManaColor::Red, 1)]);
    lk::cast_modal(&mut e, P0, rakdos_charm(), 1, 0, &[ring], &[]);
    assert_eq!(lk::zone_of(&e, ring), Zone::Graveyard);
}

#[test]
fn rakdos_charm_mode_2_makes_each_creature_deal_one_damage_to_its_controller() {
    let mut e = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[
            index::GRIZZLY_BEARS,
            index::HILL_GIANT,
            index::SAVANNAH_LIONS,
        ],
        &[rakdos_charm()],
        &[],
    );

    lk::float(&mut e, P0, &[(ManaColor::Black, 1), (ManaColor::Red, 1)]);
    lk::cast_modal(&mut e, P0, rakdos_charm(), 2, 0, &[], &[]);

    assert_eq!(lk::life(&e, P0), 19, "P0 controls 1 creature");
    assert_eq!(lk::life(&e, P1), 17, "P1 controls 3 creatures");
}
