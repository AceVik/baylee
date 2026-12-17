//! Render the shipped landscapes through the Adventure camera and shaders.
//! No OS windows, monitor, audio, login or network.

use super::{Event, Point, Uuid, WorldCamera, WorldClient, WorldScenePlugin, Zone, snapshot};
use bevy::{
    app::PluginsState,
    camera::{RenderTarget, ShadowLodOrigin},
    prelude::*,
    render::{
        RenderPlugin,
        pipelined_rendering::PipelinedRenderingPlugin,
        render_resource::{TextureFormat, TextureUsages},
        view::screenshot::{Screenshot, ScreenshotCaptured},
    },
    window::ExitCondition,
    winit::WinitPlugin,
};
use std::path::Path;

#[test]
#[ignore = "renders the shipped highlands on the local GPU"]
fn capture_highland_landscapes() {
    let output = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/world-preview")
        .join(format!("landscapes-{}", Uuid::now_v7()));
    std::fs::create_dir_all(&output).unwrap();
    println!(
        "Landscape captures in {}",
        output.canonicalize().unwrap().display()
    );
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
            .disable::<PipelinedRenderingPlugin>(),
    )
    .add_plugins(WorldScenePlugin)
    .init_resource::<WorldClient>();
    while app.plugins_state() == PluginsState::Adding {
        bevy::tasks::tick_global_task_pools_on_main_thread();
    }
    app.finish();
    app.cleanup();
    let mut image = Image::new_target_texture(1280, 720, TextureFormat::Rgba8UnormSrgb, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let target = app.world_mut().resource_mut::<Assets<Image>>().add(image);
    app.add_systems(Update, {
        let target = target.clone();
        (move |mut commands: Commands,
               mut stage: ResMut<crate::Stage>,
               mut views: Query<(Entity, &mut RenderTarget), Added<WorldCamera>>| {
            for (id, mut view) in &mut views {
                commands.entity(id).insert(ShadowLodOrigin);
                *view = RenderTarget::Image(target.clone().into());
                stage.requested_zoom = 22.;
                stage.zoom = stage.requested_zoom;
            }
        })
        .after(crate::mount)
    });
    let world = super::Content::builtin().unwrap();
    for (zone, x, z) in [
        (Zone::Frost, -27, 370),
        (Zone::Gorge, -337, -26),
        (Zone::Bloom, 0, -105),
        (Zone::Summit, 68, 112),
        (Zone::Forest, 0, -348),
        (Zone::Meadow, -94, 10),
        (Zone::Fen, 87, 0),
        (Zone::Ridge, 45, 0),
    ] {
        let mut view = snapshot(zone);
        view.me.at = Point { x, z };
        assert!(world.zone(zone).traversable(view.me.at, view.me.at));
        app.world_mut()
            .resource_mut::<WorldClient>()
            .apply(Event::View(Box::new(view)));
        for _ in 0..16 {
            app.update();
        }
        let path = output.join(format!("{zone:?}.png"));
        let file = path.clone();
        app.world_mut()
            .spawn(Screenshot::image(target.clone()))
            .observe(move |event: On<ScreenshotCaptured>| {
                let frame = event.image.clone().try_into_dynamic().unwrap().to_rgb8();
                assert_eq!(frame.dimensions(), (1280, 720));
                assert!(
                    frame.pixels().any(|pixel| *pixel != frame[(0, 0)]),
                    "{zone:?} is blank"
                );
                frame.save(&file).unwrap();
            });
        for _ in 0..90 {
            app.update();
            if path.exists() {
                break;
            }
        }
        assert!(path.exists(), "no GPU readback in {zone:?}");
    }
}
