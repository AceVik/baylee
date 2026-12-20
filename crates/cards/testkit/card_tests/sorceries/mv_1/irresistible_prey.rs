//! `sorceries/mv_1/irresistible_prey.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn irresistible_prey() -> CardIndex {
    card_index("cb102767-f8d8-4477-9a24-07686870bda7")
}

/// "Target creature must be blocked this turn if able. Draw a card."
#[test]
fn irresistible_prey_forces_a_block_and_draws_a_card() {
    let mut e = lk::game_now(
        SEED,
        &[index::GRIZZLY_BEARS, index::HILL_GIANT],
        &[index::WALL_OF_STONE],
        &[irresistible_prey()],
        &[],
    );
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    let giant = lk::obj(&e, P0, index::HILL_GIANT);
    let wall = lk::obj(&e, P1, index::WALL_OF_STONE);
    let before = e.state().zones.list(ZoneLocation::Hand(P0)).len();
    lk::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    lk::cast_at(&mut e, P0, irresistible_prey(), &[bears], &[]);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(P0)).len(),
        before,
        "the sorcery left the hand and one card came"
    );
    assert_eq!(pt(&e, bears), (2, 2));
    lk::must_be_blocked(&mut e, bears, giant, wall);
}
