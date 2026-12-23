//! Interpret the Signs: the card on top after the scry says how many to draw.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("834554f6-3b65-44fd-b1d1-8495b740dbfc")
}
use baylee_card_testkit::card_tests::partials_w1b_kit as wk;

/// The library is Forest, Hill Giant (four), Shock (one) and more Forests; the
/// scry puts the top `down` of three on the bottom. The cards then drawn, by
/// their places in the library before.
fn drawn(down: usize) -> Vec<usize> {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    let top = [forest(), index::HILL_GIANT, index::SHOCK];
    let cards = [&top[..], &[forest(); 7]].concat();
    let library = wk::replace_library(&mut e, P0, &cards);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 6)]);
    cast_with_floating(&mut e, P0, card());
    pass_until(&mut e, |e| matches!(e.pending(), Pending::Arrange { .. }));
    let Pending::Arrange { player, cards, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!((player, &cards[..]), (P0, &library[..3]));
    e.apply(P0, look_answer(&cards, &cards[..down])).unwrap();
    kit::settle(&mut e);
    let at = |i: &usize| kit::zone_of(&e, library[*i]) == Zone::Hand;
    (0..library.len()).filter(at).collect()
}

#[test]
fn it_draws_as_many_as_the_top_card_costs() {
    assert!(drawn(0).is_empty(), "a land costs nothing");
    assert_eq!(drawn(1), [1, 2, 3, 4], "the Giant itself among them");
    assert_eq!(drawn(2), [2]);
}
