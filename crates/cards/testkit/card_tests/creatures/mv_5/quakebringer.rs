#[test]
fn quakebringer_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0, P1};
    let card = index::QUAKEBRINGER;
    let core = index::FIRDOCH_CORE;
    let mut e = lk::game_now(SEED, &[core], &[], &[card], &[]);

    hand_to_graveyard(&mut e, P0, card);
    lk::next_main(&mut e, P1);
    lk::next_main(&mut e, P0);
    assert_eq!(lk::life(&e, P1), 18);
}
