//! `sorceries/mv_4/emergent_growth.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn emergent_growth() -> CardIndex {
    card_index("2afd64dd-94b3-4bc6-8411-465b3e07f3c9")
}

/// "Target creature gets +5/+5 until end of turn and must be blocked this turn
/// if able."
#[test]
fn emergent_growth_makes_its_target_larger_and_forces_a_block() {
    let mut e = lk::game_now(
        SEED,
        &[index::GRIZZLY_BEARS, index::HILL_GIANT],
        &[index::WALL_OF_STONE],
        &[emergent_growth()],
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
    lk::cast_at(&mut e, P0, emergent_growth(), &[bears], &[]);
    assert_eq!(pt(&e, bears), (7, 7));
    assert_eq!(pt(&e, giant), (3, 3));
    lk::must_be_blocked(&mut e, bears, giant, wall);
}
