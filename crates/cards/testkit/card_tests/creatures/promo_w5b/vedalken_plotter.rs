//! `crates/cards/sets/2006/src/gpt/vedalken_plotter.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn vedalken_plotter() -> CardIndex {
    card_index("3f85b92d-7212-4fc7-a5e8-6350e1acfdd3")
}

/// Vedalken Plotter ({2}{U} 1/1 Vedalken Wizard):
/// "When this creature enters, exchange control of target land you control and
/// target land an opponent controls."
#[test]
fn vedalken_plotter_exchanges_control_of_your_land_and_opponents_land() {
    let mut e = lk::game(SEED, &[island()], &[mountain()], &[vedalken_plotter()], &[]);
    let my_island = lk::obj(&e, lk::P0, island());
    let their_mountain = lk::obj(&e, lk::P1, mountain());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e, lk::P0, vedalken_plotter());

    // First target: land you control.
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(options, vec![my_island]);
    lk::aim(&mut e, &[my_island], &[]);

    // Second target: land an opponent controls.
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(options, vec![their_mountain]);
    lk::aim(&mut e, &[their_mountain], &[]);
    lk::settle(&mut e);

    assert_eq!(e.state().object(my_island).unwrap().controller, lk::P1);
    assert_eq!(e.state().object(their_mountain).unwrap().controller, lk::P0);
}
