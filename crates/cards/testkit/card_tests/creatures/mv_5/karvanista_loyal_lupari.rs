#[test]
fn karvanista_loyal_lupari_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0};
    let card = index::KARVANISTA_LOYAL_LUPARI;
    let core = index::FIRDOCH_CORE;
    let mut e = lk::game_now(SEED, &[card, core], &[], &[], &[]);

    let attacker = lk::obj(&e, P0, card);
    lk::attack(&mut e, &[attacker]);
    assert_eq!(
        counters_on(
            &e,
            lk::obj(&e, P0, core),
            baylee_cards_dsl::CounterKind::P1P1
        ),
        1
    );
}
