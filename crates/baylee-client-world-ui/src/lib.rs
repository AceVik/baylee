//! Adventure in the existing game window. Creation choices and open panels
//! are local drafts. Inventory, parties and progress only come from the realm.

#![forbid(unsafe_code)]
// Bevy's scheduled function parameters belong to Bevy.
#![allow(clippy::needless_pass_by_value)]

mod chat;
mod creator;
mod hud;
mod icons;
mod input;
mod line;
mod map;
mod menu;
mod projection;
mod rpg;
mod shell;
#[cfg(test)]
mod tests;
mod trim;

pub use chat::links::AdventureCardLink;

use baylee_client_table::shellkit::focus;
use baylee_world_client_core::WorldUiSet;
use bevy::prelude::*;

/// Toggle the same setting as the music control in the lobby.
#[derive(Message, Clone, Copy)]
pub struct ToggleMusic;

/// Open the host's existing feedback sheet, with its normal consent choices.
#[derive(Message, Clone, Copy)]
pub struct RequestReport;

/// Render the Advent calendar's relief using the host's shared material.
#[derive(Component)]
pub struct AdventureCoin;

/// Decorative, resolution-independent trim around the field controls.
#[derive(Component)]
pub struct AdventureFrame;

/// World-only head-up display, character creation and interactions.
pub struct WorldUiPlugin;

impl Plugin for WorldUiPlugin {
    fn build(&self, app: &mut App) {
        focus::register(app, &[&input::ORDER]);
        trim::install(app);
        app.init_resource::<baylee_client_table::outside::OuterKeys>()
            .init_resource::<input::Draft>()
            .init_resource::<icons::ItemArt>()
            .add_plugins(hud::inventory::BagPlugin)
            .add_plugins((chat::WorldChatPlugin, map::MapPlugin, creator::NamePlugin))
            .add_observer(hud::social::secondary)
            .add_message::<ToggleMusic>()
            .add_message::<RequestReport>()
            .add_systems(
                PostUpdate,
                hud::growth::tooltip::populate
                    .before(bevy::ui::UiSystems::Prepare)
                    .before(bevy::ui::UiSystems::Content)
                    .before(bevy::ui::UiSystems::Layout)
                    .before(bevy::ui::UiSystems::Stack),
            )
            .add_systems(
                Update,
                (
                    creator::adjust,
                    menu::adjust,
                    input::handle,
                    shell::draw,
                    shell::windows::position,
                    shell::motion::animate,
                    hud::growth::navigate,
                    hud::party::countdown,
                    menu::graphics,
                )
                    .chain()
                    .after(focus::FocusSystems)
                    .in_set(WorldUiSet),
            );
    }
}
