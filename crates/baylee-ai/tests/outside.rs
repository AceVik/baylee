//! The house plays a card from outside the game when a permission lets it
//! (The Holodeck): a land as its land, and a creature it taps for.

// Looks cards up, so this test holds the pool (`baylee-cards-pool`).
use baylee_cards_pool as _;

mod common;

use baylee_ai::HeuristicAgent;
use baylee_core::ids::ObjectId;
use baylee_core::preset::AIProfile;
use baylee_engine::choice::Pending;
use baylee_gamehost::Session;
use baylee_view::{Phase, PlayerView};
use common::{ME, THEM};

/// The table with `outside` in the sideboard of `ME`, whose hand is empty.
fn table(board: &[&str], outside: &str) -> Session {
    let mut preset = common::preset((&[], board), (&[], &[]), 915);
    let mut entry = preset.seats[0].deck[0];
    entry.card = baylee_cards::decks::by_name(outside).expect("the card is in the pool");
    entry.rule_print = None;
    entry.choices = baylee_core::card_metadata::DeckChoices::default();
    preset.seats[0].sideboard = vec![entry];
    let mut session = Session::new(&preset).expect("a table");
    assert!(session.take_over(ME) && session.take_over(THEM));
    session
}

/// The view after `ME`, played by `profile`, has left the first main phase.
fn after_the_main_phase(session: &mut Session, profile: AIProfile) -> PlayerView {
    common::first_main(session);
    let agent = HeuristicAgent::new(profile);
    for _ in 0..60 {
        let seat = session.pending().asked().expect("someone is asked");
        let (pending, view) = session.view_for_with_context(seat).expect("a view");
        if seat == ME && view.phase != Phase::FirstMain {
            return view;
        }
        let action = agent.act(&view, &pending);
        session.act(seat, action).expect("a legal answer");
    }
    panic!("the main phase did not end: {:?}", session.pending());
}

fn mine(view: &PlayerView, name: &str) -> Option<ObjectId> {
    let mut permanents = view.battlefield.iter();
    permanents
        .find(|it| it.controller == ME && &*it.name == name)
        .map(|it| it.id)
}

#[test]
fn the_house_plays_a_land_from_outside_the_game() {
    for profile in [AIProfile::STEADY, AIProfile::EXPERT] {
        let mut session = table(&["The Holodeck"], "Island");
        let view = after_the_main_phase(&mut session, profile);
        assert!(mine(&view, "Island").is_some(), "{profile:?}");
    }
}

#[test]
fn the_house_taps_for_a_creature_outside_the_game() {
    let board = ["The Holodeck", "Forest", "Forest"];
    let mut session = table(&board, "Grizzly Bears");
    let (legal, view) = common::first_main(&mut session);
    let bears = view.looking_at.first().expect("shown to its owner").id;
    assert!(legal.payable.contains(&bears), "for two taps");
    let view = after_the_main_phase(&mut session, AIProfile::EXPERT);
    assert!(mine(&view, "Grizzly Bears").is_some());
    assert!(!matches!(session.pending(), Pending::GameOver(_)));
}
