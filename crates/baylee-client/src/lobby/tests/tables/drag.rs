//! Real lobby systems and offline performer. The only synthetic input is the
//! backend hit, including child hits and replacement entities on refresh.
#[allow(clippy::wildcard_imports)]
use super::*;
use bevy::picking::{
    backend::HitData,
    hover::HoverMap,
    pointer::{PointerAction, PointerId, PointerInput},
};

fn hit() -> HitData {
    HitData::new(Entity::PLACEHOLDER, 0., None, None)
}

fn down(app: &mut App, pointer: PointerId, action: RoomPress) -> Entity {
    let control = press_target(app, Press::Room(action));
    let child = app.world_mut().spawn(ChildOf(control)).id();
    let mut event = aimed(
        child,
        crate::test_pointer::Press {
            button: PointerButton::Primary,
            hit: hit(),
            count: 1,
        },
    );
    event.pointer.id = pointer;
    app.world_mut().write_message(event);
    app.update();
    control
}

fn input(app: &mut App, pointer: PointerId, to: RoomPress, action: PointerAction, distance: f32) {
    let hit_area = press_target(app, Press::Room(to));
    let child = app.world_mut().spawn(ChildOf(hit_area)).id();
    let mut hover = HoverMap::default();
    hover.entry(pointer).or_default().insert(child, hit());
    app.insert_resource(hover);
    let mut location = aimed(child, crate::test_pointer::Over { hit: hit() })
        .pointer
        .location();
    location.position = Vec2::new(0., distance);
    app.world_mut()
        .write_message(PointerInput::new(pointer, location, action));
    app.update();
}

fn release(app: &mut App, pointer: PointerId, to: RoomPress) {
    input(
        app,
        pointer,
        to,
        PointerAction::Release(PointerButton::Primary),
        120.,
    );
    for _ in 0..3 {
        app.update();
    }
}

fn team(app: &App, at: usize) -> Option<u8> {
    app.world().resource::<LobbyState>().lobby.games()[0].seats[at].team
}

fn name_team(app: &mut App, side: u8, name: &str) {
    tap_control(app, "edit team", |p| {
        *p == Press::Room(RoomPress::TeamTarget(side))
    });
    tap_control(app, "team name", |p| {
        *p == Press::Shared(SharedPress::Focus(Field::TeamName))
    });
    for c in name.chars() {
        app.world_mut().write_message(typed(c));
    }
    app.update();
    assert_eq!(
        app.world()
            .resource::<LobbyState>()
            .lobby
            .field(Field::TeamName),
        name
    );
    app.world_mut()
        .write_message(pressed(KeyCode::Enter, Key::Enter));
    for _ in 0..6 {
        app.update();
    }
}

#[test]
fn the_seat_map_drop_is_the_host_button_at_the_displayed_revision() {
    use crate::lobby::room::places;
    use baylee_protocol::seating::{SeatAction, SeatCommand};
    let app = seated_in_a_room();
    let state = app.world().resource::<LobbyState>();
    let revision = state.lobby.games()[0].places.as_ref().unwrap().revision;
    let command = SeatCommand {
        from: 0,
        to: 1,
        revision,
        action: SeatAction::Place,
    };
    assert_eq!(
        places::assign(state, 0, 1, revision),
        Ok(Press::Room(RoomPress::Places(places::Action::Submit(
            command
        ))))
    );
    assert_eq!(
        places::assign(state, 0, 1, revision + 1),
        Err(Phrase::PlaceChanged)
    );
    assert_eq!(
        places::assign(state, 0, 7, revision),
        Err(Phrase::PlaceChanged)
    );
}

