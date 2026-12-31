#[test]
fn sorin_imperious_bloodlord_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0};
    let card = index::SORIN_IMPERIOUS_BLOODLORD;
    let core = index::FIRDOCH_CORE;
    let mut e = lk::game_now(SEED, &[card, core], &[], &[], &[]);

    let target = lk::obj(&e, P0, core);
    activate(&mut e, P0, card, 1);
    lk::go_on(&mut e);
    lk::may(&mut e, P0, true);
    if matches!(e.pending(), Pending::ChooseCards { .. }) {
        lk::choose(&mut e, &[target]);
    }
    assert_eq!(lk::zone_of(&e, target), Zone::Graveyard);
    lk::go_on(&mut e);
    lk::aim(&mut e, &[], &[lk::P1]);
    lk::settle(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 17);
}
