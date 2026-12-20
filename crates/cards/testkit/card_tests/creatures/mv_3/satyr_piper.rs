//! `creatures/mv_3/satyr_piper.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn satyr_piper() -> CardIndex {
    card_index("d15eed8e-6c2c-4427-9f72-a46e90c562b9")
}

/// "{3}{G}: Target creature must be blocked this turn if able."
#[test]
fn satyr_piper_forces_a_block_of_its_target() {
    let mut e = lk::game_now(
        SEED,
        &[satyr_piper(), index::GRIZZLY_BEARS, index::HILL_GIANT],
        &[index::WALL_OF_STONE],
        &[],
        &[],
    );
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    let giant = lk::obj(&e, P0, index::HILL_GIANT);
    let wall = lk::obj(&e, P1, index::WALL_OF_STONE);
    lk::float(
        &mut e,
        P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 3)],
    );
    lk::use_ability(&mut e, P0, satyr_piper(), 0, &[bears], &[]);
    lk::must_be_blocked(&mut e, bears, giant, wall);
}
