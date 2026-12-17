use super::*;
use baylee_world_engine::World as Content;
use bevy::mesh::VertexAttributeValues::Float32x3;
use std::time::Duration;

fn render(
    zone: Zone,
    obstacles: &[Footprint],
    extent: i16,
    scenery: &[Prop],
) -> (World, Entity, Assets<Mesh>) {
    let mut scene = World::new();
    let parent = scene.spawn_empty().id();
    let mut meshes = Assets::default();
    let mut materials = Assets::default();
    {
        let mut commands = scene.commands();
        let mut draw = Painter::new(&mut commands, parent, &mut meshes, &mut materials);
        paint(&mut draw, zone, obstacles, extent, scenery);
    }
    scene.flush();
    (scene, parent, meshes)
}

fn verify_meshes(meshes: &Assets<Mesh>) -> usize {
    let mut count = 0;
    for (_, mesh) in meshes.iter() {
        let n = mesh.count_vertices();
        assert!(n > 0);
        count += n;
        for attribute in [Mesh::ATTRIBUTE_POSITION, Mesh::ATTRIBUTE_NORMAL] {
            let Some(Float32x3(data)) = mesh.attribute(attribute) else {
                panic!("missing geometry");
            };
            assert_eq!(data.len(), n);
            assert!(data.iter().flatten().all(|v| v.is_finite()));
        }
        if let Some(indices) = mesh.indices() {
            assert!(indices.iter().all(|i| i < n));
        }
    }
    count
}

#[test]
fn the_shipped_frontier_is_bounded_and_each_disc_has_its_own_cover() {
    let contents = Content::builtin().unwrap();
    for zone in [
        Zone::Meadow,
        Zone::Fen,
        Zone::Ridge,
        Zone::Frost,
        Zone::Gorge,
    ] {
        let obstacles = &contents.zone(zone).obstacles;
        let scenery = &contents.zone(zone).scenery;
        let (mut scene, root, meshes) = render(zone, obstacles, zone.radius(), scenery);
        let vertices = verify_meshes(&meshes);
        // Four times the original land area, under twice its geometry
        // budget even counting the reduced foliage proxies.
        assert!(vertices < 1_200_000, "{zone:?} used {vertices} vertices");
        let mut covers = scene.query::<(&Cover, &Transform)>();
        for &obstacle in obstacles {
            if let Footprint::Disc { center, radius } = obstacle {
                if supplied_by_kit(zone, center, radius, scenery) {
                    assert!(!supplied_by_kit(zone, center, radius, &[]));
                    continue;
                }
                assert!(
                    covers.iter(&scene).any(|(cover, pose)| {
                        pose.translation == ground(center) && cover.radius > 0. && cover.height > 0.
                    }),
                    "missing occluder in {zone:?} at {center:?}"
                );
            }
        }
        let mut wheels = scene.query::<&Wheel>();
        let expected = match zone {
            Zone::Meadow | Zone::Ridge => 2,
            Zone::Fen => 0,
            _ => 1,
        };
        assert_eq!(wheels.iter(&scene).count(), expected, "{zone:?}");
        assert!(scene.entities().count_spawned() < 180);
        scene.despawn(root);
        // Bevy retains the allocated slots after despawn. A fresh world
        // already has an entity for its default query filter resource.
        assert_eq!(
            scene.entities().count_spawned(),
            World::new().entities().count_spawned()
        );
    }
}

#[test]
fn legacy_districts_keep_the_compact_geometry_budget_and_wheel_count() {
    let contents = Content::builtin().unwrap();
    for zone in [Zone::Meadow, Zone::Fen, Zone::Ridge] {
        let original: Vec<_> = contents
            .zone(zone)
            .obstacles
            .iter()
            .copied()
            .filter(|item| {
                let inside = |p: &Point| p.within(Point::COMPACT);
                match item {
                    Footprint::Disc { center, .. } => inside(center),
                    Footprint::Rect { min, max } => inside(min) && inside(max),
                }
            })
            .collect();
        let (mut scene, _, meshes) = render(zone, &original, Point::COMPACT, &[]);
        assert!(verify_meshes(&meshes) < 640_000);
        assert!(scene.entities().count_spawned() < 128);
        let mut wheels = scene.query::<&Wheel>();
        assert_eq!(wheels.iter(&scene).count(), usize::from(zone != Zone::Fen));
    }
}

