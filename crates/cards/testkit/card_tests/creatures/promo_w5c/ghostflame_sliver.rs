//! `cards/sets/2006/src/tsp/ghostflame_sliver.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn ghostflame_sliver() -> CardIndex {
    card_index("cb7d65f7-003f-46db-af71-7b575c713c6b")
}

#[test]
fn ghostflame_sliver_makes_all_slivers_colorless_while_non_slivers_keep_colors() {
    let e = lk::game(
        SEED,
        &[ghostflame_sliver(), muscle_sliver(), grizzly_bears()],
        &[plated_sliver()],
        &[],
        &[],
    );
    let ghost = lk::obj(&e, lk::P0, ghostflame_sliver());
    let muscle = lk::obj(&e, lk::P0, muscle_sliver());
    let bear = lk::obj(&e, lk::P0, grizzly_bears());
    let their_sliver = lk::obj(&e, lk::P1, plated_sliver());

    assert!(
        e.state()
            .object(ghost)
            .unwrap()
            .characteristics()
            .colors
            .is_empty()
    );
    assert!(
        e.state()
            .object(muscle)
            .unwrap()
            .characteristics()
            .colors
            .is_empty()
    );
    assert!(
        e.state()
            .object(their_sliver)
            .unwrap()
            .characteristics()
            .colors
            .is_empty()
    );
    assert!(
        !e.state()
            .object(bear)
            .unwrap()
            .characteristics()
            .colors
            .is_empty(),
        "non-Sliver keeps its color"
    );
}
