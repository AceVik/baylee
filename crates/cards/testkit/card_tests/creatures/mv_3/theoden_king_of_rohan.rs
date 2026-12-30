#[test]
fn theoden_king_of_rohan_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0, P1};
    let card = index::THEODEN_KING_OF_ROHAN;
    let core = index::FIRDOCH_CORE;
    let mut e = lk::game_now(SEED, &[card], &[index::GRIZZLY_BEARS], &[core], &[]);

    let bear = lk::obj(&e, P1, index::GRIZZLY_BEARS);
    lk::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    cast_with_floating(&mut e, P0, core);
    lk::go_on(&mut e);
    lk::aim(&mut e, &[bear], &[]);
    lk::settle(&mut e);
    assert!(keywords(&e, bear).contains(KeywordSet::DOUBLE_STRIKE));
}
