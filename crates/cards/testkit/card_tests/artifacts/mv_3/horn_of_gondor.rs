#[test]
fn horn_of_gondor_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0};
    let card = index::HORN_OF_GONDOR;
    let core = index::FIRDOCH_CORE;
    let mut e = lk::game_now(SEED, &[card, core], &[], &[], &[]);

    lk::float(&mut e, P0, &[(ManaColor::White, 3)]);
    lk::use_ability(&mut e, P0, card, 1, &[], &[]);
    assert_eq!(tokens_of(&e, P0).len(), 1);
}
