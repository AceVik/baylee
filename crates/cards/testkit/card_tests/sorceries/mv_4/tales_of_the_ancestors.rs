//! Tales of the Ancestors, played: everybody draws up to the fullest hand.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("49e3c192-862f-483e-abd1-e22863ea88dd")
}

#[test]
fn the_caster_catches_up_with_the_opponent() {
    let mut e = kit::game_now(
        SEED,
        &[],
        &[],
        &[card(), plains()],
        &[plains(), plains(), plains(), plains()],
    );
    let theirs = kit::cards_in_hand(&e, P1);
    let mine = kit::cards_in_hand(&e, P0) - 1;
    assert!(mine < theirs, "the test needs a gap: {mine} and {theirs}");
    kit::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    assert_eq!(kit::cards_in_hand(&e, P0), theirs);
    assert_eq!(
        kit::cards_in_hand(&e, P1),
        theirs,
        "the fullest hand draws nothing"
    );
}

#[test]
fn the_opponent_catches_up_with_the_caster() {
    let mut e = kit::game_now(
        SEED,
        &[],
        &[],
        &[card(), plains(), plains(), plains()],
        &[plains()],
    );
    let theirs = kit::cards_in_hand(&e, P1);
    let mine = kit::cards_in_hand(&e, P0) - 1;
    assert!(theirs < mine, "the test needs a gap: {mine} and {theirs}");
    kit::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    assert_eq!(kit::cards_in_hand(&e, P0), mine);
    assert_eq!(kit::cards_in_hand(&e, P1), mine);
}
