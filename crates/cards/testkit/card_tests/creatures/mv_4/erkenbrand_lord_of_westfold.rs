#[test]
fn erkenbrand_lord_of_westfold_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0};
    let card = index::ERKENBRAND_LORD_OF_WESTFOLD;
    let core = index::FIRDOCH_CORE;
    let mut e = lk::game_now(SEED, &[card], &[], &[core], &[]);

    lk::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    lk::cast_at(&mut e, P0, core, &[], &[]);
    let source = lk::obj(&e, P0, card);
    let before = pt(&e, source);
    lk::next_main(&mut e, lk::P1);
    assert_eq!(pt(&e, source).0 + 1, before.0);
}
