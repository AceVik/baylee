//! What the player saw of the piles when they last looked at them
//! ([`baylee_client_core::browser::seen`]).

use bevy::prelude::*;

/// It outlives the dialog, and goes with the game.
#[derive(Resource, Default)]
pub struct PilesSeen(pub baylee_client_core::browser::seen::Seen);

/// Writes a pile down as it lies when the dialog leaves it. After the dialog
/// was drawn, so that what it draws is still told from what was seen before.
pub fn remember_the_piles(duel: Res<crate::Duel>, mut seen: ResMut<PilesSeen>) {
    let Some(view) = &duel.view else {
        if seen.0 != baylee_client_core::browser::seen::Seen::default() {
            seen.0 = baylee_client_core::browser::seen::Seen::default();
        }
        return;
    };
    if duel.is_changed() {
        seen.0.follow(&duel.browser, view);
    }
}
