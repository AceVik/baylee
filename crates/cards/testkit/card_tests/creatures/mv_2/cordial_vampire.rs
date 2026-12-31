#[test]
fn cordial_vampire_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0, P1};
    let card = index::CORDIAL_VAMPIRE;
    let core = index::FIRDOCH_CORE;
    let mut e = lk::game_now(
        SEED,
        &[card, core],
        &[index::GRIZZLY_BEARS],
        &[index::DOOM_BLADE],
        &[],
    );

    let victim = lk::obj(&e, P1, index::GRIZZLY_BEARS);
    lk::float(&mut e, P0, &[(ManaColor::Black, 2)]);
    lk::cast_at(&mut e, P0, index::DOOM_BLADE, &[victim], &[]);
    assert_eq!(
        counters_on(
            &e,
            lk::obj(&e, P0, core),
            baylee_cards_dsl::CounterKind::P1P1
        ),
        1
    );
}
