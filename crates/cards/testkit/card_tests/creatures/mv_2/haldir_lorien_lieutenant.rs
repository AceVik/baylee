#[test]
fn haldir_lorien_lieutenant_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0};
    let card = index::HALDIR_LORIEN_LIEUTENANT;
    let core = index::FIRDOCH_CORE;
    // Keep the 0/0 Elf alive when starting with no X counters.
    let mut e = lk::game_now(SEED, &[index::GLORIOUS_ANTHEM, card, core], &[], &[], &[]);

    lk::float(&mut e, P0, &[(ManaColor::Green, 6)]);
    lk::use_ability(&mut e, P0, card, 0, &[], &[]);
    assert!(keywords(&e, lk::obj(&e, P0, core)).contains(KeywordSet::VIGILANCE));
}
