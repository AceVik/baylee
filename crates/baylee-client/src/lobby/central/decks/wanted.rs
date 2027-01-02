//! Tells the gateway which cards the account's decks here wait for, so that
//! they are written first (`baylee_client_core::lobby::wanted`).

use baylee_client_core::lobby::wanted::{Said, cards};
use bevy::prelude::{DetectChanges, ResMut};

use super::portraits::Backfill;
use crate::lobby::{LobbyState, http};

/// The gateway's session and the account's library it is said for.
type Session = ((u64, u64), u64);

/// What the gateway was told.
#[derive(Default)]
pub(in crate::lobby) struct Wanted {
    said: Said<Session>,
    /// Whether a list waits for its time, and not for a change.
    waits: bool,
}

impl Wanted {
    /// Sends the list where there is one to send. Nobody hears of the answer:
    /// a gateway from before this has none, and no player is waiting for it.
    pub(in crate::lobby) fn poll(
        &mut self,
        state: &ResMut<LobbyState>,
        portraits: &Backfill,
        now: f64,
    ) {
        if !self.waits && !state.is_changed() {
            return;
        }
        if let Some(cards) = self.due(state, portraits, now)
            && let Some(request) = request(state, &cards)
        {
            crate::transport::fetch(request, |_| {});
        }
    }

    fn due(&mut self, state: &LobbyState, portraits: &Backfill, now: f64) -> Option<Vec<u32>> {
        self.waits = false;
        if state.lobby.offline() || !state.has_central_account() {
            return None;
        }
        let gateway = state.world_session()?;
        let handle = state.central_handle()?;
        let decks = state.lobby.decks();
        if !handle.lists(decks) {
            return None;
        }
        let cards = cards(decks, |deck| portraits.gave_up(&handle, deck))?;
        let session = (gateway, handle.library_epoch());
        let due = self.said.due(session, cards.clone(), now);
        self.waits = self.said.waits(&cards);
        due
    }
}

fn request(state: &LobbyState, cards: &[u32]) -> Option<ehttp::Request> {
    let url = format!("{}/cards/wanted", state.gateway.trim_end_matches('/'));
    let body = serde_json::json!({ "cards": cards });
    let request = http::json_body(ehttp::Method::PUT, &url, &body);
    let request = request.with_timeout(Some(http::PROBE_TIMEOUT));
    Some(http::bearer(request, Some(state.lobby.token()?)))
}

#[cfg(test)]
mod tests;
