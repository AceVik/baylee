//! The retained shell and the world cannot both own a camera or a key.

use super::super::destination::Destination;
#[allow(clippy::wildcard_imports)]
use super::*;

fn cameras(app: &mut App) -> usize {
    let mut query = app
        .world_mut()
        .query_filtered::<Entity, (With<Camera>, With<LobbyScreen>)>();
    query.iter(app.world()).count()
}

impl LobbyState {
    pub(crate) fn local_world_for_test(&mut self) {
        self.gateway = "http://127.0.0.1:9".into();
        self.stack_gateway = Some(self.gateway.clone());
        self.hub = Hub::Play;
    }
}

#[test]
fn a_local_world_can_be_rechecked_but_only_confirmation_enables_entry() {
    let mut app = headless();
    stocked(&mut app);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .local_world_for_test();
    let retry = Press::Hub(HubPress::RetryAdventure);
    let enter = Press::Hub(HubPress::Adventure);
    let lang = app.world().resource::<LobbyState>().lobby.lang();
    settle(&mut app);
    assert!(labels(&mut app).contains(&Phrase::AdventureChecking.text(lang).to_owned()));
    assert!(!presses(&mut app).contains(&retry));
    assert!(!presses(&mut app).contains(&enter));
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.adventure.unavailable = state.world_session();
    }
    settle(&mut app);
    assert!(labels(&mut app).contains(&Phrase::AdventureUnavailable.text(lang).to_owned()));
    assert!(!labels(&mut app).contains(&Phrase::AdventurePreAlpha.text(lang).to_owned()));
    assert!(presses(&mut app).contains(&retry));
    assert!(!presses(&mut app).contains(&enter));
    press(&mut app, retry);
    let state = app.world().resource::<LobbyState>();
    assert!(state.adventure.retry);
    assert!(!state.adventure.requested);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.adventure.retry = false;
        state.adventure.unavailable = None;
        state.adventure.available = state.world_session();
    }
    settle(&mut app);
    assert!(presses(&mut app).contains(&enter));
    assert!(!presses(&mut app).contains(&retry));
    let words = labels(&mut app);
    assert!(words.contains(&Phrase::AdventurePreAlpha.text(lang).to_owned()));
    assert!(words.contains(&Phrase::AdventureIntro.text(lang).to_owned()));
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.gateway_epoch += 1;
        state.gateway = "https://different.example".into();
        state.adventure.unavailable = state.world_session();
    }
    settle(&mut app);
    assert!(!presses(&mut app).contains(&retry));
    assert!(!presses(&mut app).contains(&enter));
    assert!(!labels(&mut app).contains(&Phrase::AdventureIntro.text(lang).to_owned()));
}

#[test]
fn adventure_deck_uses_the_same_search_and_keyboard_as_the_library() {
    let mut app = headless();
    stocked(&mut app);
    app.world_mut()
        .resource_mut::<NextState<Destination>>()
        .set(Destination::Adventure);
    app.update();
    let rows = pool_cards().into_iter().map(|card| (card, 4, 0));
    let builder =
        baylee_client_core::deckbuilder::DeckBuilder::for_adventure("Adventure", rows, 60..=80)
            .unwrap();
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .open_scoped_builder(builder);
    app.world_mut()
        .resource_mut::<NextState<Destination>>()
        .set(Destination::AdventureDeck);
    settle(&mut app);
    assert_eq!(cameras(&mut app), 1);
    press(
        &mut app,
        Press::Build(BuildPress::FocusBuild(BuildField::Search)),
    );
    for ch in ['E', 'l', 'v'] {
        app.world_mut().write_message(typed(ch));
    }
    app.update();
    let state = app.world().resource::<LobbyState>();
    assert_eq!(state.lobby.builder().text(), "Elv");
    assert_eq!(state.lobby.builder().results().len(), 1);
    app.world_mut()
        .write_message(pressed(KeyCode::Enter, Key::Enter));
    app.update();
    let state = app.world().resource::<LobbyState>();
    assert_eq!(state.lobby.builder().count_of(0, Zone::Main), 1);
}

#[test]
fn a_world_session_revocation_uses_normal_gateway_logout_and_cannot_revoke_a_later_login() {
    let mut app = headless();
    stocked(&mut app);
    let mailbox = app.world().resource::<Mailbox>().clone();
    {
        let state = app.world().resource::<LobbyState>();
        state.world_session_ended(&mailbox, Phrase::RefusalSessionEnded);
        state.world_session_ended(&mailbox, Phrase::RefusalSessionEnded);
    }
    app.update();
    assert!(!app.world().resource::<LobbyState>().can_play_online());
    stocked(&mut app);
    app.update();
    assert!(app.world().resource::<LobbyState>().can_play_online());
}

#[test]
fn adventure_is_session_scoped_and_a_world_duel_never_rebuilds_the_lobby() {
    let mut app = headless();
    stocked(&mut app);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.gateway = "invalid-gateway".into();
        state.hub = Hub::Play;
    }
    settle(&mut app);
    let button = Press::Hub(HubPress::Adventure);
    assert!(!presses(&mut app).contains(&button));
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.adventure.available = state.world_session();
    }
    app.update();
    press(&mut app, button);
    assert!(app.world().resource::<LobbyState>().adventure.requested);
    app.world_mut()
        .resource_mut::<NextState<Destination>>()
        .set(Destination::Adventure);
    app.update();
    assert_eq!(cameras(&mut app), 0);
    assert!(roots(&mut app).is_empty());
    assert!(
        !app.world()
            .resource::<crate::shellkit::keys::ShellStack>()
            .live
    );
    phase(&mut app, DuelPhase::Playing);
    phase(&mut app, DuelPhase::Finished);
    let lang = app.world().resource::<LobbyState>().lobby.lang();
    assert!(labels(&mut app).contains(&Phrase::AdventureReturn.text(lang).to_owned()));
    phase(&mut app, DuelPhase::Closed);
    assert!(roots(&mut app).is_empty());
    assert_eq!(cameras(&mut app), 0);
    app.world_mut()
        .resource_mut::<NextState<Destination>>()
        .set(Destination::Lobby);
    app.update();
    assert_eq!(cameras(&mut app), 1);
    assert!(!roots(&mut app).is_empty());
    app.world_mut().resource_mut::<LobbyState>().gateway_epoch += 1;
    app.update();
    assert!(!presses(&mut app).contains(&button));
}
