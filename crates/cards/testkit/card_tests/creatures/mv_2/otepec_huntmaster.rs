#[test]
fn otepec_huntmaster_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0};
    let card = index::OTEPEC_HUNTMASTER;
    let core = index::FIRDOCH_CORE;
    let mut e = lk::game_now(SEED, &[card, core], &[], &[], &[]);

    let target = lk::obj(&e, P0, core);
    lk::use_ability(&mut e, P0, card, 1, &[target], &[]);
    assert!(keywords(&e, target).contains(KeywordSet::HASTE));
}
