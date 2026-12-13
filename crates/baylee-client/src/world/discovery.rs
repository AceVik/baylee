//! Discover one gateway at a time. A late reply can only set the result in
//! its own probe, never the active gateway's entry.

use super::{Destination, LobbyState, Session};
use baylee_world_protocol::{Status, VERSION};
use bevy::prelude::*;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

const REFRESH: Duration = Duration::from_secs(20);
const MAX_STATUS: usize = 1024;

#[derive(Resource, Default)]
pub(super) struct Discovery {
    session: Option<Session>,
    reply: Option<Arc<OnceLock<bool>>>,
    next: Duration,
}

fn online(response: ehttp::Result<ehttp::Response>) -> bool {
    response.is_ok_and(|response| {
        response.status == 200
            && serde_json::from_slice::<Status>(&response.bytes)
                .is_ok_and(|s| s.version == VERSION && s.online)
    })
}

impl Discovery {
    fn poll(&mut self, now: Duration, state: &LobbyState) -> Option<Session> {
        let session = state.world_session();
        if self.session != session {
            *self = Self {
                session,
                ..default()
            };
        }
        let key = session?;
        let mut available = state.adventure.available.filter(|old| *old == key);
        if let Some(done) = self.reply.as_deref().and_then(OnceLock::get) {
            available = done.then_some(key);
            self.reply = None;
        }
        if now >= self.next && state.showing_play() {
            // A timed-out probe (including a failed worker spawn) is offline.
            if self.reply.is_some() {
                available = None;
            }
            let gateway = state.gateway.trim_end_matches('/');
            let mut request = ehttp::Request::get(format!("{gateway}/world/status"))
                .with_timeout(Some(Duration::from_secs(8)));
            let token = state.lobby.token()?;
            request
                .headers
                .insert("Authorization", format!("Bearer {token}"));
            let reply = Arc::new(OnceLock::new());
            self.reply = Some(Arc::clone(&reply));
            self.next = now + REFRESH;
            crate::transport::fetch_limited(request, MAX_STATUS, move |result| {
                let _ = reply.set(online(result));
            });
        }
        available
    }
}

/// Run after the shell handles activation. A stale card cannot enter a
/// different gateway or bypass a session ending in the same frame.
pub(super) fn discover(
    time: Res<Time<Real>>,
    mut state: ResMut<LobbyState>,
    mut discovery: ResMut<Discovery>,
    mut destination: ResMut<NextState<Destination>>,
) {
    let available = discovery.poll(time.elapsed(), &state);
    if available != state.adventure.available {
        state.adventure.available = available;
    }
    if state.adventure.requested {
        state.adventure.requested = false;
        if state.can_adventure() && !state.settings_open() {
            destination.set(Destination::Adventure);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{VERSION, online};

    #[test]
    fn older_gateways_and_unavailable_worlds_do_not_offer_an_entry() {
        let response = |status, version, online| {
            Ok(ehttp::Response {
                url: String::new(),
                ok: status == 200,
                status,
                status_text: String::new(),
                headers: ehttp::Headers::new(&[]),
                bytes: serde_json::to_vec(
                    &serde_json::json!({"version": version, "online": online}),
                )
                .unwrap(),
            })
        };
        assert!(online(response(200, VERSION, true)));
        assert!(!online(response(200, VERSION, false)));
        assert!(!online(response(200, VERSION + 1, true)));
        assert!(!online(response(404, VERSION, true)));
        assert!(!online(response(401, VERSION, true)));
    }
}
