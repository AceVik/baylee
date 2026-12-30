#[test]
fn galadriel_elven_queen_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0};
    let card = index::GALADRIEL_ELVEN_QUEEN;
    let core = index::FIRDOCH_CORE;
    let mut e = lk::game_now(SEED, &[card], &[], &[core], &[]);

    lk::float(&mut e, P0, &[(ManaColor::Green, 3)]);
    lk::cast_at(&mut e, P0, core, &[], &[]);
    pass_until(&mut e, |e| !matches!(e.pending(), Pending::Priority { .. }));
    assert!(!matches!(e.pending(), Pending::ChooseAttackers { .. }));
}