#[test]
fn named_target_shows_in_the_preview_and_reset_preserves_members() {
    let mut app = seated_in_a_room();
    let touch = PointerId::Touch(7);
    let side = RoomPress::TeamTarget(1);
    down(&mut app, touch, RoomPress::Inspect(0));
    release(&mut app, touch, side);
    name_team(&mut app, 1, "Ravens");
    assert_eq!(
        app.world().resource::<LobbyState>().lobby.games()[0].team_name(1),
        Some("Ravens")
    );
    down(&mut app, touch, RoomPress::Inspect(1));
    input(
        &mut app,
        touch,
        side,
        PointerAction::Move {
            delta: Vec2::Y * 120.,
        },
        120.,
    );
    assert!(
        labels(&mut app)
            .iter()
            .any(|text| text.contains("→  Ravens"))
    );
    assert_eq!(team(&app, 1), None);
    release(&mut app, touch, side);
    assert!(
        !labels(&mut app)
            .iter()
            .any(|text| text.contains("→  Ravens"))
    );
    assert_eq!(team(&app, 1), Some(1));
    tap_control(&mut app, "edit team", |p| *p == Press::Room(side));
    tap_control(&mut app, "restore team number", |p| {
        *p == Press::Room(RoomPress::ResetTeamName)
    });
    assert_eq!(
        app.world().resource::<LobbyState>().lobby.games()[0].team_name(1),
        None
    );
    assert_eq!(team(&app, 1), Some(1));
}

#[test]
fn drop_during_a_quiet_refresh_waits_and_rechecks_the_roster() {
    for changed in [false, true] {
        let mut app = seated_in_a_room();
        let mouse = PointerId::Mouse;
        down(&mut app, mouse, RoomPress::Inspect(0));
        assert!(
            app.world_mut()
                .resource_mut::<LobbyState>()
                .lobby
                .refresh()
                .is_some()
        );
        app.update();
        release(&mut app, mouse, RoomPress::TeamTarget(1));
        assert_eq!(team(&app, 0), None);
        {
            let mut state = app.world_mut().resource_mut::<LobbyState>();
            let mut games = state.lobby.games().to_vec();
            if changed {
                games[0].seats[1].team = Some(1);
            }
            state.lobby.apply(LobbyEvent::Games(GameListing::of(games)));
        }
        for _ in 0..6 {
            app.update();
        }
        assert_eq!(team(&app, 0), (!changed).then_some(1));
    }
}

#[test]
fn duplicate_team_name_keeps_editor_open_and_leaves_existing_teams_untouched() {
    let mut app = seated_in_a_room();
    for seat in 0..2 {
        down(&mut app, PointerId::Mouse, RoomPress::Inspect(seat));
        release(&mut app, PointerId::Mouse, RoomPress::TeamTarget(seat + 1));
    }
    name_team(&mut app, 1, "Ravens");
    name_team(&mut app, 2, "ravens");
    let state = app.world().resource::<LobbyState>();
    let game = &state.lobby.games()[0];
    assert!(state.room_target.is_some());
    assert_eq!(game.team_name(1), Some("Ravens"));
    assert_eq!(game.team_name(2), None);
}

#[test]
fn drag_survives_relayout_then_joins_a_tile_and_returns_to_solo() {
    let mut app = seated_in_a_room();
    let mouse = PointerId::Mouse;
    let touch = PointerId::Touch(4);
    let old = down(&mut app, mouse, RoomPress::Inspect(0));
    app.world_mut().resource_mut::<LobbyState>().set_changed();
    app.update();
    let fresh = press_target(&mut app, Press::Room(RoomPress::Inspect(0)));
    assert_ne!(old, fresh);
    let destination = RoomPress::TeamTarget(1);
    input(
        &mut app,
        mouse,
        destination,
        PointerAction::Move {
            delta: Vec2::Y * 120.,
        },
        120.,
    );
    let target = press_target(&mut app, Press::Room(destination));
    assert!(app.world().get::<Outline>(target).is_some());
    release(&mut app, mouse, destination);
    assert_eq!(team(&app, 0), Some(1));
    assert!(app.world().get::<Outline>(target).is_none());
    down(&mut app, touch, RoomPress::Inspect(1));
    // A second finger must not finish the first one's gesture.
    release(&mut app, PointerId::Touch(5), destination);
    assert_eq!(team(&app, 1), None);
    release(&mut app, touch, RoomPress::Inspect(0));
    assert_eq!(team(&app, 1), Some(1));
    down(&mut app, mouse, RoomPress::Inspect(1));
    release(&mut app, mouse, RoomPress::TeamTarget(0));
    assert_eq!(team(&app, 1), None);
    assert_eq!(team(&app, 0), Some(1));
}

