//! The actual lobby schedule, with the two regular backdrops but no GPU.
use super::{Field, LobbyState, Screen, front_keys, headless, settle, stocked};
use crate::{
    lobby::scenery::Scenery,
    prefs::Prefs,
    vista::{Settled, Vista, VistaMaterial},
};
use bevy::{
    input::keyboard::Key,
    prelude::*,
    time::TimeUpdateStrategy,
    window::{CursorOptions, PrimaryWindow},
};
use std::time::Duration;

fn painted(reduced: bool) -> App {
    let mut app = headless();
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        32,
    )))
    .init_resource::<Assets<VistaMaterial>>();
    app.world_mut().resource_mut::<Prefs>().edit().reduce_motion = reduced;
    for kind in [Vista::Front, Vista::Interior] {
        let handle = app
            .world_mut()
            .resource_mut::<Assets<VistaMaterial>>()
            .add(VistaMaterial::of(Handle::default()));
        app.world_mut().spawn((
            Node::default(),
            kind,
            Settled::default(),
            MaterialNode(handle),
        ));
    }
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .focus_on(Field::Username);
    settle(&mut app);
    app
}

fn toggle(app: &mut App) {
    front_keys::press_key(
        app,
        KeyCode::KeyH,
        Key::Character("H".into()),
        &[KeyCode::ControlRight, KeyCode::ShiftLeft],
    );
}

fn progress(app: &App) -> f32 {
    app.world().resource::<Scenery>().progress
}

fn cover(app: &mut App) -> Option<(Entity, Vista)> {
    app.world_mut()
        .query_filtered::<(Entity, &Vista), Without<Settled>>()
        .iter(app.world())
        .map(|(e, v)| (e, *v))
        .next()
}

#[test]
fn scenery_preserves_focus_and_discards_hidden_input_even_with_reduced_motion() {
    let mut app = painted(true);
    let cursor = app
        .world_mut()
        .spawn((CursorOptions::default(), PrimaryWindow))
        .id();
    front_keys::press_key(&mut app, KeyCode::KeyX, Key::Character("x".into()), &[]);
    let focus = front_keys::focused_id(&app);
    toggle(&mut app);
    assert!(progress(&app) >= 1.0);
    assert!(!app.world().get::<CursorOptions>(cursor).unwrap().visible);
    assert_eq!(cover(&mut app).map(|(_, v)| v), Some(Vista::Front));
    front_keys::tab(&mut app, false);
    front_keys::press_key(&mut app, KeyCode::KeyZ, Key::Character("z".into()), &[]);
    front_keys::press_key(&mut app, KeyCode::Enter, Key::Enter, &[]);
    toggle(&mut app);
    assert!(progress(&app) <= 0.0);
    assert!(cover(&mut app).is_none());
    assert!(app.world().get::<CursorOptions>(cursor).unwrap().visible);
    assert_eq!(front_keys::focused_id(&app), focus);
    front_keys::press_key(&mut app, KeyCode::KeyA, Key::Character("a".into()), &[]);
    let state = app.world().resource::<LobbyState>();
    assert_eq!(state.lobby.field(Field::Username), "xa");
    assert_eq!(state.lobby.field(Field::Password), "");
}

#[test]
fn scenery_reverses_the_current_fade_and_escape_only_dismisses_the_cover() {
    let mut app = painted(false);
    toggle(&mut app);
    app.update();
    let entering = progress(&app);
    assert!(entering > 0.0 && entering < 1.0);
    let first = cover(&mut app).unwrap();
    toggle(&mut app);
    assert!(progress(&app) > 0.0 && progress(&app) < entering);
    assert_eq!(cover(&mut app), Some(first));
    toggle(&mut app);
    for _ in 0..12 {
        app.update();
    }
    assert!(progress(&app) >= 1.0);
    front_keys::press_key(&mut app, KeyCode::Escape, Key::Escape, &[]);
    assert!(progress(&app) > 0.0 && progress(&app) < 1.0);
    for _ in 0..12 {
        app.update();
    }
    assert!(cover(&mut app).is_none());
    assert!(app.world().resource::<LobbyState>().lobby.gateway_chosen());
}

#[test]
fn scenery_does_not_repeat_and_accepts_a_second_press_with_modifiers_held() {
    let mut app = painted(true);
    {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.press(KeyCode::ControlLeft);
        keys.press(KeyCode::ShiftRight);
        keys.press(KeyCode::KeyH);
    }
    app.update();
    assert!(progress(&app) >= 1.0);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyH);
    app.update();
    assert!(progress(&app) >= 1.0);
    {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release(KeyCode::KeyH);
        keys.press(KeyCode::KeyH);
    }
    app.update();
    assert!(progress(&app) <= 0.0);
}

#[test]
fn scenery_is_exactly_control_shift_h_and_never_escapes_into_the_builder() {
    let mut app = painted(true);
    for modifiers in [
        &[KeyCode::ShiftLeft][..],
        &[KeyCode::ControlRight],
        &[KeyCode::SuperLeft, KeyCode::ShiftRight],
        &[KeyCode::AltLeft, KeyCode::ControlLeft, KeyCode::ShiftRight],
    ] {
        front_keys::press_key(
            &mut app,
            KeyCode::KeyH,
            Key::Character("H".into()),
            modifiers,
        );
        assert!(cover(&mut app).is_none());
    }
    stocked(&mut app);
    settle(&mut app);
    toggle(&mut app);
    assert_eq!(cover(&mut app).map(|(_, v)| v), Some(Vista::Interior));
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .build_deck();
    app.update();
    assert!(cover(&mut app).is_none());
    assert_eq!(
        app.world().resource::<LobbyState>().lobby.screen(),
        &Screen::Build
    );
    toggle(&mut app);
    assert!(cover(&mut app).is_none());
}
