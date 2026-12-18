use super::*;
use crate::{
    Stage, View, WorldCamera,
    input::{Route, navigate},
    tests::snapshot,
};
use baylee_world_client_core::{Phase, WorldClient};
use baylee_world_protocol::{Command, Zone};
use bevy::{input::mouse::MouseWheel, window::PrimaryWindow};

#[test]
fn the_camera_defines_the_axes_and_all_eight_headings_have_unit_length() {
    let mut keys = ButtonInput::default();
    keys.press(KeyCode::KeyW);
    assert_eq!(heading(&keys, Quat::IDENTITY), Point { x: 0, z: -100 });
    assert_eq!(
        heading(&keys, Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
        Point { x: -100, z: 0 }
    );
    let rotation = Transform::from_xyz(8.7, 19.5, 20.0)
        .looking_at(Vec3::ZERO, Vec3::Y)
        .rotation;
    for vertical in [None, Some(KeyCode::KeyW), Some(KeyCode::KeyS)] {
        for horizontal in [None, Some(KeyCode::KeyA), Some(KeyCode::KeyD)] {
            keys.reset_all();
            for key in [vertical, horizontal].into_iter().flatten() {
                keys.press(key);
            }
            let direction = heading(&keys, rotation);
            assert!(direction.valid_steering());
            assert_eq!(
                direction == Point::default(),
                vertical.is_none() && horizontal.is_none()
            );
            let projected =
                rotation.inverse() * Vec3::new(f32::from(direction.x), 0.0, f32::from(direction.z));
            if let Some(key) = vertical {
                assert_eq!(projected.y > 0.0, key == KeyCode::KeyW);
            }
            if let Some(key) = horizontal {
                assert_eq!(projected.x > 0.0, key == KeyCode::KeyD);
            }
        }
    }
}

#[test]
fn an_opposing_key_stops_immediately_and_shortcuts_remain_suppressed_until_release() {
    let mut drive = Drive::default();
    let camera = GlobalTransform::default();
    let mut keys = ButtonInput::default();
    let mut sample =
        |keys: &ButtonInput<KeyCode>, now| drive.sample(Some(keys), Some(&camera), false, now);
    keys.press(KeyCode::KeyW);
    let forward = Point { x: 0, z: -100 };
    assert_eq!(sample(&keys, 0.0), Some(forward));
    assert_eq!(sample(&keys, 0.05), None);
    assert_eq!(sample(&keys, 0.11), Some(forward));
    keys.press(KeyCode::KeyS);
    assert_eq!(sample(&keys, 0.12), Some(Point::default()));
    keys.release(KeyCode::KeyS);
    assert_eq!(sample(&keys, 0.22), Some(forward));
    keys.press(KeyCode::SuperLeft);
    assert_eq!(sample(&keys, 0.23), Some(Point::default()));
    keys.release(KeyCode::SuperLeft);
    assert_eq!(sample(&keys, 0.5), None);
    keys.release(KeyCode::KeyW);
    assert_eq!(sample(&keys, 0.6), None);
    keys.press(KeyCode::KeyW);
    assert_eq!(sample(&keys, 0.7), Some(forward));
}

#[test]
fn rapid_changes_and_taps_stay_under_the_gateway_rate_limit() {
    let camera = GlobalTransform::default();
    for alternate in [true, false] {
        let mut drive = Drive::default();
        let mut keys = ButtonInput::default();
        let mut count = 0;
        for frame in 0..240 {
            keys.reset_all();
            if frame % 2 == 0 {
                keys.press(KeyCode::KeyW);
            } else if alternate {
                keys.press(KeyCode::KeyS);
            }
            if drive
                .sample(Some(&keys), Some(&camera), false, f64::from(frame) / 240.0)
                .is_some()
            {
                count += 1;
            }
        }
        assert!((1..30).contains(&count), "{count} messages");
    }
}

fn scene() -> (App, Entity, Entity) {
    let town = snapshot(Zone::Town);
    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .add_message::<MouseWheel>()
        .insert_resource(Stage {
            view: View::Explore(Zone::Town, town.exit),
            ..default()
        })
        .insert_resource(WorldClient {
            phase: Phase::Exploring,
            view: Some(Box::new(town)),
            blocked: true, // Pointer hover alone.
            ..default()
        })
        .add_systems(Update, navigate);
    let world = app.world_mut();
    let window = world
        .spawn((
            Window {
                focused: true,
                ..default()
            },
            PrimaryWindow,
        ))
        .id();
    world.spawn((Camera::default(), WorldCamera, GlobalTransform::default()));
    let marker = world
        .spawn((
            Route::default(),
            Drive::default(),
            Visibility::Visible,
            Transform::default(),
        ))
        .id();
    (app, window, marker)
}

fn tick(app: &mut App) -> Option<Command> {
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(std::time::Duration::from_millis(100));
    app.update();
    app.world_mut()
        .resource_mut::<WorldClient>()
        .outbox
        .pop_front()
}

#[test]
fn portal_command_supersedes_held_steering_until_key_up() {
    let (mut app, _, _) = scene();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyW);
    assert!(matches!(tick(&mut app), Some(Command::Steer(_))));
    let approach = Command::Move(Point { x: 18, z: 40 });
    {
        let mut client = app.world_mut().resource_mut::<WorldClient>();
        client.keyboard_blocked = true;
        client.send(approach.clone());
    }
    assert_eq!(tick(&mut app), Some(approach));
    app.world_mut()
        .resource_mut::<WorldClient>()
        .keyboard_blocked = false;
    assert_eq!(tick(&mut app), None);
}

