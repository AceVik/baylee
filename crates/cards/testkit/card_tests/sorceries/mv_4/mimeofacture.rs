//! `cards/sorceries/mv_4/mimeofacture.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// The card with the target's name enters under the caster's control, and
/// the library it left is its owner's to shuffle.
#[test]
fn a_card_of_the_same_name_comes_out_of_that_players_library() {
    let mimeofacture = index::MIMEOFACTURE;
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(
        SEED,
        &[],
        &[bears],
        &[mimeofacture],
        &[bears, index::HILL_GIANT],
    );
    let target = kit::obj(&e, P1, bears);
    let copy = kit::put_on_top(&mut e, P1, bears);
    kit::put_on_top(&mut e, P1, index::HILL_GIANT);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
    kit::announce(&mut e, P0, mimeofacture, 0, 0, &[target], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. }) || stack_is_empty(e)
    });
    let Pending::ChooseCards {
        player, options, ..
    } = e.pending().clone()
    else {
        panic!("the search, got {:?}", e.pending());
    };
    assert_eq!((player, options), (P0, vec![copy]), "only that name");
    e.apply(
        P0,
        PlayerAction::ChooseObjects {
            objects: vec![copy],
        },
    )
    .unwrap();
    kit::settle(&mut e);
    let found = e.state().object(copy).unwrap();
    assert_eq!(
        (found.zone, found.owner, found.controller),
        (Zone::Battlefield, P1, P0)
    );
    assert_eq!(e.state().object(target).unwrap().controller, P1);
}
