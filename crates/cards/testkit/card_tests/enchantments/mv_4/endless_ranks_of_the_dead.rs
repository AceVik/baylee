#[test]
fn endless_ranks_of_the_dead_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0};
    let card = index::ENDLESS_RANKS_OF_THE_DEAD;
    let core = index::FIRDOCH_CORE;
    let e = lk::game_now(SEED, &[card, core, index::SCATHE_ZOMBIES], &[], &[], &[]);

    assert_eq!(tokens_of(&e, P0).len(), 1);
}
