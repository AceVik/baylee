#[test]
fn eowyn_shieldmaiden_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0};
    let card = index::EOWYN_SHIELDMAIDEN;
    let core = index::FIRDOCH_CORE;
    let mut e = lk::game_now(SEED, &[card], &[], &[core], &[]);

    lk::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    lk::cast_at(&mut e, P0, core, &[], &[]);
    lk::attackers_offered(&mut e);
    assert_eq!(tokens_of(&e, P0).len(), 2);
}
