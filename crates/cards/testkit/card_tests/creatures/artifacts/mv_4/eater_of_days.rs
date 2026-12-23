//! Eater of Days: its controller's next two turns are skipped.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("205f6384-7203-42ed-bc0f-8803cf1f4514")
}

/// "When this creature enters, you skip your next two turns."
#[test]
fn the_next_two_turns_of_its_controller_are_skipped() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Green, 4)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    let eater = kit::obj(&e, P0, card());
    assert!(keywords(&e, eater).contains(KeywordSet::FLYING.union(KeywordSet::TRAMPLE)));

    let mut whose = Vec::new();
    for _ in 0..5 {
        let turn = e.state().turn.number;
        pass_until(&mut e, |e| e.state().turn.number != turn);
        whose.push(e.state().turn.active);
    }
    assert_eq!(whose, [P1, P1, P1, P0, P1]);
}
