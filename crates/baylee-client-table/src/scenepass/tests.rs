use super::*;
use bevy::app::PluginsState;
use bevy::camera::RenderTarget;
use bevy::render::RenderPlugin;
use bevy::render::gpu_readback::{Readback, ReadbackComplete};
use bevy::window::ExitCondition;
use bevy::winit::WinitPlugin;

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

/// The last picture read back.
#[derive(Resource, Default)]
struct Seen(Vec<u8>);

/// Something opaque, something cut out, something seen through and a corner
/// of interface, on a camera that draws into a picture.
fn stage(app: &mut App, samples: Msaa) {
    let world = app.world_mut();
    let mut picture =
        Image::new_target_texture(SIZE.x, SIZE.y, TextureFormat::Rgba8UnormSrgb, None);
    picture.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let picture = world.resource_mut::<Assets<Image>>().add(picture);
    world.spawn(Readback::texture(picture.clone())).observe(
        |read: On<ReadbackComplete>, mut seen: ResMut<Seen>| seen.0.clone_from(&read.data),
    );
    let camera = world
        .spawn((
            crate::table::TableCamera,
            Camera3d::default(),
            RenderTarget::Image(picture.into()),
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
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: None,
                exit_condition: ExitCondition::DontExit,
                ..default()
            })
            .set(RenderPlugin {
                synchronous_pipeline_compilation: true,
                ..default()
            })
            .disable::<WinitPlugin>()
            .disable::<bevy::log::LogPlugin>(),
    )
    .add_plugins(ScenePassPlugin)
    .insert_resource(ClearColor(Color::srgb(0.1, 0.2, 0.3)))
    .init_resource::<Seen>();
    while app.plugins_state() == PluginsState::Adding {
        std::thread::yield_now();
    }
    app.finish();
    app.cleanup();
    stage(&mut app, samples);
    app
}

fn picture(app: &mut App, pass: ScenePass) -> Vec<u8> {
    app.insert_resource(pass);
    for _ in 0..30 {
        app.update();
    }
    app.world().resource::<Seen>().0.clone()
}

/// The largest and the mean difference of two pictures, in steps of 255.
fn apart(a: &[u8], b: &[u8]) -> (u8, f32) {
    assert_eq!(a.len(), b.len());
    let all = a.iter().zip(b).map(|(a, b)| a.abs_diff(*b));
    let sum: u32 = all.clone().map(u32::from).sum();
    (all.max().unwrap_or(0), sum as f32 / a.len() as f32)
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
