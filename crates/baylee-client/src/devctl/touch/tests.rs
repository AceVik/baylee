use super::{Queue, install};
use crate::devctl::tests::{ask, harness};
use bevy::{
    ecs::message::Messages,
    input::touch::{TouchInput, Touches, touch_screen_input_system},
    picking::{
        PickingSystems,
        input::{deactivate_touch_pointers, touch_pick_events},
        pointer::{PointerAction, PointerButton, PointerId, PointerInput},
    },
    prelude::*,
};

fn sample(app: &mut App, id: u64, x: f32, y: f32) -> PointerAction {
    app.update();
    let world = app.world();
    let mut typed = world
        .resource::<Messages<TouchInput>>()
        .iter_current_update_messages();
    let finger = typed.next().expect("a native sample");
    assert_eq!((finger.id, finger.position), (id, Vec2::new(x, y)));
    assert!(typed.next().is_none());
    let mut events = world
        .resource::<Messages<PointerInput>>()
        .iter_current_update_messages();
    let event = events.next().expect("a pointer sample from picking");
    assert_eq!(event.pointer_id, PointerId::Touch(id));
    assert_eq!(event.location.position, finger.position);
    assert!(events.next().is_none());
    event.action
}

#[test]
fn two_contacts_reach_gestures_and_picking_in_order_and_retire_independently() {
    let (mut app, tx) = harness();
    install(&mut app);
    app.init_resource::<Touches>()
        .init_resource::<bevy::picking::pointer::PointerMap>()
        .add_message::<PointerInput>()
        .add_systems(First, touch_pick_events.in_set(PickingSystems::Input))
        .add_systems(PreUpdate, touch_screen_input_system)
        .add_systems(Last, deactivate_touch_pointers);

    let [first, second, moved, canceled, ended] = [
        r#"{"phase":"start","id":9,"x":21.5,"y":50}"#,
        r#"{"phase":"start","id":3,"x":57,"y":90}"#,
        r#"{"phase":"move","id":9,"x":31.5,"y":48}"#,
        r#"{"phase":"cancel","id":3,"x":57,"y":90}"#,
        r#"{"phase":"end","id":9,"x":31.5,"y":48}"#,
    ]
    .map(|body| ask(&tx, "/touch", body));
    app.update();
    assert!(
        first.try_recv().is_err(),
        "pump must wait for the input frame"
    );
    assert!(matches!(
        sample(&mut app, 9, 21.5, 50.0),
        PointerAction::Press(PointerButton::Primary)
    ));
    assert!(app.world().resource::<Touches>().just_pressed(9));
    assert_eq!(first.try_recv().unwrap(), r#"{"ok":true}"#);
    assert!(second.try_recv().is_err());
    assert!(matches!(
        sample(&mut app, 3, 57.0, 90.0),
        PointerAction::Press(PointerButton::Primary)
    ));
    assert!(
        matches!(sample(&mut app, 9, 31.5, 48.0), PointerAction::Move { delta } if delta == Vec2::new(10.0, -2.0))
    );
    assert_eq!(
        app.world()
            .resource::<Touches>()
            .get_pressed(9)
            .unwrap()
            .position(),
        Vec2::new(31.5, 48.0)
    );
    assert!(matches!(
        sample(&mut app, 3, 57.0, 90.0),
        PointerAction::Cancel
    ));
    assert!(app.world().resource::<Touches>().just_canceled(3));
    assert!(app.world().resource::<Touches>().get_pressed(9).is_some());
    assert!(matches!(
        sample(&mut app, 9, 31.5, 48.0),
        PointerAction::Release(PointerButton::Primary)
    ));
    assert!(app.world().resource::<Touches>().just_released(9));
    for ack in [second, moved, canceled, ended] {
        assert_eq!(ack.try_recv().unwrap(), r#"{"ok":true}"#);
    }
    let world = app.world_mut();
    assert_eq!(world.query::<&PointerId>().iter(world).count(), 0);
    assert!(world.resource::<Queue>().active.is_empty());
}

#[test]
fn a_tap_is_down_in_one_frame_and_up_in_the_next() {
    let (mut app, tx) = harness();
    install(&mut app);
    app.init_resource::<Touches>()
        .init_resource::<bevy::picking::pointer::PointerMap>()
        .add_message::<PointerInput>()
        .add_systems(First, touch_pick_events.in_set(PickingSystems::Input))
        .add_systems(PreUpdate, touch_screen_input_system)
        .add_systems(Last, deactivate_touch_pointers);

    let answer = ask(&tx, "/touch", r#"{"phase":"tap","id":1,"x":40,"y":30}"#);
    app.update();
    let down = sample(&mut app, 1, 40.0, 30.0);
    assert!(matches!(down, PointerAction::Press(PointerButton::Primary)));
    assert!(answer.try_recv().is_err(), "answered with the finger down");
    let up = sample(&mut app, 1, 40.0, 30.0);
    assert!(matches!(up, PointerAction::Release(PointerButton::Primary)));
    assert_eq!(answer.try_recv().unwrap(), r#"{"ok":true}"#);
}

#[test]
fn bad_samples_cannot_steal_a_contact_or_release_it_by_accident() {
    let mut queue = Queue::default();
    let window = Window::default();
    let primary = Some((Entity::PLACEHOLDER, &window));
    let touches = Touches::default();
    let begin = r#"{"phase":"start","id":2,"x":20,"y":4}"#;
    queue.sample(begin, primary, &touches).unwrap();
    for body in [
        begin,
        r#"{"phase":"move","id":1,"x":20,"y":4}"#,
        r#"{"phase":"end","id":2,"x":-1,"y":4}"#,
        r#"{"phase":"end","id":2,"x":1e300,"y":4}"#,
        r#"{"phase":"end","id":2,"x":20}"#,
        r#"{"phase":"cancel","id":4,"x":20,"y":4}"#,
        r#"{"phase":"tap","id":2,"x":20,"y":4}"#,
    ] {
        assert!(queue.sample(body, primary, &touches).is_err(), "{body}");
        assert_eq!(queue.active.len(), 1);
        assert!(queue.active.contains(&2));
    }
    queue
        .sample(
            r#"{"phase":"cancel","id":2,"x":2000,"y":4}"#,
            primary,
            &touches,
        )
        .unwrap();
    assert!(queue.active.is_empty());
    queue.sample(begin, primary, &touches).unwrap();
}
