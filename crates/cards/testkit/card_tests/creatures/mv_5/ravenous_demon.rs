#[test]
fn ravenous_demon_includes_a_kindred_artifact() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0};
    let card = index::RAVENOUS_DEMON;
    let core = index::FIRDOCH_CORE;
    let mut e = lk::game_now(SEED, &[card, core, core], &[], &[], &[]);

    let target = lk::obj(&e, P0, core);
    activate(&mut e, P0, card, 0);
    if matches!(e.pending(), Pending::ChooseCards { .. }) {
        lk::choose(&mut e, &[target]);
    }
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, target), Zone::Graveyard);
    let second = lk::obj(&e, P0, core);
    lk::next_main(&mut e, lk::P1);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    lk::choose(&mut e, &[second]);
    lk::next_main(&mut e, P0);
    assert_eq!(lk::zone_of(&e, second), Zone::Graveyard);
}
