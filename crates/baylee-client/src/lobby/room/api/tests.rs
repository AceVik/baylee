//! Run the actual lobby UI with a synthetic credential and no OS store access.
use super::{LobbyState, PRESETS, Press, RoomPress, Sheet, ShellMenu, action};
use crate::lobby::{
    FrontPress, Press as LobbyPress,
    offline::Offline,
    play::PlayPress,
    tests::{headless, press},
};
use bevy::prelude::Text;

#[test]
fn api_menu_renders_all_providers_and_never_renders_the_token() {
    let mut app = headless();
    app.world_mut().resource_mut::<LobbyState>().offline = Some(Offline::without_a_file());
    for command in [
        LobbyPress::Front(FrontPress::PlayOffline),
        LobbyPress::Play(PlayPress::CreateTable),
        LobbyPress::Play(PlayPress::Open),
    ] {
        press(&mut app, command);
        for _ in 0..6 {
            app.update();
        }
    }
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let mut sheet = Sheet::new(
            state.lobby.awaiting().unwrap().game_id.clone(),
            state.lobby.session_serial(),
            1,
            0,
        );
        sheet.kept = Some(false);
        sheet.key.push_str("synthetic-value");
        state.api = Some(sheet);
    }
    app.update();
    press(&mut app, action(Press::Menu(ShellMenu::ChairAdapter)));
    app.update();
    let world = app.world_mut();
    let mut labels = world.query::<&Text>();
    for preset in PRESETS {
        assert!(labels.iter(world).any(|t| t.0 == preset.0), "{}", preset.0);
    }
    assert!(labels.iter(world).all(|t| !t.0.contains("synthetic-value")));
    press(
        &mut app,
        LobbyPress::Shared(crate::lobby::SharedPress::CloseMenu),
    );
    app.update();
    press(&mut app, action(Press::Menu(ShellMenu::ChairAdd)));
    app.update();
    press(&mut app, action(Press::Model(1)));
    app.update();
    let s = app.world().resource::<LobbyState>().api.as_ref().unwrap();
    assert_eq!(s.model.text(), s.models()[1]);
    press(&mut app, action(Press::Menu(ShellMenu::ChairDeck)));
    app.update();
    press(&mut app, action(Press::Deck(0)));
    app.update();
    let s = app.world().resource::<LobbyState>().api.as_ref().unwrap();
    assert!(s.deck.as_ref().unwrap().document().is_some());
    press(&mut app, action(Press::Menu(ShellMenu::ChairDeck)));
    app.update();
    press(&mut app, action(Press::AgentDeck));
    app.update();
    let s = app.world().resource::<LobbyState>().api.as_ref().unwrap();
    assert!(matches!(s.deck, Some(super::DeckChoice::Agent)));
    assert!(s.deck.as_ref().unwrap().document().is_none());
    press(&mut app, LobbyPress::Room(RoomPress::CloseDetail));
    assert!(app.world().resource::<LobbyState>().api.is_none());
}
