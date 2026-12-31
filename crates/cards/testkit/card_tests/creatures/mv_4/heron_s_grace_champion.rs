#[test]
fn heron_s_grace_champion_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0};
    let card = index::HERON_S_GRACE_CHAMPION;
    let core = index::FIRDOCH_CORE;
    let mut e = lk::game_now(SEED, &[core], &[], &[card], &[]);

    lk::float(&mut e, P0, &ManaColor::ALL.map(|c| (c, 5)));
    lk::cast_at(&mut e, P0, card, &[], &[]);
    assert!(keywords(&e, lk::obj(&e, P0, core)).contains(KeywordSet::LIFELINK));
}
