use super::{Action, LobbyState, Press, Table, current};
use crate::lobby::{
    Hub, LobbyEvent, Press as LobbyPress,
    tests::{headless, press, settle, sized},
};
use baylee_cards::planechase::{Creature, Pending, Plane};
use bevy::prelude::*;

/// Opens the board as its tile in the lobby did, which 0.5.0 does not have.
fn open(app: &mut App) {
    let door = app.world_mut().spawn(LobbyPress::Planes(Press::Open)).id();
    press(app, LobbyPress::Planes(Press::Open));
    app.world_mut().despawn(door);
}

fn desk() -> App {
    let mut app = headless();
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.apply(LobbyEvent::LoggedIn {
            token: "practice-test".into(),
            username: None,
        });
        state.lobby.apply(LobbyEvent::Decks(vec![]));
        state.hub = Hub::Play;
    }
    app.update();
    open(&mut app);
    app
}

#[test]
fn offline_board_shows_the_plane_and_escape_closes_it() {
    let mut app = headless();
    sized(&mut app, 1400.);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let _ = state.lobby.play_offline();
        state.lobby.apply(LobbyEvent::Decks(vec![]));
        state.hub = Hub::Play;
    }
    settle(&mut app);
    open(&mut app);
    let name = table(&app).plane().name();
    assert!(
        app.world_mut()
            .query::<&Text>()
            .iter(app.world())
            .any(|line| line.0 == name)
    );
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Escape);
    app.update();
    assert!(current(app.world().resource::<LobbyState>()).is_none());
}

fn table(app: &App) -> &Table {
    &current(app.world().resource::<LobbyState>()).unwrap().table
}

fn act(app: &mut App, action: Action) {
    press(app, LobbyPress::Planes(Press::Act(action)));
}

#[test]
fn travel_needs_confirmation_and_hides_roll_until_resolved() {
    let mut app = desk();
    let start = table(&app).plane();
    act(&mut app, Action::TryWalk);
    assert_eq!(table(&app).plane(), start);
    assert!(
        !app.world_mut()
            .query::<&LobbyPress>()
            .iter(app.world())
            .any(|p| *p == LobbyPress::Planes(Press::Act(Action::Roll)))
    );
    act(&mut app, Action::Resolve);
    assert_ne!(table(&app).plane(), start);
    if table(&app).pending() == Some(Pending::Draw) {
        act(&mut app, Action::Resolve);
        assert_eq!(table(&app).hands(), [8, 7]);
    }
    act(&mut app, Action::NextTurn);
    assert_eq!(table(&app).active(), 1);
    press(&mut app, LobbyPress::Planes(Press::Reset));
    assert_eq!(table(&app).hands(), [7, 7]);
    act(&mut app, Action::Roll);
    assert_eq!(table(&app).cost(), 1);
    press(&mut app, LobbyPress::Planes(Press::Back));
    assert!(current(app.world().resource::<LobbyState>()).is_none());
}

#[test]
fn every_plane_has_usable_chaos_controls_on_both_rows() {
    let mut app = desk();
    for _ in 0..3 {
        act(&mut app, Action::TryChaos);
        match table(&app).plane() {
            Plane::Krosa => {
                act(&mut app, Action::Decline);
                assert_eq!(table(&app).mana(), 6);
                act(&mut app, Action::TryChaos);
                act(&mut app, Action::Resolve);
                assert_eq!(table(&app).mana(), 11);
            }
            Plane::Hippodrome => {
                act(&mut app, Action::Choose(Creature::Wurm));
                act(&mut app, Action::Resolve);
                assert_eq!(table(&app).stats(Creature::Wurm), Some((1, 6)));
                act(&mut app, Action::TryChaos);
                act(&mut app, Action::Choose(Creature::Beast));
                act(&mut app, Action::Resolve);
                assert_eq!(table(&app).stats(Creature::Beast), None);
            }
            Plane::Panopticon => {
                let before = table(&app).hands()[0];
                act(&mut app, Action::Resolve);
                assert_eq!(table(&app).hands()[0], before + 1);
            }
        }
        act(&mut app, Action::TryWalk);
        act(&mut app, Action::Resolve);
        if table(&app).pending() == Some(Pending::Draw) {
            act(&mut app, Action::Resolve);
        }
    }
}
