#[test]
fn misery_charm_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0, P1};
    let card = index::MISERY_CHARM;
    let core = index::FIRDOCH_CORE;
    let mut e = lk::game_now(SEED, &[], &[core], &[card], &[]);

    let target = lk::obj(&e, P1, core);
    lk::float(&mut e, P0, &[(ManaColor::Black, 1)]);
    lk::announce(&mut e, P0, card, 0, 0, &[target], &[]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, target), Zone::Graveyard);
}
