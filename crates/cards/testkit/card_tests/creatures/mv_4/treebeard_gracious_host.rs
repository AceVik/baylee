#[test]
fn treebeard_gracious_host_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0};
    let card = index::TREEBEARD_GRACIOUS_HOST;
    let core = index::FIRDOCH_CORE;
    let mut e = lk::game_now(SEED, &[card, core], &[], &[index::HEALING_SALVE], &[]);

    let target = lk::obj(&e, P0, core);
    lk::float(&mut e, P0, &[(ManaColor::White, 1)]);
    lk::announce(&mut e, P0, index::HEALING_SALVE, 0, 0, &[], &[P0]);
    lk::go_on(&mut e);
    lk::aim(&mut e, &[target], &[]);
    lk::settle(&mut e);
    assert_eq!(
        counters_on(&e, target, baylee_cards_dsl::CounterKind::P1P1),
        3
    );
}
