//! What the dialog asks goes out on the account's one job, and only what was
//! asked for it comes back to it.

use super::*;
use crate::lobby::assistant::finish;
use crate::zonehelp::Outcome;
use baylee_client_core::assistant::zone::{Question, ZoneAnswer, ZoneAsk};
use baylee_client_core::assistant::{Offer, SearchPlan, Tier, TierOffer, search_ask};

fn lobby(tasks: Vec<Task>) -> LobbyState {
    let mut state = LobbyState::new();
    state.assist.core.offer = Some(Offer {
        provider: "Test".into(),
        tasks,
        tiers: [Tier::Low, Tier::Medium]
            .map(|tier| TierOffer {
                tier,
                within_secs: 20,
            })
            .to_vec(),
        left: 10,
        daily: 10,
    });
    state
}

fn table(state: LobbyState) -> App {
    let mut duel = Duel::default();
    duel.browser.open();
    let mut app = App::new();
    app.insert_resource(State::new(DuelPhase::Playing))
        .insert_resource(duel)
        .insert_resource(state)
        .init_resource::<crate::settings::ClientSettings>()
        .init_resource::<ZoneHelp>()
        .add_systems(Update, sync);
    app.update();
    app
}

fn help(app: &mut App) -> Mut<'_, ZoneHelp> {
    app.world_mut().resource_mut::<ZoneHelp>()
}

fn state(app: &mut App) -> &mut LobbyState {
    app.world_mut().resource_mut::<LobbyState>().into_inner()
}

fn wishes(app: &mut App, wish: Wish) {
    help(app).wishes.push(wish);
    app.update();
}

fn plan() -> SearchPlan {
    SearchPlan {
        query: "t:land".into(),
        note: None,
    }
}

fn about_cards() -> ZoneAsk {
    serde_json::from_value(serde_json::json!({
        "prompt": "What does it do?",
        "question": Question::Look,
        "min": 0,
        "max": 0,
        "cards": [{
            "oracle_id": "00000000-0000-4000-8000-000000000001",
            "printing_id": "00000000-0000-4000-9000-000000000001",
            "finish": "nonfoil"
        }],
        "focus": [0],
        "unlisted": 0,
        "want": "explain"
    }))
    .expect("an ask")
}

/// A filter asked for at the table goes to the table: not into the search of
/// the deck builder, which asks for the same thing.
#[test]
fn a_filter_comes_back_to_the_dialog_that_asked() {
    let mut app = table(lobby(vec![Task::Search]));
    assert!(help(&mut app).offered.off.is_none());
    assert!(!help(&mut app).offered.cards, "Central offers no such task");
    wishes(&mut app, Wish::Ask(search_ask("lands", "")));
    let state = state(&mut app);
    assert!(state.assist.core.running(Task::Search));
    state.assist.core.started([1; 16], 20);
    finish(state, [1; 16], Answer::Search(plan()), 9);
    app.update();
    let help = help(&mut app);
    assert!(help.outcome == Some(Outcome::Filter(plan())));
    assert!(help.progress.is_none());
}

/// The deck builder's own search is the deck builder's, and the dialog waits
/// for it.
#[test]
fn another_ones_job_is_not_the_dialogs() {
    let mut lobby = lobby(vec![Task::Search, Task::ZoneHelp]);
    assert!(lobby.assist.send(Task::Search, search_ask("lands", "")));
    let mut app = table(lobby);
    assert_eq!(help(&mut app).offered.hold, Some(Phrase::AssistRunning));
    let state = state(&mut app);
    state.assist.core.started([1; 16], 20);
    finish(state, [1; 16], Answer::Search(plan()), 9);
    app.update();
    assert!(help(&mut app).outcome.is_none());
    assert_eq!(help(&mut app).offered.hold, None);
}

/// Its own running ask does not stand in its way, and its seconds are told.
#[test]
fn an_ask_that_runs_tells_the_time() {
    let mut app = table(lobby(vec![Task::Search, Task::ZoneHelp]));
    assert!(help(&mut app).offered.cards);
    wishes(&mut app, Wish::Ask(Ask::ZoneHelp(about_cards())));
    assert_eq!(help(&mut app).offered.hold, None);
    assert!(help(&mut app).progress.is_some());

    wishes(&mut app, Wish::Cancel(Task::ZoneHelp));
    assert!(!state(&mut app).assist.core.running(Task::ZoneHelp));
    assert!(help(&mut app).progress.is_none());
    assert!(help(&mut app).outcome.is_none(), "nobody waits for a word");
}

/// An answer that breaks Central's own rules is no answer, and one that does
/// not is handed on as it is.
#[test]
fn an_answer_is_checked_before_the_dialog_sees_it() {
    for (at, good) in [(0, true), (7, false)] {
        let mut app = table(lobby(vec![Task::ZoneHelp]));
        wishes(&mut app, Wish::Ask(Ask::ZoneHelp(about_cards())));
        let said: ZoneAnswer = serde_json::from_value(serde_json::json!({
            "marks": [[at, "It is this one."]],
            "say": "",
        }))
        .expect("an answer");
        let state = state(&mut app);
        state.assist.core.started([1; 16], 20);
        finish(state, [1; 16], Answer::ZoneHelp(said.clone()), 9);
        app.update();
        let came = help(&mut app).outcome.take();
        assert!(
            came == Some(if good {
                Outcome::Cards(said)
            } else {
                Outcome::Nothing(Phrase::AssistUnreadable)
            })
        );
    }
}

/// The last ask of the day is gone, and so is the tier it was asked at.
#[test]
fn the_days_asks_and_the_tier_are_the_accounts() {
    let mut app = table(lobby(vec![Task::ZoneHelp]));
    wishes(&mut app, Wish::Tier(Tier::Medium));
    assert_eq!(state(&mut app).assist.core.tier(), Some(Tier::Medium));
    assert_eq!(help(&mut app).offered.tier, Some(Tier::Medium));
    let offer = state(&mut app).assist.core.offer.as_mut();
    offer.expect("an offer").left = 0;
    app.update();
    assert_eq!(help(&mut app).offered.hold, Some(Phrase::AssistExhausted));
}
