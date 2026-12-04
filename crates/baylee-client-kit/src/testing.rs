//! What the kit's tests build an app with: a laid-out UI, picking, and the
//! shipped faces from the client's `assets/fonts`.

use bevy::prelude::*;

use crate::fonts::UiFonts;

/// A headless app that lays out UI and resolves picking, and the fonts the
/// kit's controls measure their words in.
pub(crate) fn layout_app() -> (App, UiFonts) {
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
        // Asked for by `UiPlugin`'s focus and picking systems.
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
