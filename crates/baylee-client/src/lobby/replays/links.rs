//! Short-lived requests scoped to the signed-in visit. Nothing in a message
//! selects a network address, request method, account or perspective.
use super::{LobbyState, Perspective, ReplayHandover, ReplayRef, Screen};
use crate::lobby::{chat_decks::scope, http};
use baylee_client_core::social::{ReplayLink, doing::origin_of};
use baylee_protocol::social::valid_uuid;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::sync::{Mutex, mpsc};

#[derive(Debug, Deserialize)]
pub(crate) struct Live {
    pub id: String,
    pub game: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Eligible {
    pub game: String,
    pub format: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub(crate) struct List {
    pub links: Vec<Live>,
    pub games: Vec<Eligible>,
    #[serde(skip)]
    pub legacy: bool,
}

pub(crate) enum Answer {
    Listed(List),
    Issued(ReplayLink),
    Revoked(String),
    Tape(Vec<u8>),
    Failed,
}

#[derive(Debug)]
pub(crate) struct Job {
    epoch: (u64, u64),
    session: u64,
    rx: Mutex<mpsc::Receiver<Answer>>,
}

impl Job {
    pub(crate) fn poll(&mut self, l: &LobbyState) -> Option<Answer> {
        if self.epoch != scope(l)
            || self.session != l.lobby.session_serial()
            || !l.can_use_server_replays()
        {
            return Some(Answer::Failed);
        }
        match self
            .rx
            .get_mut()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .try_recv()
        {
            Ok(a) => Some(a),
            Err(mpsc::TryRecvError::Disconnected) => Some(Answer::Failed),
            Err(mpsc::TryRecvError::Empty) => None,
        }
    }
}

fn send(
    l: &LobbyState,
    req: ehttp::Request,
    limit: usize,
    read: impl FnOnce(ehttp::Response) -> Option<Answer> + Send + 'static,
) -> Option<Job> {
    let auth = l
        .lobby
        .token()
        .filter(|_| l.can_use_server_replays() && !l.lobby.offline())?;
    let (tx, rx) = mpsc::sync_channel(1);
    crate::transport::fetch_limited(http::bearer(req, Some(auth)), limit, move |answer| {
        if let Some(result) = answer.ok().and_then(read) {
            let _ = tx.send(result);
        }
    });
    Some(Job {
        epoch: scope(l),
        session: l.lobby.session_serial(),
        rx: Mutex::new(rx),
    })
}

fn endpoint(l: &LobbyState, path: &str) -> String {
    format!("{}{path}", l.gateway.trim_end_matches('/'))
}

fn listed(status: u16, bytes: &[u8]) -> Option<List> {
    match status {
        404 => Some(List {
            legacy: true,
            ..List::default()
        }),
        200 => {
            let list: List = serde_json::from_slice(bytes).ok()?;
            (list.games.len() <= 500
                && list.links.len() <= 100
                && list.games.iter().all(|e| {
                    valid_uuid(&e.game)
                        && e.format
                            .as_ref()
                            .is_none_or(|f| f.len() <= 64 && !f.chars().any(char::is_control))
                })
                && list
                    .links
                    .iter()
                    .all(|l| valid_uuid(&l.game) && valid_uuid(&l.id)))
            .then_some(list)
        }
        _ => None,
    }
}

pub(crate) fn list(l: &LobbyState) -> Option<Job> {
    send(
        l,
        ehttp::Request::get(endpoint(l, "/replay-links")),
        128 * 1024,
        |r| listed(r.status, &r.bytes).map(Answer::Listed),
    )
}

fn origin(gateway: &str) -> Option<[u8; 32]> {
    Some(Sha256::digest(origin_of(gateway)?.as_bytes()).into())
}

pub(crate) fn create(l: &LobbyState, game: &str) -> Option<Job> {
    if !valid_uuid(game) {
        return None;
    }
    let mut secret = [0; 32];
    getrandom::fill(&mut secret).ok()?;
    let origin = origin(&l.gateway)?;
    let req = ehttp::Request::post(
        endpoint(l, &format!("/replays/{game}/links")),
        Sha256::digest(secret).to_vec(),
    );
    let game = game.to_owned();
    send(l, req, 1024, move |r| {
        let live: Live = serde_json::from_slice(&r.bytes).ok()?;
        (r.status == 200 && live.game == game && valid_uuid(&live.id)).then_some(Answer::Issued(
            ReplayLink {
                id: live.id,
                origin,
                secret,
            },
        ))
    })
}

pub(crate) fn revoke(l: &LobbyState, id: String) -> Option<Job> {
    if !valid_uuid(&id) {
        return None;
    }
    let mut req = ehttp::Request::get(endpoint(l, &format!("/replay-links/{id}")));
    req.method = ehttp::Method::DELETE;
    send(l, req, 1024, move |r| {
        (r.status == 204).then_some(Answer::Revoked(id))
    })
}

fn outside(l: &LobbyState) -> bool {
    !l.connected
        && matches!(l.lobby.screen(), Screen::Table)
        && l.lobby.awaiting().is_none()
        && l.can_use_server_replays()
}

pub(crate) fn can_watch(l: &LobbyState, link: &ReplayLink) -> bool {
    outside(l) && origin(&l.gateway) == Some(link.origin)
}

pub(crate) fn redeem(l: &LobbyState, link: &ReplayLink) -> Option<Job> {
    if !can_watch(l, link) {
        return None;
    }
    let mut body = uuid::Uuid::parse_str(&link.id).ok()?.as_bytes().to_vec();
    body.extend_from_slice(&link.secret);
    let req = ehttp::Request::post(endpoint(l, "/replay-links/tape"), body);
    send(l, req, 32 * 1024 * 1024, |r| {
        (r.status == 200 && r.bytes.starts_with(&[31, 139])).then_some(Answer::Tape(r.bytes))
    })
}

pub(crate) fn open(l: &mut LobbyState, tape: Vec<u8>, turn: Option<u32>) -> bool {
    if !outside(l) {
        return false;
    }
    l.replays.watching = None;
    l.replays.public_tape = Some(tape.into());
    l.lobby.watch_replay(ReplayHandover {
        source: ReplayRef::Chat { turn },
        perspective: Perspective::Public,
        verify: super::Verify::default(),
        from_end_screen: false,
        ai_seats: Vec::new(),
    });
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_missing_endpoint_can_offer_a_plain_reference() {
        assert!(listed(404, b"").unwrap().legacy);
        for code in [200, 400, 401, 403, 429, 500, 503] {
            assert!(listed(code, b"").is_none());
        }
        assert!(
            !listed(200, br#"{"links":[],"games":[],"legacy":true}"#)
                .unwrap()
                .legacy
        );
        assert!(listed(200, br#"{"links":[{"id":"bad","game":"x"}],"games":[]}"#).is_none());
    }
    #[test]
    fn redemption_is_bound_to_the_issuing_origin() {
        let a = origin("https://gateway.invalid");
        assert!(a.is_some());
        assert_eq!(a, origin("https://gateway.invalid/"));
        assert_ne!(a, origin("https://second.invalid"));
        assert_ne!(a, origin("http://gateway.invalid"));
        assert_eq!(None, origin("not an origin"));
    }
}
