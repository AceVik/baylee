//! Dice on the table: the shapes, materials and throws of `baylee-dice`,
//! drawn in the duel's scene.

mod caption;
mod cast;
pub(crate) mod flight;
mod floor;
pub(crate) mod kit;
mod opening;
mod ring;
mod show;
mod spot;
pub(crate) mod stage;
#[cfg(test)]
mod tests;

use bevy::prelude::*;
pub(crate) use opening::Chance;
pub use show::Show;

use crate::{DuelPhase, DuelSet, table};

pub(super) fn install(app: &mut App) {
    #[cfg(feature = "dev-control")]
    app.add_systems(
        Last,
        crate::planeworld::Glass::finish_step.run_if(resource_exists::<crate::Duel>),
    );
    app.add_plugins(baylee_dice::render::DicePlugin)
        .add_systems(Startup, kit::lay_out)
        .add_systems(
            Update,
            kit::bake
                .run_if(not(in_state(DuelPhase::Closed)).and_then(resource_exists::<kit::Kit>)),
        )
        .init_resource::<show::Show>()
        .add_systems(OnEnter(DuelPhase::Playing), show::tidy)
        .add_systems(OnExit(DuelPhase::Playing), show::tidy)
        .add_systems(
            Update,
            (
                (show::fetch, opening::first),
                show::start,
                show::make_way,
                show::roll,
                show::stand,
                flight::settle,
            )
                // A die spawned this frame is placed in the next: no need to
                // stop the schedule for it.
                .chain_ignore_deferred()
                .in_set(DuelSet::Present)
                .after(table::apply_camera_rig)
                .after(table::sync_scene)
                .after(crate::hud::place_seat_bars)
                .run_if(show::on),
        )
        // Behind the cover too: the hub is bare by the time it lifts.
        .add_systems(
            Update,
            crate::hud::seatbar::attached::bring_the_turn_number
                .in_set(DuelSet::Present)
                .after(crate::hud::place_seat_bars)
                .run_if(resource_exists::<crate::Duel>),
        );
}
