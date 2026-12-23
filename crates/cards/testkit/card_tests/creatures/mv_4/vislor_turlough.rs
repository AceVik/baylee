//! Vislor Turlough: given to an opponent he is goaded for as long as they
//! control him, longer than the one turn cycle of goad.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("cdf5c31c-c324-471f-b6d7-06a06e91daa3")
}

#[test]
fn he_stays_goaded_until_somebody_else_has_him() {
    let hand = [card(), index::ACT_OF_TREASON];
    let mut e = kit::game_now(SEED, &[], &[], &hand, &[]);
    kit::float(&mut e, P0, &[(ManaColor::Black, 4)]);
    cast_with_floating(&mut e, P0, card());
    kit::until_asked(&mut e);
    kit::yes_no(&mut e, true);
    if matches!(e.pending(), Pending::ChoosePlayer { .. }) {
        e.apply(P0, PlayerAction::ChoosePlayer(P1)).unwrap();
    }
    kit::settle(&mut e);
    let vislor = kit::obj(&e, P1, card());
    let goaders =
        |e: &Engine<RegistryLookup>| baylee_engine::combat::goad::goaders_of(e.state(), vislor);
    assert_eq!(goaders(&e).as_slice(), &[P0]);
    kit::next_main(&mut e, P0);
    assert_eq!(
        goaders(&e).as_slice(),
        &[P0],
        "goad itself would be over by now"
    );
    kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    kit::cast_at(&mut e, P0, index::ACT_OF_TREASON, &[vislor], &[]);
    assert!(goaders(&e).is_empty());
    kit::next_main(&mut e, P1);
    assert_eq!(e.state().object(vislor).unwrap().controller, P1);
    assert!(
        goaders(&e).is_empty(),
        "a duration that has ended does not begin again"
    );
}

/// Her controller's end step: a card, then a life for each card in hand.
#[test]
fn the_end_step_draws_and_then_counts_the_hand() {
    let hand = [index::SHOCK, index::UNSUMMON];
    let mut e = kit::game_now(SEED, &[card()], &[], &hand, &[]);
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert_eq!(kit::cards_in_hand(&e, P0), 3);
    assert_eq!(kit::life(&e, P0), 17);
}
