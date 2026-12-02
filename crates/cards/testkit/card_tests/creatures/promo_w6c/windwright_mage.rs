//! `cards/sets/2008/src/ala/windwright_mage.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_engine::event::Cause;

fn windwright_mage() -> CardIndex {
    card_index("2f051ee4-9f2e-414d-b763-5fd78f2d4e1b")
}

#[test]
fn windwright_mage_has_lifelink_and_gains_flying_with_artifact_in_graveyard() {
    let mut e = lk::game(
        SEED,
        &[windwright_mage()],
        &[llanowar_elves()],
        &[sol_ring()],
        &[],
    );
    let mage = lk::obj(&e, lk::P0, windwright_mage());
    let elf = lk::obj(&e, lk::P1, llanowar_elves());
    let ring = in_hand(&e, lk::P0, sol_ring()).unwrap();

    assert!(keywords(&e, mage).contains(KeywordSet::LIFELINK));
    assert!(!keywords(&e, mage).contains(KeywordSet::FLYING));

    let _ = lk::attack(&mut e, &[mage]);
    lk::block(&mut e, &[(elf, mage)]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P0), 22, "lifelink heals on combat damage");

    e.dev_state_mut(lk::P0)
        .unwrap()
        .move_object(ring, ZoneLocation::Graveyard(lk::P0), ZonePosition::Top, Cause::Effect)
        .unwrap();
    e.refresh_offer();
    assert!(keywords(&e, mage).contains(KeywordSet::FLYING));
}
