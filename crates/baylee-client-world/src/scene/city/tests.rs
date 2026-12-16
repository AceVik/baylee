use super::*;
use baylee_world_engine::World as Content;
use baylee_world_protocol::Point;
use bevy::mesh::VertexAttributeValues::Float32x3;

#[test]
fn three_timber_walkways_cross_exactly_the_navigable_water() {
    let pack = Content::builtin().unwrap();
    let docks = pack.zone(Zone::Harbor);
    for x in -240_i16..=240 {
        for z in [40, 51, 129, 159, 160, 197, 240] {
            let wet = docks.obstacles.iter().any(|&item| match item {
                Footprint::Rect { min, max } => {
                    (min.x..=max.x).contains(&x) && (min.z..=max.z).contains(&z)
                }
                Footprint::Disc { .. } => false,
            });
            let has_deck = z < 160
                && basin::BERTHS
                    .iter()
                    .any(|axis| (x - (axis * 10.) as i16).abs() < 20);
            assert_ne!(wet, has_deck, "{x},{z}");
        }
    }
}

fn scene(zone: Zone, obstacles: &[Footprint]) -> (World, Entity, Assets<Mesh>, u32) {
    let mut city = World::new();
    // Bevy owns a resource entity for DefaultQueryFilters; count only live
    // entities since the allocator keeps empty slots after a despawn.
    let baseline = city.entities().count_spawned();
    let root = city.spawn_empty().id();
    let mut meshes = Assets::default();
    let mut materials = Assets::default();
    {
        let mut commands = city.commands();
        let mut draw = Painter::new(&mut commands, root, &mut meshes, &mut materials);
        paint(&mut draw, zone, obstacles);
    }
    city.flush();
    (city, root, meshes, baseline)
}

#[test]
fn every_facade_tracks_its_authored_footprint_and_the_district_retires_as_one() {
    let pack = Content::builtin().unwrap();
    for (zone, houses) in [(Zone::Capital, 16), (Zone::Harbor, 8)] {
        let obstacles = &pack.zone(zone).obstacles;
        let (mut district, root, meshes, baseline) = scene(zone, obstacles);
        let mut lots = district.query::<(&Transform, &dungeon::Wall, &Cover)>();
        for obstacle in obstacles {
            if let &Footprint::Rect { min, max } = obstacle
                && (min.z < 40 || zone == Zone::Capital)
            {
                let centre = crate::ground(min).midpoint(crate::ground(max));
                assert!(
                    lots.iter(&district).any(|(pose, _, cover)| {
                        pose.translation.distance(centre) < 1e-4 && cover.height > 2.5
                    }),
                    "{zone:?} missing lot at {centre:?}"
                );
            }
        }
        let mut detail = district.query::<(&lod::Detail, &Cover, &dungeon::Wall)>();
        assert_eq!(detail.iter(&district).count(), houses);
        let mut n = 0;
        for (_, mesh) in meshes.iter() {
            n += mesh.count_vertices();
            for key in [Mesh::ATTRIBUTE_POSITION, Mesh::ATTRIBUTE_NORMAL] {
                let Some(Float32x3(data)) = mesh.attribute(key) else {
                    panic!("missing geometry")
                };
                assert_eq!(data.len(), mesh.count_vertices());
                assert!(data.iter().flatten().all(|v| v.is_finite()));
            }
        }
        assert!(n < 780_000, "{zone:?} used {n} vertices");
        assert!(district.entities().count_spawned() < 190);
        district.despawn(root);
        assert_eq!(district.entities().count_spawned(), baseline);
    }
}

#[test]
fn a_moved_small_plot_keeps_a_private_cover_at_the_new_address() {
    let obstacle = Footprint::Rect {
        min: Point { x: 40, z: -120 },
        max: Point { x: 66, z: -100 },
    };
    let (mut city, _, _, _) = scene(Zone::Capital, &[obstacle]);
    let centre = Vec3::new(5.3, 0., -11.);
    let mut stalls = city.query::<(&Cover, &Transform)>();
    assert!(stalls.iter(&city).any(|(cover, pose)| {
        (cover.radius - 1.3).abs() < 1e-4 && pose.translation.distance(centre) < 1e-4
    }));
}
