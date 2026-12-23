//! Savor the Moment: another turn, whose untap step is skipped.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("d5b9b75d-4bf0-4328-9bb3-7b260a0c46af")
}

/// "Take an extra turn after this one. Skip the untap step of that turn."
#[test]
fn the_extra_turn_has_no_untap_step_and_the_next_one_has() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[bears], &[], &[card()], &[]);
    let mine = kit::obj(&e, P0, bears);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    kit::attack(&mut e, &[mine]);
    kit::block(&mut e, &[]);
    let turn = e.state().turn.number;
    pass_until(&mut e, |e| {
        e.state().turn.number > turn && e.state().turn.phase == Phase::FirstMain
    });
    assert_eq!(e.state().turn.active, P0, "an extra turn");
    assert!(kit::tapped(&e, mine), "without an untap step");
    pass_until(&mut e, |e| e.state().turn.active == P1);
    kit::next_main(&mut e, P0);
    assert!(!kit::tapped(&e, mine), "only that turn's step was skipped");
}
