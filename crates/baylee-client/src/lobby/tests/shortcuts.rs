//! The shell keymap over the lobby (`docs/keyboard-map/defaults.md`): a key typed
//! into the lobby's own fields fires nothing, the command chords pass them,
//! and `1 2 3` move between the screens where no field types.

#[allow(clippy::wildcard_imports)]
use super::*;
use crate::shellkit::keys::ShellLog;
use baylee_client_core::shellkeys::ShellAction;

fn signed_in() -> App {
    let mut app = headless();
    stocked(&mut app);
    for _ in 0..3 {
        app.update();
    }
    assert_eq!(
        app.world().resource::<LobbyState>().lobby.screen(),
        &Screen::Table
    );
    app
}

fn command() -> KeyCode {
    if crate::shellkit::keys::mac() {
        KeyCode::SuperLeft
    } else {
        KeyCode::ControlLeft
    }
}

fn key(app: &mut App, code: KeyCode, ch: &str, held: &[KeyCode]) {
    {
        let mut codes = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        for k in held {
            codes.press(*k);
        }
        codes.press(code);
    }
    app.world_mut().write_message(KeyboardInput {
        key_code: code,
        logical_key: Key::Character(ch.into()),
        state: bevy::input::ButtonState::Pressed,
        text: Some(ch.into()),
        repeat: false,
        window: Entity::PLACEHOLDER,
    });
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset_all();
    app.update();
}

fn fired(app: &App) -> Vec<ShellAction> {
    app.world().resource::<ShellLog>().fired.clone()
}

/// Play's search box owns every printable key, so `c` and `2` are typed
/// into it and fire nothing (§2.3); the screen stays where it was.
#[test]
fn a_key_typed_into_plays_search_fires_nothing() {
    let mut app = signed_in();
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .focus_on(Field::Search);
    app.update();
    assert!(app.world().resource::<LobbyState>().lobby.typing_here());
    key(&mut app, KeyCode::KeyC, "c", &[]);
    key(&mut app, KeyCode::Digit2, "2", &[]);
    assert!(fired(&app).is_empty(), "{:?}", fired(&app));
    let state = app.world().resource::<LobbyState>();
    assert_eq!(state.hub, Hub::Play);
    assert_eq!(state.lobby.field(Field::Search), "c2");
}

/// `Ctrl/Cmd+,` passes the search box and opens Settings; there no field
/// types, so `2` goes to Decks (closing Settings) and `1` back to Play.
#[test]
fn the_digits_move_between_the_screens_where_nothing_types() {
    let mut app = signed_in();
    key(&mut app, KeyCode::Comma, ",", &[command()]);
    assert!(app.world().resource::<LobbyState>().settings.is_open());
    key(&mut app, KeyCode::Digit2, "2", &[]);
    {
        let state = app.world().resource::<LobbyState>();
        assert!(!state.settings.is_open());
        assert!(state.reads(Chapter::Decks));
    }
    key(&mut app, KeyCode::Comma, ",", &[command()]);
    key(&mut app, KeyCode::Digit1, "1", &[]);
    let state = app.world().resource::<LobbyState>();
    assert!(!state.settings.is_open());
    assert_eq!(state.hub, Hub::Play);
    assert_eq!(
        fired(&app),
        [
            ShellAction::OpenSettings,
            ShellAction::GoDecks,
            ShellAction::OpenSettings,
            ShellAction::GoPlay
        ]
    );
}

/// The `?` overlay holds the keyboard: typed into its search, a key does
/// not also land in Play's search behind it.
#[test]
fn the_overlay_holds_the_lobbys_keys() {
    let mut app = signed_in();
    key(&mut app, KeyCode::Slash, "/", &[command()]);
    assert!(
        app.world()
            .resource::<crate::shellkit::overlay::Overlay>()
            .open
    );
    key(&mut app, KeyCode::KeyX, "x", &[]);
    assert_eq!(
        app.world()
            .resource::<LobbyState>()
            .lobby
            .field(Field::Search),
        "",
        "typed behind the overlay"
    );
}

/// With no field typing on Play, `/` puts the caret in the search box and
/// is not typed there (`docs/client/shell.md`: the key that opened something is
/// not typed into it); the next key is.
#[test]
fn slash_moves_into_the_search_without_typing_itself() {
    let mut app = signed_in();
    assert!(!app.world().resource::<LobbyState>().lobby.typing_here());
    key(&mut app, KeyCode::Slash, "/", &[]);
    assert_eq!(fired(&app), [ShellAction::Search]);
    {
        let state = app.world().resource::<LobbyState>();
        assert!(state.lobby.typing_here());
        assert_eq!(state.lobby.field(Field::Search), "");
    }
    key(&mut app, KeyCode::KeyC, "c", &[]);
    assert_eq!(
        app.world()
            .resource::<LobbyState>()
            .lobby
            .field(Field::Search),
        "c"
    );
    assert_eq!(fired(&app), [ShellAction::Search], "c fired from the field");
}

