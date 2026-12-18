use super::*;
use baylee_world_protocol::ReturnPortal;
use bevy::mesh::VertexAttributeValues::Float32x3;

#[test]
fn weather_reaches_each_outer_quadrant_with_one_bounded_sprite_batch() {
    for zone in Zone::ALL {
        let batch = airborne(zone, zone.radius());
        assert!(batch.positions.len() < usize::from(u16::MAX));
        assert_eq!(batch.tones.len(), batch.positions.len());
        assert!(
            batch
                .indices
                .iter()
                .all(|&i| usize::from(i) < batch.positions.len())
        );
        let snow = batch
            .tones
            .iter()
            .any(|rgba| (0.1..0.16).contains(&rgba[3]));
        assert_eq!(snow, zone == Zone::Frost);
        if zone.is_wilderness() {
            for dx in [-1., 1.] {
                for dz in [-1., 1.] {
                    assert!(
                        batch
                            .positions
                            .iter()
                            .any(|p| p[0] * dx > 34. && p[2] * dz > 34.)
                    );
                }
            }
        }
    }
}

#[test]
fn each_aperture_faces_the_camera_with_one_bounded_batch_of_sparks() {
    for gold in [true, false] {
        let mesh = opening(gold);
        let Some(Float32x3(points)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
            panic!("gateway position data");
        };
        let normal = |start| {
            let [a, b, c] = [start, start + 1, start + 2].map(|i: usize| Vec3::from(points[i]));
            (b - a).cross(c - a).normalize()
        };
        assert!(normal(0).z > 0.98 && normal(4).y > 0.99);
        let quads = points[8..].as_chunks::<4>().0;
        assert!((64..128).contains(&quads.len()));
        for quad in quads {
            // GPU expansion needs identical anchors on all four corners.
            assert!(quad.iter().all(|p| Vec3::from(*p) == Vec3::from(quad[0])));
        }
        assert!(mesh.indices().unwrap().iter().all(|i| i < points.len()));
    }
}

#[test]
fn gateway_and_weather_vertex_and_fragment_passes_validate() {
    let prelude = "
    struct Vertex {
        @builtin(instance_index) instance_index: u32,
        @location(0) position: vec3<f32>,
        @location(2) uv: vec2<f32>,
        @location(5) color: vec4<f32>,
    }
    struct Globals { time: f32 }
    struct View { world_from_view: mat4x4<f32>, clip_from_world: mat4x4<f32> }
    @group(0) @binding(0) var<uniform> view: View;
    @group(0) @binding(11) var<uniform> globals: Globals;
    fn decompress_vertex(v: Vertex, idx: u32) -> Vertex { return v; }
    fn get_world_from_local(idx: u32) -> mat4x4<f32> { return mat4x4<f32>(); }
    ";
    let (_, body) = include_str!("../magic.wesl").split_once(';').unwrap();
    let source = format!(
        "{prelude}{}",
        body.replace("constants::MATERIAL_BIND_GROUP", "3")
    );
    let module = naga::front::wgsl::parse_str(&source)
        .unwrap_or_else(|e| panic!("{}", e.emit_to_string(&source)));
    naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    )
    .validate(&module)
    .unwrap_or_else(|e| panic!("{}", e.emit_to_string(&source)));
}

#[test]
fn private_return_replaces_one_opening_in_place_and_honours_reduced_motion() {
    let mut app = App::new();
    let mut snapshot = crate::tests::snapshot(Zone::Town);
    let destination = snapshot.waypoint();
    snapshot.me.portal = Some(ReturnPortal {
        origin: Zone::Forest,
        at: Point { x: 0, z: 190 },
        town: destination,
    });
    let root = app.world_mut().spawn_empty().id();
    app.init_resource::<Time>()
        .init_resource::<MotionSettings>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<Light>>()
        .insert_resource(Stage {
            root: Some(root),
            view: View::Explore(Zone::Town, snapshot.exit),
            ..default()
        })
        .insert_resource(WorldClient {
            view: Some(Box::new(snapshot)),
            ..default()
        })
        .add_systems(Update, (arrival, illuminate).chain());
    app.update();
    app.update();
    let world = app.world_mut();
    let (base, at) = world
        .query_filtered::<(Entity, &Transform), With<Waypoint>>()
        .single(world)
        .unwrap();
    assert_eq!(at.translation, crate::ground(destination));
    world.get_mut::<Cover>(base).unwrap().transparent = true;
    world.resource_mut::<MotionSettings>().reduced = true;
    app.update();
    let world = app.world_mut();
    let lights = world.resource::<Assets<Light>>();
    assert_eq!(lights.len(), 1);
    let (_, glow) = lights.iter().next().unwrap();
    assert_eq!(glow.clock.xy(), Vec2::new(0., 0.11));
    assert!(glow.clock.w > 0.5);
    world
        .resource_mut::<WorldClient>()
        .view
        .as_mut()
        .unwrap()
        .me
        .portal = None;
    app.update();
    let world = app.world_mut();
    let (portal, at) = world
        .query::<(&Waypoint, &Transform)>()
        .single(world)
        .unwrap();
    assert!(!portal.gold);
    assert_eq!(at.translation, crate::ground(destination));
    assert!(world.query::<&PointLight>().single(world).is_ok());
    assert!(!world.query::<&Glow>().single(world).unwrap().gold);
    world.resource_mut::<WorldClient>().view = None;
    app.update();
    let world = app.world_mut();
    assert!(world.query::<&Waypoint>().iter(world).next().is_none());
    assert!(world.query::<&PointLight>().iter(world).next().is_none());
    assert!(world.query::<&Glow>().iter(world).next().is_none());
}
