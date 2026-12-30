//! Dice on the table: the shapes, materials and throws of `baylee-dice`,
//! drawn in the duel's scene.

pub(crate) mod flight;
pub(crate) mod kit;
pub(crate) mod stage;

use bevy::prelude::*;

use crate::DuelPhase;

pub(super) fn install(app: &mut App) {
    app.add_plugins(baylee_dice::render::DicePlugin)
        .add_systems(Startup, kit::lay_out)
        .add_systems(
            Update,
            kit::bake
                .run_if(not(in_state(DuelPhase::Closed)).and_then(resource_exists::<kit::Kit>)),
        );
}
