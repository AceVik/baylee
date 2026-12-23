//! What a press on a painted thing sounds like. Hovering is silent, and what
//! leads from page to page sounds as everywhere (`music::navigation`).

use super::places::On;
use crate::lobby::{Hub, LobbyState, Press};
use crate::shellkit::focus::Activated;
use baylee_client_core::lobby::home::View;
use bevy::prelude::*;

/// Each thing opens with a sound of its own, and one that cannot be entered
/// now refuses.
pub(super) fn press(
    mut activated: MessageReader<Activated>,
    things: Query<(&On, Has<Press>)>,
    mut effects: crate::sound::Effects,
) {
    // One press a frame is one sound.
    let pressed = activated
        .read()
        .filter_map(|press| things.get(press.entity).ok())
        .last();
    match pressed {
        Some((on, true)) => effects.open(on.0),
        Some((_, false)) => effects.refuse(),
        None => {}
    }
}

/// Whether the page in front was opened by a thing that lay on this table:
/// its press has sounded already.
pub(crate) fn opened_from(view: View, state: &LobbyState) -> bool {
    match view {
        View::Home => {
            state.book.open
                || !matches!(
                    state.hub,
                    Hub::Play | Hub::Decks | Hub::Replays | Hub::Gateways
                )
        }
        View::Close => {
            state.draft.visible(state) || state.play.page == crate::lobby::play::StepPage::House
        }
        View::Book => false,
    }
}
