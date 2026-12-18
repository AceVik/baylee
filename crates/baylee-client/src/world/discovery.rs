//! Discover one gateway at a time. A late reply can only set the result in
//! its own probe, never the active gateway's entry.

use super::{Destination, LobbyState, Session};
use baylee_world_protocol::{Status, VERSION};
use bevy::prelude::*;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

const REFRESH: Duration = Duration::from_secs(20);
const MIN_RETRY: Duration = Duration::from_secs(2);
const MAX_STATUS: usize = 1024;

#[derive(Resource, Default)]
pub(super) struct Discovery {
    session: Option<Session>,
    reply: Option<Arc<OnceLock<bool>>>,
    failed: bool,
    next: Duration,
}

fn online(response: ehttp::Result<ehttp::Response>) -> bool {
    response.is_ok_and(|response| {
        response.status == 200
            && baylee_world_protocol::wire::decode::<Status>(&response.bytes)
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
        // Accept at most one retry per failed local probe. An immediate click
        // schedules the next check without overlapping the earlier request.
        if state.adventure.retry && self.failed && state.can_retry_local_world() {
            self.next = self.next.saturating_sub(REFRESH) + MIN_RETRY;
            self.failed = false;
        }
        if let Some(done) = self.reply.as_deref().and_then(OnceLock::get) {
            available = done.then_some(key);
            self.failed = !done;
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
            request.headers = ehttp::Headers::new(&[("Accept", "application/cbor")]);
            request
                .headers
                .insert("Authorization", format!("Bearer {token}"));
            let reply = Arc::new(OnceLock::new());
            self.reply = Some(Arc::clone(&reply));
            self.failed = false;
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
    // A public gateway need not offer Adventure. Its negative probe must
    // not invalidate the lobby tree or interrupt a click on another mode.
    let unavailable = discovery
        .session
        .filter(|_| discovery.failed && state.checking_local_world());
    if unavailable != state.adventure.unavailable || state.adventure.retry {
        state.adventure.unavailable = unavailable;
        state.adventure.retry = false;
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
    use super::{Discovery, LobbyState, MIN_RETRY, REFRESH, Status, VERSION, online};
    use baylee_client_core::lobby::LobbyEvent;
    use std::{sync::Arc, time::Duration};

    #[test]
    fn one_failed_probe_allows_one_early_retry_without_overlapping_requests() {
        let mut state = LobbyState::from_settings(crate::settings::ClientSettings::default());
        state.local_world_for_test();
        state.lobby.set_gateway_ready(true);
        state.lobby.apply(LobbyEvent::LoggedIn {
            token: "fixture".into(),
            username: None,
        });
        let now = Duration::from_secs(30);
        let session = state.world_session().expect("signed in");
        let mut probe = Discovery {
            session: Some(session),
            next: now + REFRESH,
            reply: Some(Arc::default()),
            ..Default::default()
        };
        probe.reply.as_ref().unwrap().set(false).unwrap();
        assert_eq!(probe.poll(now, &state), None);
        assert!(probe.failed);
        state.adventure.unavailable = Some(session);
        state.adventure.retry = true;
        assert_eq!(probe.poll(now, &state), None);
        assert!(!probe.failed);
        assert_eq!(probe.next, now + MIN_RETRY);
        assert_eq!(probe.poll(now, &state), None);
        assert_eq!(probe.next, now + MIN_RETRY);
        assert!(probe.reply.is_none());
        probe.reply = Some(Arc::default());
        probe.next = now + MIN_RETRY + REFRESH;
        assert_eq!(probe.poll(now + MIN_RETRY, &state), None);
        assert_eq!(probe.next, now + MIN_RETRY + REFRESH);
        probe.reply.as_ref().unwrap().set(true).unwrap();
        assert_eq!(probe.poll(now + MIN_RETRY, &state), Some(session));
    }

    #[test]
    fn older_gateways_and_unavailable_worlds_do_not_offer_an_entry() {
        let response = |status, version, online| {
            Ok(ehttp::Response {
                url: String::new(),
                ok: status == 200,
                status,
                status_text: String::new(),
                headers: ehttp::Headers::new(&[]),
                bytes: baylee_world_protocol::wire::encode(&Status { version, online }).unwrap(),
            })
        };
        assert!(online(response(200, VERSION, true)));
        assert!(!online(response(200, VERSION, false)));
        assert!(!online(response(200, VERSION + 1, true)));
        assert!(!online(response(404, VERSION, true)));
        assert!(!online(response(401, VERSION, true)));
    }
}
