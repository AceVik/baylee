#[test]
fn arahbo_roar_of_the_world_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0};
    let card = index::ARAHBO_ROAR_OF_THE_WORLD;
    let core = index::FIRDOCH_CORE;
    let mut e = lk::game_now(SEED, &[card, core], &[], &[], &[]);

    let target = lk::obj(&e, P0, core);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[target], &[]);
    lk::settle(&mut e);
}
