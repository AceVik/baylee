use super::{Phrase, Task, offer};
use crate::buildui::Pane;
use crate::lobby::{LobbyState, assistant::search};
use baylee_client_core::BuildField;
use baylee_client_core::assistant::{Ask, SearchPlan};
use baylee_client_core::deckbuilder::advisor::Goal;

fn ready() -> LobbyState {
    let mut state = LobbyState::new();
    state.assist.core.offer = Some(offer(vec![Task::Search]));
    state.build.stats_sheet = true;
    state.build.pane = Pane::Stats;
    state.lobby.builder_mut().set_text("mv<=3");
    state
}

fn answer() -> SearchPlan {
    SearchPlan {
        query: "t:instant mv<=3".into(),
        note: None,
    }
}

#[test]
fn advisor_prepares_a_reviewable_draft_and_undo_restores_the_original_filter() {
    let mut state = ready();
    assert!(search::prepare(&mut state, Goal::Answers));
    assert!(!state.build.stats_sheet);
    assert_eq!(state.build.pane, Pane::Pool);
    assert!(state.assist.search.open);
    assert!(state.assist.core.job.is_none());
    let deck = state.lobby.builder();
    assert_eq!(deck.focus(), BuildField::Assist);
    let draft = deck.buffer(BuildField::Assist).text().to_owned();
    assert_eq!(
        draft,
        deck.advisor_prompt(Goal::Answers, state.lobby.lang())
    );
    assert_eq!(deck.text(), "mv<=3");

    search::send(&mut state);
    let job = state.assist.core.done(29).unwrap();
    let Ask::Search(ask) = job.ask else {
        panic!("expected a search")
    };
    assert_eq!(ask.prompt, draft);
    assert_eq!(ask.current, "mv<=3");
    search::land(&mut state, &answer());
    assert_eq!(state.lobby.builder().text(), answer().query);
    search::undo(&mut state);
    assert_eq!(state.lobby.builder().text(), "mv<=3");
    assert_eq!(state.lobby.builder().counts().main, 0);
}

#[test]
fn only_an_unchanged_preset_offers_examples_from_the_checked_pool() {
    use baylee_client_core::deckbuilder::PoolCard;
    use baylee_core::generated::index::COUNTERSPELL;
    let def = baylee_cards::by_index(COUNTERSPELL).unwrap();
    let row = PoolCard::from_registry(&baylee_cards::pool::row_without_partners(def));
    for manually_edited in [false, true] {
        let mut state = ready();
        state.lobby.builder_mut().set_pool(vec![row.clone()], true);
        assert!(search::prepare(&mut state, Goal::Answers));
        if manually_edited {
            state
                .lobby
                .builder_mut()
                .edit_buffer(BuildField::Assist, |b| b.insert("!"));
        }
        search::send(&mut state);
        state.assist.core.done(29).unwrap();
        search::land(&mut state, &answer());
        let landed = state.assist.search.landed.as_ref().unwrap();
        assert_eq!(landed.examples.is_empty(), manually_edited);
        assert_eq!(state.lobby.builder().counts().main, 0);
    }
}

#[test]
fn advisor_never_overwrites_a_manual_draft_or_spends_quota_on_open() {
    let mut state = ready();
    assert!(search::prepare(&mut state, Goal::Ramp));
    search::close(&mut state);
    assert!(search::prepare(&mut state, Goal::Draw));
    state
        .lobby
        .builder_mut()
        .edit_buffer(BuildField::Assist, |b| b.insert("!"));
    search::close(&mut state);
    assert_eq!(search::advisor_off(&state), Some(Phrase::AdvisorDraft));
    assert!(!search::prepare(&mut state, Goal::Ramp));
    assert!(
        state
            .lobby
            .builder()
            .buffer(BuildField::Assist)
            .text()
            .ends_with('!')
    );
    assert_eq!(state.assist.core.left(), Some((30, 30)));
}

#[test]
fn advisor_rechecks_capability_and_drops_stale_answers() {
    let mut state = ready();
    state.assist.core.offer = None;
    assert!(!search::prepare(&mut state, Goal::Draw));
    assert!(state.build.stats_sheet);
    state.assist.core.offer = Some(offer(vec![Task::Search]));
    assert!(search::prepare(&mut state, Goal::Draw));
    search::send(&mut state);
    state.lobby.builder_mut().set_text("t:land");
    state.assist.core.done(29).unwrap();
    search::land(&mut state, &answer());
    assert_eq!(state.lobby.builder().text(), "t:land");
    assert!(state.assist.search.landed.is_none());
    assert_eq!(
        state.assist.core.said(Task::Search),
        Some(Phrase::AdvisorChanged)
    );
}
