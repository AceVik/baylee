//! What a press on a painted thing sounds like. Hovering is silent, and what
//! leads from page to page sounds as everywhere (`music::navigation`).

use super::light::Heat;
use super::places::On;
use crate::lobby::{Hub, LobbyState, Press};
use crate::shellkit::focus::{Activated, Stop};
use baylee_client_core::lobby::home::{Thing, View};
use bevy::prelude::*;

/// What a press sounds like: the thing's own sound, or that it cannot be
/// entered now.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Sounds {
    Opens(Thing),
    Refuses,
}

/// Each thing that is pressed opens with a sound of its own, and one that
/// cannot be entered now refuses. What the pointer pressed `hand` has left in
/// the heat; what the keys press goes down for a moment here.
pub(super) fn press(
    mut activated: MessageReader<Activated>,
    things: Query<(&On, Has<Press>), With<Stop>>,
    mut heat: ResMut<Heat>,
    mut effects: crate::sound::Effects,
) {
    // One press a frame is one sound.
    let pressed = activated
        .read()
        .filter_map(|press| things.get(press.entity).ok())
        .last();
    let heat = heat.bypass_change_detection();
    match pressed {
        Some((on, true)) => {
            heat.tap(on.0);
            heat.sounds = Some(Sounds::Opens(on.0));
        }
        Some((on, false)) => {
            heat.refuse(on.0);
            heat.sounds = Some(Sounds::Refuses);
        }
        None => {}
    }
    match heat.sounds.take() {
        Some(Sounds::Opens(thing)) => effects.open(thing),
        Some(Sounds::Refuses) => effects.refuse(),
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