#[test]
fn fresh_steering_cancels_a_waypoint_jump_even_on_the_arrival_frame() {
    let (mut app, _, _) = scene();
    let mut forest = snapshot(Zone::Forest);
    forest.me.at = forest
        .exits
        .iter()
        .find(|e| e.to == Zone::Dungeon)
        .unwrap()
        .at;
    let portal = forest.waypoint();
    assert!(!forest.me.near_portal(portal));
    app.world_mut().resource_mut::<Stage>().view = View::Explore(Zone::Forest, forest.exit);
    {
        let mut client = app.world_mut().resource_mut::<WorldClient>();
        client.view = Some(Box::new(forest));
        client.atlas_trip = Some(baylee_world_client_core::AtlasTrip::Waypoint(
            Zone::Forest,
            Zone::Town,
        ));
    }
    assert_eq!(tick(&mut app), Some(Command::Move(portal)));
    app.world_mut()
        .resource_mut::<WorldClient>()
        .view
        .as_mut()
        .unwrap()
        .me
        .at = portal;
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyW);
    assert_eq!(
        tick(&mut app),
        Some(Command::Steer(Point { x: 0, z: -100 }))
    );
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset_all();
    assert_eq!(tick(&mut app), Some(Command::Steer(Point::default())));
    assert_eq!(tick(&mut app), None);
}

#[test]
fn report_capture_drains_scroll_and_never_resumes_a_key_typed_in_the_form() {
    use bevy::input::{mouse::MouseScrollUnit, touch::TouchPhase};
    let (mut game, window, _) = scene();
    let height = crate::camera::DEFAULT_HEIGHT;
    game.world_mut().resource_mut::<Stage>().requested_zoom = height;
    game.world_mut()
        .resource_mut::<WorldClient>()
        .keyboard_blocked = true;
    game.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyW);
    let scroll = || MouseWheel {
        unit: MouseScrollUnit::Line,
        x: 0.,
        y: 1.,
        window,
        phase: TouchPhase::Moved,
    };
    game.world_mut().write_message(scroll());
    assert_eq!(tick(&mut game), None);
    {
        let mut client = game.world_mut().resource_mut::<WorldClient>();
        client.blocked = false;
        client.keyboard_blocked = false;
    }
    assert_eq!(tick(&mut game), None);
    assert!((game.world().resource::<Stage>().requested_zoom - height).abs() < f32::EPSILON);
    game.world_mut().write_message(scroll());
    assert_eq!(tick(&mut game), None);
    assert!(game.world().resource::<Stage>().requested_zoom < height);
}

#[test]
fn the_scene_stops_on_capture_or_focus_loss_and_never_resumes_a_key_typed_in_chat() {
    let (mut app, window, marker) = scene();
    let stop = Command::Steer(Point::default());
    let forward = Command::Steer(Point { x: 0, z: -100 });
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyW);
    assert_eq!(tick(&mut app), Some(forward.clone()));
    assert_eq!(
        app.world().get::<Visibility>(marker),
        Some(&Visibility::Hidden)
    );
    app.world_mut()
        .resource_mut::<WorldClient>()
        .keyboard_blocked = true;
    assert_eq!(tick(&mut app), Some(stop.clone()));
    app.world_mut()
        .resource_mut::<WorldClient>()
        .keyboard_blocked = false;
    assert_eq!(tick(&mut app), None);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset_all();
    assert_eq!(tick(&mut app), None);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyW);
    assert_eq!(tick(&mut app), Some(forward.clone()));
    app.world_mut().get_mut::<Window>(window).unwrap().focused = false;
    assert_eq!(tick(&mut app), Some(stop));
    app.world_mut().get_mut::<Window>(window).unwrap().focused = true;
    assert_eq!(tick(&mut app), None);
    #[cfg(all(feature = "dev-control", not(target_arch = "wasm32")))]
    {
        app.insert_resource(crate::PassiveInput);
        app.world_mut().get_mut::<Window>(window).unwrap().focused = false;
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset_all();
        assert_eq!(tick(&mut app), None);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyW);
        assert_eq!(tick(&mut app), Some(forward));
    }
}
