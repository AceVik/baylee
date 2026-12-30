#[test]
fn tilonalli_s_knight_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0};
    let card = index::TILONALLI_S_KNIGHT;
    let core = index::FIRDOCH_CORE;
    let mut e = lk::game_now(SEED, &[card, core], &[], &[], &[]);

    let knight = lk::obj(&e, P0, card);
    let initial = pt(&e, knight);
    lk::attack(&mut e, &[knight]);
    assert_eq!(pt(&e, knight), (initial.0 + 1, initial.1 + 1));
}
