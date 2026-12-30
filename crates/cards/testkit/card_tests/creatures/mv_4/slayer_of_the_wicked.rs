#[test]
fn slayer_of_the_wicked_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0, P1};
    let card = index::SLAYER_OF_THE_WICKED;
    let core = index::FIRDOCH_CORE;
    let mut e = lk::game_now(SEED, &[], &[core], &[card], &[]);

    let target = lk::obj(&e, P1, core);
    lk::float(&mut e, P0, &[(ManaColor::White, 4)]);
    cast_with_floating(&mut e, P0, card);
    lk::go_on(&mut e);
    lk::aim(&mut e, &[target], &[]);
    lk::go_on(&mut e);
    lk::may(&mut e, P0, true);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, target), Zone::Graveyard);
}
