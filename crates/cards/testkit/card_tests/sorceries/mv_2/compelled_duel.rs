//! `sorceries/mv_2/compelled_duel.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn compelled_duel() -> CardIndex {
    card_index("256cc907-2a13-4f43-9d37-2e52034cdaf4")
}

/// "Target creature gets +3/+3 until end of turn and must be blocked this turn
/// if able.": the target alone, and only this turn.
#[test]
fn compelled_duel_makes_its_target_larger_and_forces_a_block_this_turn() {
    let mut e = lk::game_now(
        SEED,
        &[index::GRIZZLY_BEARS, index::HILL_GIANT],
        &[index::WALL_OF_STONE],
        &[compelled_duel()],
        &[],
    );
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    let giant = lk::obj(&e, P0, index::HILL_GIANT);
    let wall = lk::obj(&e, P1, index::WALL_OF_STONE);
    lk::float(
        &mut e,
        P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 1)],
    );
    lk::cast_at(&mut e, P0, compelled_duel(), &[bears], &[]);
    assert_eq!(pt(&e, bears), (5, 5));
    assert_eq!(pt(&e, giant), (3, 3));
    lk::must_be_blocked(&mut e, bears, giant, wall);

    // P0's next turn: the size and the requirement are gone.
    pass_until(&mut e, |e| e.state().turn.active == P1);
    pass_until(&mut e, |e| e.state().turn.active == P0);
    assert_eq!(pt(&e, bears), (2, 2));
    lk::attack(&mut e, &[bears]);
    lk::block(&mut e, &[]);
}
