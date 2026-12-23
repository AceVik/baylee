//! Final Punishment, played after combat and burn on the same player.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("74344ca9-b057-4864-a374-3b399389765f")
}

#[test]
fn combat_and_burn_are_lost_a_second_time() {
    let mut e = kit::game_now(
        SEED,
        &[gray_ogre()],
        &[],
        &[card(), index::LIGHTNING_BOLT],
        &[],
    );
    let ogre = kit::obj(&e, P0, gray_ogre());
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P0, index::LIGHTNING_BOLT, &[], &[P1]);
    kit::declare(&mut e, &[ogre]);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 15);
    kit::float(&mut e, P0, &[(ManaColor::Black, 5)]);
    kit::cast_at(&mut e, P0, card(), &[], &[P1]);
    assert_eq!(kit::life(&e, P1), 10, "three and two again");
    assert_eq!(kit::life(&e, P0), 20);
}

/// Life paid, lost or gained is no damage.
#[test]
fn lost_life_is_not_damage() {
    let mut e = kit::game_now(
        SEED,
        &[],
        &[],
        &[card(), card(), index::LIGHTNING_HELIX],
        &[],
    );
    kit::float(&mut e, P0, &[(ManaColor::Red, 1), (ManaColor::White, 1)]);
    kit::cast_at(&mut e, P0, index::LIGHTNING_HELIX, &[], &[P1]);
    kit::float(&mut e, P0, &[(ManaColor::Black, 5)]);
    kit::cast_at(&mut e, P0, card(), &[], &[P1]);
    assert_eq!(kit::life(&e, P1), 14);
    kit::float(&mut e, P0, &[(ManaColor::Black, 5)]);
    kit::cast_at(&mut e, P0, card(), &[], &[P1]);
    assert_eq!(kit::life(&e, P1), 11, "three damage still, not six");
    assert_eq!(kit::life(&e, P0), 23);
}
