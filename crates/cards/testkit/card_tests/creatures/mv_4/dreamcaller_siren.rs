#[test]
fn dreamcaller_siren_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0, P1};
    let card = index::DREAMCALLER_SIREN;
    let core = index::FIRDOCH_CORE;
    let mut e = lk::game_now(SEED, &[core], &[index::SOL_RING], &[card], &[]);

    let ring = lk::obj(&e, P1, index::SOL_RING);
    lk::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
    cast_with_floating(&mut e, P0, card);
    lk::go_on(&mut e);
    lk::aim(&mut e, &[ring], &[]);
    lk::settle(&mut e);
    assert!(lk::tapped(&e, ring));
}
