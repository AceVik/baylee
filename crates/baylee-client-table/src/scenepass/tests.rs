//! The comparison needs a graphics card and does not run in CI. Run it by hand
//! on every kind of chip at hand after a change here and with a new Bevy:
//! `cargo test -p baylee-client-table --lib scenepass -- --include-ignored`.
//!
//! Last results, 29.12.2026, our pass against Bevy's, both byte for byte the
//! same:
//!
//! - NVIDIA `GeForce` RTX 4070 Ti, Vulkan, driver 595.112.07, transient targets
//!   save nothing: without smoothing and with four samples.
//! - Apple M1 Max, Metal, transient targets save memory: the same two.
//! - Pixel 6 Pro, Mali-G78, Vulkan, driver
//!   `v1.r54p3-01eac0.8acd90adf601ed5e7c6df1066c9b17c1`: a client's table with
//!   its clocks stopped, through the harness (`/pause`, `/scene`), ours,
//!   Bevy's and ours again. The table drew without smoothing at that moment.

use super::*;
use crate::offscreen::{self, apart};
use wgpu::{AdapterInfo, Backend, DeviceType};

const SIZE: UVec2 = UVec2::new(256, 128);

#[test]
fn a_smaller_scene_keeps_the_windows_shape() {
    let phone = UVec2::new(3120, 1440);
    assert_eq!(scene_size(phone, 1.0), phone);
    assert_eq!(scene_size(phone, 0.5), UVec2::new(1560, 720));
    assert_eq!(scene_size(UVec2::new(3, 1), 0.1), UVec2::ONE);
    assert_eq!(scene_size(UVec2::ZERO, 1.0), UVec2::ZERO);
}

#[test]
fn our_pass_is_for_chips_that_gain_by_it_and_for_a_smaller_scene() {
    let auto = ScenePass::default();
    assert!(auto.ours(Some(true)));
    assert!(!auto.ours(Some(false)) && !auto.ours(None));
    let small = ScenePass { scale: 0.5, ..auto };
    assert!(small.ours(None));
    let bevys = ScenePass {
        own: Some(false),
        ..auto
    };
    assert!(!bevys.ours(Some(true)));
}

/// The camera's schedule and scene size after a frame, for a driver that says
/// this of transient targets.
fn chosen(app: &mut App) -> (bool, Option<SceneScale>) {
    app.update();
    let mut cameras = app
        .world_mut()
        .query::<(&CameraRenderGraph, Option<&SceneScale>)>();
    let (graph, scale) = cameras.single(app.world()).unwrap();
    assert!(graph.0 == TableScene.intern() || graph.0 == Core3d.intern());
    (graph.0 == TableScene.intern(), scale.copied())
}

/// The choice itself, on every machine: Bevy's schedule until a driver says
/// that ours saves memory or the scene is to be smaller, and back again.
#[test]
fn the_camera_falls_back_to_bevys_schedule() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<ScenePass>()
        .add_systems(PostUpdate, choose_the_pass);
    app.world_mut().spawn((
        crate::table::TableCamera,
        Camera3d::default(),
        CameraRenderGraph::new(Core3d),
    ));
    assert_eq!(chosen(&mut app), (false, None), "no driver known");

    let smaller = ScenePass {
        own: None,
        scale: 0.6,
    };
    app.insert_resource(smaller);
    assert_eq!(chosen(&mut app), (true, Some(SceneScale(0.6))));
    app.insert_resource(ScenePass::default());
    assert_eq!(chosen(&mut app), (false, None), "and back");

    for (saves, ours) in [(Some(true), true), (Some(false), false), (None, false)] {
        let mut info = AdapterInfo::new(DeviceType::Other, Backend::Noop);
        info.transient_saves_memory = saves;
        app.insert_resource(RenderAdapterInfo::new(info));
        app.insert_resource(ScenePass::default());
        let scale = ours.then_some(SceneScale(1.0));
        assert_eq!(chosen(&mut app), (ours, scale), "{saves:?}");
    }
}

/// Something opaque, something cut out, something seen through and a corner
/// of interface, on a camera that draws into a picture.
fn stage(app: &mut App, samples: Msaa) {
    let target = offscreen::canvas(app, SIZE);
    let world = app.world_mut();
    let camera = world
        .spawn((
            crate::table::TableCamera,
            Camera3d::default(),
            target,
            samples,
            Transform::from_xyz(0.3, 0.2, 6.0).looking_at(Vec3::ZERO, Vec3::Y),
        ))
        .id();
    let card = world
        .resource_mut::<Assets<Mesh>>()
        .add(Rectangle::new(2.0, 1.6));
    for (at, colour, mode) in [
        (0.0, Color::srgb(0.8, 0.3, 0.1), AlphaMode::Opaque),
        (0.5, Color::srgb(0.1, 0.6, 0.3), AlphaMode::Mask(0.5)),
        (1.0, Color::srgba(0.2, 0.3, 0.9, 0.5), AlphaMode::Blend),
    ] {
        let paint = world
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial {
                base_color: colour,
                alpha_mode: mode,
                unlit: true,
                ..default()
            });
        world.spawn((
            Mesh3d(card.clone()),
            MeshMaterial3d(paint),
            Transform::from_xyz(at - 0.5, at * 0.4, at).with_rotation(Quat::from_rotation_z(at)),
        ));
    }
    world.spawn((
        bevy::ui::UiTargetCamera(camera),
        Node {
            width: px(60),
            height: px(30),
            ..default()
        },
        BackgroundColor(Color::srgba(0.9, 0.9, 0.2, 0.7)),
    ));
}

fn client(samples: Msaa) -> App {
    let mut app = offscreen::client(ScenePassPlugin);
    stage(&mut app, samples);
    app
}

fn picture(app: &mut App, pass: ScenePass) -> Vec<u8> {
    app.insert_resource(pass);
    offscreen::picture(app)
}

/// One pass draws what Bevy's two do, with and without samples, and changing
/// between the two while the client runs leaves nothing behind.
#[test]
#[ignore = "needs a graphics card"]
fn one_pass_draws_the_picture_of_two() {
    for samples in [Msaa::Off, Msaa::Sample4] {
        let mut app = client(samples);
        let bevys = ScenePass {
            own: Some(false),
            scale: 1.0,
        };
        let two = picture(&mut app, bevys);
        assert_eq!(two.len(), (SIZE.x * SIZE.y * 4) as usize);
        assert!(two.chunks(4).any(|pixel| pixel != &two[two.len() - 4..]));
        let ours = ScenePass {
            own: Some(true),
            scale: 1.0,
        };
        let one = picture(&mut app, ours);
        assert_eq!(apart(&two, &one), (0, 0.0), "{samples:?}");
        let graph = app
            .world_mut()
            .query::<&CameraRenderGraph>()
            .single(app.world());
        assert_eq!(graph.unwrap().0, TableScene.intern(), "Bevy drew it");

        let small = ScenePass {
            own: None,
            scale: 0.5,
        };
        let small = picture(&mut app, small);
        let (_, mean) = apart(&two, &small);
        assert!(mean > 0.0 && mean < 3.0, "{samples:?}: {mean}");
        // The interface is drawn at full size: its corner is the same.
        let row = |picture: &[u8]| picture[..50 * 4].to_vec();
        assert!(apart(&row(&two), &row(&small)).0 <= 1);

        assert_eq!(apart(&two, &picture(&mut app, bevys)), (0, 0.0));
    }
}
