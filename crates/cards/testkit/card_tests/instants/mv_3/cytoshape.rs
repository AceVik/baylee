//! `cards/instants/mv_3/cytoshape.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

#[test]
fn the_target_is_the_chosen_creature_until_end_of_turn() {
    let spell = index::CYTOSHAPE;
    let mut e = kit::game_now(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::HILL_GIANT],
        &[spell],
        &[],
    );
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    kit::float(&mut e, P0, &[(ManaColor::Green, 2), (ManaColor::Blue, 1)]);
    cast_with_floating(&mut e, P0, spell);
    kit::aim(&mut e, &[giant], &[]);
    kit::resolve_with(&mut e, &[bears]);
    assert_eq!((pt(&e, giant), pt(&e, bears)), ((2, 2), (2, 2)));
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert_eq!(pt(&e, giant), (3, 3));
}
