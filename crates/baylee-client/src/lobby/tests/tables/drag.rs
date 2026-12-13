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
        4.,
    );
    assert_eq!(team(&app, 0), None);
    down(&mut app, PointerId::Mouse, RoomPress::Position(0));
    release(&mut app, PointerId::Mouse, destination);
    assert_eq!(team(&app, 0), None);
}
