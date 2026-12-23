//! `cards/creatures/mv_4/obstinate_baloth.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// An opponent's Mind Rot puts it onto its owner's battlefield instead.
#[test]
fn discarded_by_an_opponent_it_enters_the_battlefield() {
    let card = index::OBSTINATE_BALOTH;
    let mut e = kit::game_now(
        SEED,
        &[],
        &[],
        &[index::MIND_ROT],
        &[card, index::GRIZZLY_BEARS],
    );
    let id = in_hand(&e, P1, card).unwrap();
    let bears = in_hand(&e, P1, index::GRIZZLY_BEARS).unwrap();
    let life = kit::life(&e, P1);
    kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    cast_with_floating(&mut e, P0, index::MIND_ROT);
    e.apply(P0, PlayerAction::ChoosePlayer(P1)).unwrap();
    kit::resolve_with(&mut e, &[id, bears]);
    assert_eq!(kit::zone_of(&e, id), Zone::Battlefield);
    assert_eq!(e.state().object(id).unwrap().controller, P1);
    assert_eq!(kit::zone_of(&e, bears), Zone::Graveyard);
    let gained = if card == index::OBSTINATE_BALOTH {
        4
    } else {
        0
    };
    assert_eq!(kit::life(&e, P1), life + gained);
}
