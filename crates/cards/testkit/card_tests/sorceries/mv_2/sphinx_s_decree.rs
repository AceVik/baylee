//! Sphinx's Decree: no instants and sorceries for an opponent during that
//! player's next turn, before and after it as many as they like.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("7d615b37-8dc6-4142-bf9a-9815dd99025a")
}

#[test]
fn only_the_next_turn_of_the_opponent_is_quiet() {
    let theirs = [index::SHOCK, index::GRIZZLY_BEARS];
    let mut e = kit::game_now(SEED, &[], &[], &[card(), index::SHOCK], &theirs);
    kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    kit::pass_once(&mut e);
    kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    assert!(
        kit::castable(&e, P1, index::SHOCK),
        "this turn they still can"
    );
    kit::next_main(&mut e, P1);
    kit::float(&mut e, P1, &[(ManaColor::Red, 1), (ManaColor::Green, 2)]);
    assert!(!kit::castable(&e, P1, index::SHOCK));
    assert!(
        kit::castable(&e, P1, index::GRIZZLY_BEARS),
        "a creature spell is neither"
    );
    kit::pass_once(&mut e);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    assert!(
        kit::castable(&e, P0, index::SHOCK),
        "the Decree is about opponents"
    );
    kit::next_main(&mut e, P0);
    kit::pass_once(&mut e);
    kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    assert!(kit::castable(&e, P1, index::SHOCK), "that turn is over");
}
