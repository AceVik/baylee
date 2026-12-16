use super::*;
use baylee_world_client_core::WorldClient;
use bevy::{
    camera::ScalingMode,
    window::{PrimaryWindow, WindowResolution},
};

fn preview() -> (App, Entity) {
    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<WorldClient>()
        .init_resource::<MotionSettings>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<Image>>()
        .init_resource::<Assets<StandardMaterial>>()
        .add_plugins(AvatarPlugin);
    app.world_mut().spawn((
        PrimaryWindow,
        Window {
            resolution: WindowResolution::new(2000, 1000),
            ..default()
        },
    ));
    let camera = app
        .world_mut()
        .spawn((
            crate::WorldCamera,
            Transform::from_xyz(0., 0., 20.),
            Projection::from(OrthographicProjection {
                scaling_mode: ScalingMode::FixedVertical {
                    viewport_height: 1.,
                },
                scale: 10.,
                ..OrthographicProjection::default_3d()
            }),
        ))
        .id();
    (app, camera)
}

fn traveller(app: &mut App, person: Person, x: f32) -> Entity {
    app.world_mut()
        .spawn((
            Avatar::player(default()),
            ActorMotion::default(),
            Visibility::Inherited,
            Transform::from_xyz(x, 0., 0.),
            person,
        ))
        .id()
}

fn pose_tick(app: &App, id: Entity) -> bevy::ecs::change_detection::Tick {
    app.world()
        .entity(id)
        .get_ref::<Rig>()
        .unwrap()
        .last_changed()
}

#[test]
fn distant_rigs_sleep_but_speakers_and_silhouettes_at_the_edge_are_animated() {
    let (mut app, camera) = preview();
    let hero = traveller(&mut app, Person::Me, 0.);
    let edge = traveller(&mut app, Person::Inhabitant(1), -13.);
    let distant = (2..12)
        .map(|index| traveller(&mut app, Person::Inhabitant(index), 20.))
        .collect::<Vec<_>>();
    app.update();
    let hero_tick = pose_tick(&app, hero);
    let edge_tick = pose_tick(&app, edge);
    app.update();
    assert_ne!(pose_tick(&app, hero), hero_tick);
    assert_ne!(pose_tick(&app, edge), edge_tick);
    for &id in &distant {
        assert!(app.world().get::<Rig>(id).is_none());
        assert_eq!(app.world().get::<Visibility>(id), Some(&Visibility::Hidden));
    }
    app.world_mut().resource_mut::<WorldClient>().dialogue = Some(2);
    app.update();
    assert!(app.world().get::<Rig>(distant[0]).is_some());
    assert!(app.world().get::<Rig>(distant[1]).is_none());
    app.world_mut().resource_mut::<WorldClient>().dialogue = None;
    app.update();
    let sleeping = pose_tick(&app, distant[0]);
    app.update();
    assert_eq!(pose_tick(&app, distant[0]), sleeping);
    // A costume edit reaches a parked actor, but no joints are rebuilt until
    // the actor can cast a visible shadow again.
    app.world_mut()
        .get_mut::<Avatar>(distant[0])
        .unwrap()
        .appearance
        .people = People::Foxfolk;
    app.update();
    assert_eq!(pose_tick(&app, distant[0]), sleeping);

    // A turn brings the group into frame along the new camera axis.
    *app.world_mut().get_mut::<Transform>(camera).unwrap() =
        Transform::from_xyz(25., 0., 0.).looking_at(Vec3::ZERO, Vec3::Y);
    app.update();
    for &id in &distant {
        assert!(app.world().get::<Rig>(id).is_some());
        assert_eq!(
            app.world().get::<Visibility>(id),
            Some(&Visibility::Inherited)
        );
    }
    assert_eq!(
        app.world()
            .get::<Rig>(distant[0])
            .unwrap()
            .costume
            .avatar
            .appearance
            .people,
        People::Foxfolk
    );
}

#[test]
fn reduced_motion_evaluates_once_and_resizes_existing_joints_on_demand() {
    let (mut app, _) = preview();
    let hero = traveller(&mut app, Person::Me, 0.);
    app.world_mut().resource_mut::<MotionSettings>().reduced = true;
    app.update();
    let head = app.world().get::<Rig>(hero).unwrap().joints[0].1;
    let height = |app: &App| app.world().get::<Transform>(head).unwrap().translation.y;
    let before = height(&app);
    let rested = pose_tick(&app, hero);
    app.update();
    assert_eq!(pose_tick(&app, hero), rested);
    app.world_mut()
        .get_mut::<Avatar>(hero)
        .unwrap()
        .appearance
        .height = Appearance::MAX_HEIGHT;
    app.update();
    assert!(height(&app) > before);
    let resized = pose_tick(&app, hero);
    app.update();
    assert_eq!(pose_tick(&app, hero), resized);
    app.world_mut().resource_mut::<MotionSettings>().reduced = false;
    app.update();
    assert_ne!(pose_tick(&app, hero), resized);
}
