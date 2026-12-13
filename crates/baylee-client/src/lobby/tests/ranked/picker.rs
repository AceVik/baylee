//! A keyboard-driven ranked selection on a narrow viewport.
use super::{Action, Hub, LobbyState, Press, api, headless, press, presses, settle, sized};
use crate::lobby::{
    Field, SharedPress, central,
    tests::{front_keys::press_key, stocked},
};
use baylee_client_core::lobby::{DeckSummary, LobbyEvent};
use bevy::{input::keyboard::Key, prelude::*};
use uuid::Uuid;

#[test]
fn picker_keeps_format_while_typing_and_escape_restores_the_shelf_query() {
    let mut app = headless();
    sized(&mut app, 960.0);
    stocked(&mut app);
    let (handle, _jobs) = central::Handle::queued_for_test();
    let [red, blue, other] = std::array::from_fn(|_| Uuid::now_v7());
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        central::enable(&mut state);
        state.gateway_selected = true;
        state.central.as_mut().unwrap().handle = Some(handle.clone());
        let decks = [
            (red, "Red", api::Format::Standard),
            (blue, "Blue", api::Format::Standard),
            (other, "Bolt", api::Format::Commander),
        ]
        .into_iter()
        .map(|(id, name, format)| {
            handle.set_listed_revision_for_test(id, 1);
            DeckSummary {
                id: id.to_string(),
                name: name.into(),
                format: format.as_str().into(),
                ..default()
            }
        })
        .collect();
        state.lobby.apply(LobbyEvent::Decks(decks));
        state.lobby.set_field(Field::DeckSearch, "shelf");
        state.hub = Hub::Ranked;
    }
    settle(&mut app);
    press(
        &mut app,
        Press::Ranked(Action::Format(api::Format::Standard)),
    );
    press(&mut app, Press::Ranked(Action::ToggleDecks));
    settle(&mut app);
    let pick = |id| Press::Ranked(Action::Deck(id));
    let actions = presses(&mut app);
    assert!(actions.contains(&pick(red)) && actions.contains(&pick(blue)));
    assert!(!actions.contains(&pick(other)));
    press(
        &mut app,
        Press::Shared(SharedPress::Focus(Field::DeckSearch)),
    );
    press_key(&mut app, KeyCode::KeyB, Key::Character("b".into()), &[]);
    settle(&mut app);
    let actions = presses(&mut app);
    assert!(actions.contains(&pick(blue)));
    assert!(!actions.contains(&pick(red)) && !actions.contains(&pick(other)));
    press_key(&mut app, KeyCode::Escape, Key::Escape, &[]);
    let state = app.world().resource::<LobbyState>();
    assert_eq!(state.hub, Hub::Ranked);
    assert!(!state.ranked.show_decks);
    assert_eq!(state.lobby.field(Field::DeckSearch), "shelf");
    assert!(state.lobby.caret_parked());
}
