use super::*;
use baylee_world_engine::World as Content;
use baylee_world_protocol::Point;
use bevy::mesh::VertexAttributeValues::Float32x3;
use std::time::Duration;

fn render(zone: Zone, obstacles: &[Footprint]) -> (World, Entity, usize) {
    let mut scene = World::new();
    let root = scene.spawn_empty().id();
    let mut meshes = Assets::default();
    let mut materials = Assets::default();
    {
        let mut commands = scene.commands();
        let mut draw = Painter::new(&mut commands, root, &mut meshes, &mut materials);
        paint(&mut draw, zone, obstacles);
    }
    scene.flush();
    let mut vertices = 0;
    for (_, mesh) in meshes.iter() {
        let count = mesh.count_vertices();
        assert_ne!(count, 0);
        vertices += count;
        for attribute in [Mesh::ATTRIBUTE_POSITION, Mesh::ATTRIBUTE_NORMAL] {
            let Some(Float32x3(data)) = mesh.attribute(attribute) else {
                panic!("missing geometry in {zone:?}");
            };
            assert!(data.iter().flatten().all(|v| v.is_finite()));
        }
        if let Some(indices) = mesh.indices() {
            assert!(indices.iter().all(|n| n < count));
        }
    }
    (scene, root, vertices)
}

#[test]
fn shipped_highlands_match_collision_and_leave_no_orphans() {
    let contents = Content::builtin().unwrap();
    for zone in [Zone::Bloom, Zone::Summit] {
        let obstacles = &contents.zone(zone).obstacles;
        let (mut scene, root, vertices) = render(zone, obstacles);
        assert!(vertices < 950_000, "{zone:?} used {vertices} vertices");
        assert!(scene.entities().count_spawned() < 190);
        let mut blockers = scene.query::<(&Cover, &Transform, Option<&Wall>)>();
        let mut area = 0.;
        let mut towers = 0;
        for &base in obstacles {
            match base {
                Footprint::Disc { center, radius } => {
                    let at = ground(center);
                    assert!(
                        blockers.iter(&scene).any(|(cover, pose, wall)| {
                            wall.is_none()
                                && pose.translation == at
                                && cover.radius > 0.
                                && cover.height > 0.
                        }),
                        "{zone:?} at {at:?}"
                    );
                    towers += usize::from(radius >= 20);
                }
                Footprint::Rect { min, max } if zone == Zone::Summit => {
                    let size = ground(max) - ground(min);
                    area += size.x * size.z;
                }
                Footprint::Rect { .. } => {}
            }
        }
        let covered: f32 = blockers
            .iter(&scene)
            .filter_map(|(_, _, wall)| wall.map(|w| 4. * w.0.x * w.0.y))
            .sum();
        assert!((area - covered).abs() < 0.001);
        let mut mounts = scene.query::<&Mount>();
        assert!(
            mounts
                .iter(&scene)
                .all(|m| scene.get::<Cover>(m.0).is_some())
        );
        let mut layers = scene.query::<&Halo>();
        let count = layers.iter(&scene).count();
        if zone == Zone::Summit {
            assert_eq!(count, towers);
        } else {
            assert!(count >= 6);
        }
        let mut lights = scene.query::<&PointLight>();
        assert!((1..=8).contains(&lights.iter(&scene).count()));
        assert!(lights.iter(&scene).all(|l| !l.shadow_maps_enabled));
        scene.despawn(root);
        assert_eq!(
            scene.entities().count_spawned(),
            World::new().entities().count_spawned()
        );
    }
}

#[test]
fn modified_zones_limit_the_cost_of_many_landmarks_and_thin_banks() {
    let mut obstacles = vec![
        Footprint::Disc {
            center: Point { x: 70, z: 120 },
            radius: 32,
        };
        32
    ];
    obstacles.extend([
        Footprint::Rect {
            min: Point { x: -220, z: 10 },
            max: Point { x: 220, z: 11 },
        },
        Footprint::Disc {
            center: Point { x: 0, z: 0 },
            radius: 1,
        },
        Footprint::Disc {
            center: Point { x: 0, z: 0 },
            radius: 240,
        },
    ]);
    for zone in [Zone::Bloom, Zone::Summit] {
        let (mut scene, _, vertices) = render(zone, &obstacles);
        assert!(vertices < 950_000, "{zone:?} used {vertices} vertices");
        let mut lights = scene.query::<&PointLight>();
        assert!(lights.iter(&scene).count() <= 8);
        let mut walls = scene.query::<&Wall>();
        assert_eq!(
            walls.iter(&scene).count(),
            usize::from(zone == Zone::Summit)
        );
    }
}

#[test]
fn lightning_stays_on_the_conductor_and_reduced_motion_freezes_both_layers() {
    let mut app = App::new();
    let mut clock = Time::<()>::default();
    clock.advance_by(Duration::from_secs(3));
    app.insert_resource(clock)
        .init_resource::<MotionSettings>()
        .add_systems(Update, animate);
    let at = Vec3::new(1.7, 4.5, 6.3);
    let layers = [
        Halo::Moths {
            phase: 0.51,
            centre: at,
        },
        Halo::Lightning { phase: 1.87 },
    ]
    .map(|layer| {
        app.world_mut()
            .spawn((layer, Transform::from_translation(at)))
            .id()
    });
    let poses = |app: &App| layers.map(|id| *app.world().get::<Transform>(id).unwrap());
    app.update();
    let moving = poses(&app);
    assert_ne!(moving[0].translation, at);
    assert_ne!(moving[1].rotation, Quat::IDENTITY);
    assert_eq!(moving[1].transform_point(Vec3::Y), at + Vec3::Y);
    app.world_mut().resource_mut::<MotionSettings>().reduced = true;
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_secs(1));
    app.update();
    assert_eq!(poses(&app), moving);
}
