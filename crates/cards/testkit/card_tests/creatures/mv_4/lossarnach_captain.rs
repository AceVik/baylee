#[test]
fn lossarnach_captain_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0, P1};
    let card = index::LOSSARNACH_CAPTAIN;
    let core = index::FIRDOCH_CORE;
    let mut e = lk::game_at_with(
        baylee_core::preset::RULES_REVISION,
        SEED,
        &[card],
        &[index::GRIZZLY_BEARS, index::GRAY_OGRE],
        &[core],
        &[],
        |e| {
            let ogre = lk::obj(e, P1, index::GRAY_OGRE);
            lk::aim(e, &[ogre], &[]);
        },
    );

    let bear = lk::obj(&e, P1, index::GRIZZLY_BEARS);
    assert!(!lk::tapped(&e, bear));
    lk::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    cast_with_floating(&mut e, P0, core);
    lk::go_on(&mut e);
    lk::aim(&mut e, &[bear], &[]);
    lk::settle(&mut e);
    assert!(lk::tapped(&e, bear));
}
