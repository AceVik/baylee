//! The headless layout app the face tests share with the screens crate's tests.

use crate::face::show_scrollbars;
use crate::hud::UiFonts;
use bevy::prelude::*;

/// An app that lays the interface out as the client does, with the
/// shipped fonts in it: bevy's own layout, headless, and the scrollbars
/// shown or hidden by what it measured.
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
        // Asked for by `UiPlugin`'s focus and picking systems, which a
        // measurement never uses.
        bevy::input::InputPlugin,
        bevy::picking::DefaultPickingPlugins,
    ));
    app.init_asset::<Image>()
        .init_asset::<bevy::image::TextureAtlasLayout>()
        .add_systems(
            PostUpdate,
            show_scrollbars.after(bevy::ui::UiSystems::Layout),
        );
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
        italic: load("AlegreyaSans-Italic.ttf"),
        medium_italic: load("AlegreyaSans-MediumItalic.ttf"),
        serif: load("Faustina.ttf"),
        serif_italic: load("Faustina-Italic.ttf"),
        icons: load("fa-solid-900.ttf"),
        mana: load("mana.ttf"),
        signs: load("BayleeSigns.ttf"),
    };
    (app, fonts)
}

/// Lets an app that only measures fall back to the faces this language needs,
/// as the client does: the scripts the interface's own faces do not have.
///
/// # Panics
///
/// Panics if a shipped font file cannot be read.
pub fn speak(app: &mut App, lang: baylee_client_core::Lang) {
    crate::hud::scripts::speak(app, lang);
}
