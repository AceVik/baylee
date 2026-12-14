use std::time::Duration;

use super::*;

#[test]
fn brackets_follow_the_inner_edges_even_when_walls_are_reordered() {
    use baylee_world_protocol::Point;
    let wall = |start, end, z| Footprint::Rect {
        min: Point {
            x: start,
            z: z - 12,
        },
        max: Point { x: end, z },
    };
    let mounts = sconces(&[
        wall(27, 220, 32),
        wall(-220, -28, 240),
        wall(-220, -43, 32),
        wall(28, 220, 240),
        wall(-70, -58, 105),
    ]);
    assert_eq!(mounts.len(), 1);
    let [left, right] = mounts[0];
    assert!(left.distance(Vec3::new(-4.85, 1.28, 3.2)) < 0.001);
    assert!(right.distance(Vec3::new(3.25, 1.28, 3.2)) < 0.001);
}

#[test]
fn shared_mesh_cycle_drives_the_light_and_respects_reduced_motion() {
    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<MotionSettings>()
        .add_systems(Update, animate);
    let mut meshes = Assets::<Mesh>::default();
    let mut materials = Assets::<StandardMaterial>::default();
    let kit = Kit::new(&mut meshes, &mut materials);
    let world = app.world_mut();
    let lamp = world.spawn(PointLight::default()).id();
    let hearth = Hearth {
        frames: kit.frames.clone(),
        phase: 0.0,
        power: 35_000.0,
        lamp,
    };
    let start = hearth.mesh(0.0).clone();
    let fire = world.spawn((Mesh3d(start.clone()), hearth)).id();
    let tick = Duration::from_millis(125);
    world.resource_mut::<Time>().advance_by(tick);
    app.update();

    let world = app.world_mut();
    let mesh = world.get::<Mesh3d>(fire).unwrap().clone();
    let pose = *world.get::<Transform>(fire).unwrap();
    let intensity = world.get::<PointLight>(lamp).unwrap().intensity;
    assert_ne!(mesh.0, start);
    assert_eq!(mesh.0, kit.frames[3]);
    assert!(pose.rotation != Quat::IDENTITY);
    assert!((35_000.0..41_000.0).contains(&intensity));
    world.resource_mut::<MotionSettings>().reduced = true;
    world.resource_mut::<Time>().advance_by(tick);
    app.update();

    let world = app.world();
    assert_eq!(world.get::<Mesh3d>(fire).unwrap().0, mesh.0);
    assert_eq!(*world.get::<Transform>(fire).unwrap(), pose);
    let now = world.get::<PointLight>(lamp).unwrap().intensity;
    assert!((now - intensity).abs() < f32::EPSILON);
    assert_eq!(meshes.len(), FRAMES + 2);
    assert_eq!(materials.len(), 1);
}
