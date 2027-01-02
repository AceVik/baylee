//! `crown_of_doom.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};

/// "Target player other than this artifact's owner gains control of it": the
/// player it was given to cannot give it back to its owner.
#[test]
fn it_is_never_given_to_its_owner() {
    let crown = card_index("fed77e0a-a4a6-4409-9cab-bf0fc2cd9f9b");
    let mut e = lk::game_now(SEED, &[crown], &[], &[], &[]);
    let id = lk::obj(&e, P0, crown);
    lk::float(&mut e, P0, &[(ManaColor::Colorless, 2)]);
    activate(&mut e, P0, crown, 1);
    lk::aim(&mut e, &[], &[P1]);
    lk::settle(&mut e);
    assert_eq!(e.state().object(id).unwrap().controller, P1);
    lk::next_main(&mut e, P1);
    lk::float(&mut e, P1, &[(ManaColor::Colorless, 2)]);
    activate(&mut e, P1, crown, 1);
    let Pending::ChooseTargets { player_options, .. } = e.pending().clone() else {
        panic!("a player was expected, got {:?}", e.pending());
    };
    assert_eq!(player_options, [P1], "itself, and never the owner");
}
