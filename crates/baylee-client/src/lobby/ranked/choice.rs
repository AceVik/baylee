//! Whom a ranked search accepts (`client_core::aiplayers::Opponents`):
//! two direct choices on the desk — humans only ("Nur gegen Menschen") or
//! humans and all AIs ("Gegen Menschen und alle KIs") — with no extra modal.
//!
//! Changing the choice updates it immediately and, while a search waits, moves
//! the active search with it ([`choose`]). The choice is kept per Central
//! account in the device's settings
//! ([`crate::settings::ClientSettings::ranked_opponents`]) and mirrored in the
//! page's own state, which a headless test without settings reads.
use super::{LobbyState, api, native, queue};
use crate::settings::ClientSettings;
use baylee_client_core::aiplayers::Opponents;
use bevy::prelude::*;

/// The signed-in Central account, as the settings key it by.
fn account(state: &LobbyState) -> Option<String> {
    state
        .central_handle()
        .and_then(|handle| handle.public_id)
        .map(|id| uuid::Uuid::from_bytes(id).to_string())
}

/// Reads the signed-in account's choice into the page, once per account:
/// another account signing in here starts with its own stored choice (or none).
pub(super) fn recall(state: &mut LobbyState, settings: Option<&ClientSettings>) {
    if !state.has_central_account() {
        state.ranked.opponents = None;
        state.ranked.opponents_of = None;
        return;
    }
    let who = account(state);
    let ui = &mut state.ranked;
    if let (Some(settings), Some(key)) = (settings, who.as_deref()) {
        if ui.opponents_of != who || ui.opponents.is_none() {
            ui.opponents = settings.ranked_opponents.of(key).map(Opponents::normalize);
        }
    } else if ui.opponents_of != who {
        ui.opponents = None;
    }
    ui.opponents_of = who;
}

/// Keeps `choice` for the signed-in account, in the page and the settings.
fn remember(
    state: &mut LobbyState,
    settings: &mut Option<ResMut<ClientSettings>>,
    choice: Opponents,
) {
    let choice = choice.normalize();
    let who = account(state);
    state.ranked.opponents = Some(choice);
    state.ranked.opponents_of.clone_from(&who);
    if let (Some(settings), Some(key)) = (settings.as_mut(), who.as_deref())
        && settings.ranked_opponents.keep(key, choice)
    {
        settings.save();
    }
}

/// The signed-in account's active choice, defaulting safely to humans only
/// until the person switches to humans and all AIs.
pub(super) fn current(state: &LobbyState) -> Opponents {
    state
        .ranked
        .opponents
        .filter(|_| state.ranked.opponents_of == account(state))
        .map_or(Opponents::People, Opponents::normalize)
}

/// The choice the desk shows for the signed-in account.
pub(super) fn shown(state: &LobbyState, settings: Option<&ClientSettings>) -> Opponents {
    let who = account(state);
    if state.ranked.opponents_of == who {
        return state
            .ranked
            .opponents
            .map_or(Opponents::People, Opponents::normalize);
    }
    settings
        .and_then(|s| s.ranked_opponents.of(who.as_deref()?))
        .map_or(Opponents::People, Opponents::normalize)
}

/// The desk's control: keeps the choice and, while a search waits, moves it.
pub(super) fn choose(
    state: &mut LobbyState,
    settings: &mut Option<ResMut<ClientSettings>>,
    choice: Opponents,
) {
    recall(state, settings.as_deref());
    let choice = choice.normalize();
    let before = state.ranked.opponents;
    remember(state, settings, choice);
    if before != Some(choice)
        && matches!(
            state.ranked_net.shown_queue(),
            api::QueueState::Waiting { .. }
        )
        && let Some((deck, _)) = queue::selected(state)
    {
        #[cfg(feature = "dev-control")]
        if super::visual_fixture::moved(state, choice) {
            state.ranked.revision = state.ranked.revision.wrapping_add(1);
            return;
        }
        native::switch(state, choice.wire(), &deck.to_string());
    }
    state.ranked.revision = state.ranked.revision.wrapping_add(1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_choice_is_humans_only_and_legacy_local_maps_to_all_ais() {
        let state = LobbyState::new();
        assert_eq!(current(&state), Opponents::People);
        assert_eq!(shown(&state, None), Opponents::People);
        assert_eq!(Opponents::Local.normalize(), Opponents::Any);
        assert_eq!(Opponents::People.normalize(), Opponents::People);
    }

    #[test]
    fn a_choice_is_the_accounts_and_is_not_read_for_another() {
        let mut state = LobbyState::new();
        state.ranked.opponents = Some(Opponents::Any);
        state.ranked.opponents_of = Some("someone-else".into());
        // Signed in nowhere: nothing is anyone's choice, defaulting to People.
        recall(&mut state, None);
        assert_eq!(state.ranked.opponents, None);
        assert_eq!(current(&state), Opponents::People);
        let mut settings = ClientSettings::default();
        settings
            .ranked_opponents
            .keep("someone-else", Opponents::Any);
        recall(&mut state, Some(&settings));
        assert_eq!(state.ranked.opponents, None);
        assert_eq!(shown(&state, Some(&settings)), Opponents::People);
    }
}
