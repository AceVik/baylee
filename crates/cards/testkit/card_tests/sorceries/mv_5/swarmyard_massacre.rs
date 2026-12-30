#[test]
fn swarmyard_massacre_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0, P1};
    let card = index::SWARMYARD_MASSACRE;
    let core = index::FIRDOCH_CORE;
    let mut e = lk::game_now(SEED, &[core], &[index::HILL_GIANT], &[card], &[]);

    let giant = lk::obj(&e, P1, index::HILL_GIANT);
    lk::float(&mut e, P0, &[(ManaColor::Black, 5)]);
    lk::cast_at(&mut e, P0, card, &[], &[]);
    assert_eq!(pt(&e, giant), (1, 1));
}