#[test]
fn touch_portrait_explains_tapping_and_assigns_a_team_without_dragging() {
    let mut app = seated_in_a_room();
    let mut phone = Window::default();
    phone.resolution.set(844., 390.);
    app.world_mut().spawn(phone);
    app.insert_resource(crate::shellkit::InputClass::Touch)
        .insert_resource(UiScale(390. / 720.));
    app.update();
    let lang = app.world().resource::<LobbyState>().lobby.lang();
    let text = labels(&mut app);
    assert!(
        text.iter()
            .any(|t| t == Phrase::RoomTeamMoveHint.text(lang))
    );
    let inspect = press_target(&mut app, Press::Room(RoomPress::Inspect(0)));
    assert!(
        app.world()
            .get::<crate::ui_button::OwnTouch>(inspect)
            .is_some()
    );
    tap_control(&mut app, "open portrait", |p| {
        *p == Press::Room(RoomPress::Inspect(0))
    });
    let text = labels(&mut app);
    assert!(text.contains(&Phrase::RoomTeamSelect.text(lang).to_uppercase()));
    assert_eq!(team(&app, 0), None);
    tap_control(&mut app, "pick the first team", |p| {
        *p == Press::Room(RoomPress::SeatTeam(0, 0, 1))
    });
    assert_eq!(team(&app, 0), Some(1));
    assert_eq!(team(&app, 1), None);
    // The host can also assign from the team editor, then remove the same
    // player from their portrait. No drag or hover is required for either.
    tap_control(&mut app, "open team", |p| {
        *p == Press::Room(RoomPress::TeamTarget(1))
    });
    tap_control(&mut app, "add P2", |p| {
        *p == Press::Room(RoomPress::SeatTeam(0, 1, 1))
    });
    assert_eq!(team(&app, 1), Some(1));
    tap_control(&mut app, "inspect P2", |p| {
        *p == Press::Room(RoomPress::Inspect(1))
    });
    tap_control(&mut app, "return to solo", |p| {
        *p == Press::Room(RoomPress::SeatTeam(0, 1, 0))
    });
    assert_eq!(team(&app, 1), None);
}

#[test]
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
fn touch_two_row_table_keeps_pairing_in_each_ai_seat_menu() {
    let mut app = headless();
    app.world_mut().resource_mut::<LobbyState>().offline =
        Some(crate::lobby::offline::Offline::without_a_file());
    let mut phone = Window::default();
    phone.resolution.set(844., 390.);
    app.world_mut().spawn(phone);
    app.insert_resource(crate::shellkit::InputClass::Touch)
        .insert_resource(UiScale(390. / 720.));
    app.update();
    tap_control(&mut app, "play offline", |p| {
        *p == Press::Front(FrontPress::PlayOffline)
    });
    press(&mut app, Press::Play(PlayPress::CreateTable));
    press(&mut app, Press::Play(PlayPress::Players(8)));
    tap_control(&mut app, "open table", |p| {
        *p == Press::Play(PlayPress::Open)
    });
    let pair = |i| Press::Room(RoomPress::Mcp(crate::lobby::room::mcp::Press::Pair(i)));
    for seat in 1..8 {
        assert!(!presses(&mut app).contains(&pair(seat)));
        let more = Press::Shared(SharedPress::OpenMenu(ShellMenu::Seat(seat)));
        press(&mut app, more);
        app.update();
        assert!(presses(&mut app).contains(&pair(seat)));
        assert!(presses(&mut app).contains(&Press::Room(RoomPress::Api(
            crate::lobby::room::api::Press::Open(seat),
        ))));
        press(&mut app, more);
        app.update();
    }
}

#[test]
fn cancelled_touch_short_tap_and_nested_controls_never_assign_a_team() {
    let mut app = seated_in_a_room();
    let finger = PointerId::Touch(8);
    let destination = RoomPress::TeamTarget(1);
    down(&mut app, finger, RoomPress::Inspect(0));
    input(&mut app, finger, destination, PointerAction::Cancel, 120.);
    release(&mut app, finger, destination);
    assert_eq!(team(&app, 0), None);
    down(&mut app, finger, RoomPress::Inspect(0));
    input(
        &mut app,
        finger,
        destination,
        PointerAction::Release(PointerButton::Primary),
        crate::ui_button::TOUCH_SLOP,
    );
    assert_eq!(team(&app, 0), None);
    down(&mut app, PointerId::Mouse, RoomPress::Position(0));
    release(&mut app, PointerId::Mouse, destination);
    assert_eq!(team(&app, 0), None);
}
