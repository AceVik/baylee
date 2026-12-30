#[test]
fn fifty_feet_of_rope_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0};
    let card = index::FIFTY_FEET_OF_ROPE;
    let core = index::FIRDOCH_CORE;
    let mut e = lk::game_now(SEED, &[card, core], &[], &[], &[]);

    let target = lk::obj(&e, P0, core);
    lk::use_ability(&mut e, P0, card, 0, &[target], &[]);
    assert!(lk::tapped(&e, lk::obj(&e, P0, card)));
}
