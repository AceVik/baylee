#[test]
fn battle_cry_goblin_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0};
    let card = index::BATTLE_CRY_GOBLIN;
    let core = index::FIRDOCH_CORE;
    let mut e = lk::game_now(SEED, &[card, core], &[], &[], &[]);

    lk::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    lk::use_ability(&mut e, P0, card, 0, &[], &[]);
    assert!(keywords(&e, lk::obj(&e, P0, core)).contains(KeywordSet::HASTE));
}
