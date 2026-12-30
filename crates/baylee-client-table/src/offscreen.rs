//! A client without a window that draws into a picture, for tests that compare
//! two ways of drawing the same thing. They need a graphics card.

use bevy::app::PluginsState;
use bevy::camera::RenderTarget;
use bevy::prelude::*;
use bevy::render::RenderPlugin;
use bevy::render::gpu_readback::{Readback, ReadbackComplete};
use bevy::render::render_resource::{TextureFormat, TextureUsages};
use bevy::render::renderer::RenderAdapterInfo;
use bevy::window::ExitCondition;
use bevy::winit::WinitPlugin;

/// The last picture read back.
#[derive(Resource, Default)]
struct Seen(Vec<u8>);

/// A client with Bevy's plugins and `more`, up to its first frame. It says
/// which graphics card it draws with.
pub(crate) fn client(more: impl Plugin) -> App {
    client_that(more, true)
}

/// The same; whether it `waits` for each drawing pipeline, or compiles them
/// beside its frames as a client that is played with does.
pub(crate) fn client_that(more: impl Plugin, waits: bool) -> App {
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: None,
                exit_condition: ExitCondition::DontExit,
                ..default()
            })
            .set(RenderPlugin {
                synchronous_pipeline_compilation: waits,
                ..default()
            })
            .disable::<WinitPlugin>()
            .disable::<bevy::log::LogPlugin>(),
    )
    .add_plugins(more)
    .insert_resource(ClearColor(Color::srgb(0.1, 0.2, 0.3)))
    .init_resource::<Seen>();
    while app.plugins_state() == PluginsState::Adding {
        std::thread::yield_now();
    }
    app.finish();
    app.cleanup();
    let chip = app.world().resource::<RenderAdapterInfo>();
    println!("{} ({:?}), {}", chip.name, chip.backend, chip.driver_info);
    println!("transient saves: {:?}", chip.transient_saves_memory);
    app
}

/// What a camera draws into to be seen by [`picture`].
pub(crate) fn canvas(app: &mut App, size: UVec2) -> RenderTarget {
    let mut canvas = Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None);
    canvas.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let world = app.world_mut();
    let canvas = world.resource_mut::<Assets<Image>>().add(canvas);
    world.spawn(Readback::texture(canvas.clone())).observe(
        |read: On<ReadbackComplete>, mut seen: ResMut<Seen>| seen.0.clone_from(&read.data),
    );
    RenderTarget::Image(canvas.into())
}

/// The picture some frames later: four bytes a pixel, row by row.
pub(crate) fn picture(app: &mut App) -> Vec<u8> {
    for _ in 0..29 {
        app.update();
    }
    frame(app)
}

/// The last picture read back, one frame later.
pub(crate) fn frame(app: &mut App) -> Vec<u8> {
    app.update();
    app.world().resource::<Seen>().0.clone()
}

/// The largest and the mean difference of two pictures, in steps of 255.
pub(crate) fn apart(a: &[u8], b: &[u8]) -> (u8, f32) {
    assert_eq!(a.len(), b.len());
    let all = a.iter().zip(b).map(|(a, b)| a.abs_diff(*b));
    let sum: u32 = all.clone().map(u32::from).sum();
    (all.max().unwrap_or(0), sum as f32 / a.len() as f32)
}
