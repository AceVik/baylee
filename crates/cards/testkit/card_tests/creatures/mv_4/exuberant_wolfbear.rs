#[test]
fn exuberant_wolfbear_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0};
    let card = index::EXUBERANT_WOLFBEAR;
    let core = index::FIRDOCH_CORE;
    let mut e = lk::game_now(SEED, &[card, core], &[], &[], &[]);

    let target = lk::obj(&e, P0, core);
    let attacker = lk::obj(&e, P0, card);
    lk::attack_to_target(&mut e, attacker);
    lk::aim(&mut e, &[target], &[]);
    lk::go_on(&mut e);
    lk::may(&mut e, P0, true);
}
