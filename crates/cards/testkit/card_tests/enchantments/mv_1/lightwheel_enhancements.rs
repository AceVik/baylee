#[test]
fn lightwheel_enhancements_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0};
    let card = index::LIGHTWHEEL_ENHANCEMENTS;
    let mut e = lk::game_now(SEED, &[index::SMUGGLER_S_COPTER], &[], &[card], &[]);

    let target = lk::obj(&e, P0, index::SMUGGLER_S_COPTER);
    lk::float(&mut e, P0, &[(ManaColor::White, 4)]);
    lk::cast_at(&mut e, P0, card, &[target], &[]);
    assert!(keywords(&e, target).contains(KeywordSet::VIGILANCE));
}
