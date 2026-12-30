#[test]
fn olivia_voldaren_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0, P1};
    let card = index::OLIVIA_VOLDAREN;
    let core = index::FIRDOCH_CORE;
    let mut e = lk::game_now(SEED, &[card], &[core], &[], &[]);

    let target = lk::obj(&e, P1, core);
    lk::float(&mut e, P0, &[(ManaColor::Black, 5)]);
    lk::use_ability(&mut e, P0, card, 1, &[target], &[]);
    assert_eq!(lk::obj(&e, P0, core), target);
}
