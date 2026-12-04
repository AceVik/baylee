//! What the lobby's header tests and the screens crate's tests share: the
//! shipped fonts in a headless layout app, a handle and a node's rectangle.

use crate::hud::UiFonts;
use bevy::prelude::*;

/// A signed-in handle the header tests wear.
pub const HANDLE: &str = "QaMica#0001";

///
/// # Panics
///
/// Panics if a shipped font file cannot be read.
pub fn layout_app() -> (App, UiFonts) {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        bevy::asset::AssetPlugin::default(),
        bevy::text::TextPlugin,
        bevy::ui::UiPlugin,
        bevy::window::WindowPlugin {
            primary_window: None,
            ..default()
        },
        bevy::input::InputPlugin,
        bevy::picking::DefaultPickingPlugins,
    ));
    app.init_asset::<Image>()
        .init_asset::<bevy::image::TextureAtlasLayout>();
    let mut store = app.world_mut().resource_mut::<Assets<Font>>();
    let mut load = |file: &str| {
        let path = format!(
            "{}/../baylee-client/assets/fonts/{file}",
            env!("CARGO_MANIFEST_DIR")
        );
        store.add(Font::from_bytes(std::fs::read(path).expect(file)))
    };
    let fonts = UiFonts {
        text: load("AlegreyaSans-Regular.ttf"),
        medium: load("AlegreyaSans-Medium.ttf"),
        bold: load("AlegreyaSans-Bold.ttf"),
        icons: load("fa-solid-900.ttf"),
        ..default()
    };
    (app, fonts)
}

///
/// # Panics
///
/// Panics if `entity` has not been laid out or has no UI transform.
pub fn bounds(world: &World, entity: Entity) -> Rect {
    let computed = world.get::<ComputedNode>(entity).expect("laid out");
    let (_, _, centre) = world
        .get::<UiGlobalTransform>(entity)
        .expect("UI transform")
        .to_scale_angle_translation();
    Rect::from_center_size(centre, computed.size())
}