#[test]
fn edited_banks_handle_extreme_aspect_ratios_and_no_degenerate_geometry() {
    let obstacles = [
        Footprint::Rect {
            min: Point { x: -240, z: -240 },
            max: Point { x: 240, z: -239 },
        },
        Footprint::Rect {
            min: Point { x: 0, z: 0 },
            max: Point { x: 1, z: 1 },
        },
        Footprint::Disc {
            center: Point { x: -80, z: 44 },
            radius: 1,
        },
    ];
    for zone in [
        Zone::Meadow,
        Zone::Fen,
        Zone::Ridge,
        Zone::Frost,
        Zone::Gorge,
    ] {
        let (_, _, meshes) = render(zone, &obstacles, Point::COMPACT, &[]);
        let vertices = verify_meshes(&meshes);
        assert!(vertices < 280_000, "{zone:?} used {vertices} vertices");
    }
}

#[test]
fn neighbouring_trees_share_the_wind_shader_but_have_distinct_crowns() {
    let discs = [-160, -80, 0, 80, 160].map(|x| Footprint::Disc {
        center: Point { x, z: -125 },
        radius: 9,
    });
    for zone in [Zone::Meadow, Zone::Fen, Zone::Frost, Zone::Gorge] {
        let (mut scene, _, meshes) = render(zone, &discs, Point::COMPACT, &[]);
        let mut trees = scene.query::<(&Cover, &Mesh3d)>();
        let mut shapes = std::collections::BTreeSet::new();
        for (_, handle) in trees.iter(&scene) {
            let mesh = meshes.get(handle.id()).unwrap();
            let Some(Float32x3(vertices)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
                panic!("missing tree geometry");
            };
            let mut min = Vec3::splat(f32::INFINITY);
            let mut max = -min;
            for &point in vertices {
                let p = Vec3::from(point);
                min = min.min(p);
                max = max.max(p);
            }
            assert!(
                min.y <= 0.0 && max.y > 2.,
                "{zone:?} tree detached or undersized"
            );
            let span = max - min;
            // Quotients discard scale so identical trees resized at random
            // cannot pass as different growth habits.
            shapes.insert((
                (span.x / span.y * 20.).round() as i32,
                (span.z / span.y * 20.).round() as i32,
            ));
            let Some(bevy::mesh::VertexAttributeValues::Float32x4(colors)) =
                mesh.attribute(Mesh::ATTRIBUTE_COLOR)
            else {
                panic!("missing wind data");
            };
            assert!(colors.iter().any(|c| c[3] > 0.05));
            assert!(colors.iter().all(|c| (0.0..=0.25).contains(&c[3])));
        }
        assert!(shapes.len() >= 3, "{zone:?}: {shapes:?}");
    }
}

#[test]
fn mill_and_hoist_turn_about_fixed_axles_and_pause_for_reduced_motion() {
    let mut app = App::new();
    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_millis(100));
    app.insert_resource(time)
        .init_resource::<MotionSettings>()
        .add_systems(Update, blades);
    let pivot = Vec3::new(0., 3., 1.);
    let wheels = [-0.57, 0.45].map(|speed| {
        app.world_mut()
            .spawn((Wheel(speed), Transform::from_translation(pivot)))
            .id()
    });
    let poses = |app: &App| wheels.map(|id| *app.world().get::<Transform>(id).unwrap());
    app.update();
    let turned = poses(&app);
    assert!(turned[0].rotation.z < 0.);
    assert!(turned[1].rotation.z > 0.);
    assert!(turned.iter().all(|p| p.translation == pivot));
    app.world_mut().resource_mut::<MotionSettings>().reduced = true;
    app.update();
    assert_eq!(poses(&app), turned);
}
