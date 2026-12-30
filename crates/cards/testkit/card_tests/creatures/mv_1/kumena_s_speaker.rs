#[test]
fn kumena_s_speaker_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0};
    let card = index::KUMENA_S_SPEAKER;
    let core = index::FIRDOCH_CORE;
    let e = lk::game_now(SEED, &[card, core], &[], &[], &[]);

    assert_eq!(pt(&e, lk::obj(&e, P0, card)), (2, 2));
}