#[test]
fn closing_create_table_returns_focus_to_opener_and_keeps_shortcuts_alive() {
    use super::front_keys::{focused, press_key};
    use crate::shellkit::focus::Stop;

    let mut app = signed_in();
    press(&mut app, Press::Play(PlayPress::CreateTable));
    settle(&mut app);
    assert!(app.world().resource::<LobbyState>().play.sheet.is_some());
    assert!(app.world().resource::<LobbyState>().lobby.typing_here());

    // Closing with Escape returns focus to the Create table stop and parks the caret.
    press_key(&mut app, KeyCode::Escape, Key::Escape, &[]);
    settle(&mut app);
    {
        let state = app.world().resource::<LobbyState>();
        assert!(state.play.sheet.is_none());
        assert!(!state.lobby.typing_here());
    }
    assert_eq!(focused(&app), Some(Stop::new(orders::PLAY.name, "create")));

    // Shell shortcuts work immediately without typing into the search box.
    key(&mut app, KeyCode::Digit2, "2", &[]);
    {
        let state = app.world().resource::<LobbyState>();
        assert!(state.reads(Chapter::Decks));
        assert_eq!(state.lobby.field(Field::Search), "");
    }

    // Closing via Cancel restores the Create table stop too.
    // The digits are the open book's bookmarks, and Escape leaves it.
    press_key(&mut app, KeyCode::Escape, Key::Escape, &[]);
    settle(&mut app);
    press(&mut app, Press::Play(PlayPress::CreateTable));
    settle(&mut app);
    press(&mut app, Press::Play(PlayPress::CloseSheet));
    settle(&mut app);
    assert!(!app.world().resource::<LobbyState>().lobby.typing_here());
    assert_eq!(focused(&app), Some(Stop::new(orders::PLAY.name, "create")));
}

#[test]
fn escape_in_table_search_clears_text_then_parks_caret() {
    use super::front_keys::press_key;

    let mut app = signed_in();
    key(&mut app, KeyCode::Slash, "/", &[]);
    key(&mut app, KeyCode::KeyA, "a", &[]);
    assert_eq!(
        app.world()
            .resource::<LobbyState>()
            .lobby
            .field(Field::Search),
        "a"
    );
    assert!(app.world().resource::<LobbyState>().lobby.typing_here());

    press_key(&mut app, KeyCode::Escape, Key::Escape, &[]);
    {
        let state = app.world().resource::<LobbyState>();
        assert_eq!(state.lobby.field(Field::Search), "");
        assert!(state.lobby.typing_here());
    }

    press_key(&mut app, KeyCode::Escape, Key::Escape, &[]);
    assert!(!app.world().resource::<LobbyState>().lobby.typing_here());

    key(&mut app, KeyCode::Digit2, "2", &[]);
    let state = app.world().resource::<LobbyState>();
    assert!(state.reads(Chapter::Decks));
    assert_eq!(state.lobby.field(Field::Search), "");
}

/// Android's Back, where the system types and only this is left of the keys.
fn back(app: &mut App) {
    use bevy::ecs::system::RunSystemOnce as _;
    let went = |mut state: ResMut<LobbyState>, mut scrolled: ResMut<Scrolled>| {
        crate::lobby::keyboard::go_back(&mut state, &mut scrolled);
    };
    app.world_mut().run_system_once(went).expect("the lobby");
    settle(app);
}

/// A phone's keyboard goes with the first Back and leaves the caret, for a real
/// keyboard. The next one leaves the page all the same.
#[test]
fn back_leaves_a_page_whose_search_has_the_caret() {
    let mut app = signed_in();
    key(&mut app, KeyCode::Digit2, "2", &[]);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        assert!(state.reads(Chapter::Decks));
        state.lobby.focus_on(Field::DeckSearch);
        state.lobby.set_field(Field::DeckSearch, "vi");
    }
    settle(&mut app);
    assert!(app.world().resource::<LobbyState>().lobby.typing_here());
    back(&mut app);
    let state = app.world().resource::<LobbyState>();
    assert!(!state.reads(Chapter::Decks), "still in the decks");
    assert!(!state.lobby.typing_here());
    assert_eq!(state.lobby.field(Field::DeckSearch), "vi", "words kept");
}

/// In the builder Back closes the innermost thing, one a press.
#[test]
fn back_closes_what_is_open_in_the_builder() {
    let mut app = signed_in();
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.build = crate::buildui::BuildUi::opened();
        state.lobby.build_deck();
        state.lobby.builder_mut().set_text("goblin");
        state.build.stats_sheet = true;
        state.build.rail = true;
    }
    settle(&mut app);
    let open = |app: &App| {
        let state = app.world().resource::<LobbyState>();
        assert_eq!(state.lobby.screen(), &Screen::Build);
        (
            state.build.stats_sheet,
            state.build.rail,
            state.lobby.builder().text().to_owned(),
        )
    };
    let words = || "goblin".to_owned();
    for left in [
        (false, true, words()),
        (false, false, words()),
        (false, false, String::new()),
        (false, false, String::new()),
    ] {
        back(&mut app);
        assert_eq!(open(&app), left);
    }
}
