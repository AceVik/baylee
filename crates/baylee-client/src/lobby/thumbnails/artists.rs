//! Resolve a missing credit once per printing. One slow or unavailable
//! printing must not prevent the rest of the shelf from receiving artwork.
use super::{ARTISTS_FILE, LobbyState, cached_artists};
use bevy::prelude::{DetectChanges, ResMut};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::Duration;
use web_time::Instant;

const GAP: Duration = Duration::from_millis(550);

#[derive(Debug, PartialEq, Eq)]
enum Reply {
    Artist(String),
    Missing,
    Retry(Duration),
}

fn parse(status: u16, retry_after: Option<&str>, body: &[u8]) -> Reply {
    if status == 429 || status >= 500 {
        let wait = retry_after
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(if status == 429 { 60 } else { 3 })
            .max(1);
        return Reply::Retry(Duration::from_secs(u64::from(wait)));
    }
    if status != 200 {
        return Reply::Missing;
    }
    let Ok(data) = serde_json::from_slice::<serde_json::Value>(body) else {
        return Reply::Missing;
    };
    [&data["artist"], &data["card_faces"][0]["artist"]]
        .into_iter()
        .filter_map(serde_json::Value::as_str)
        .map(str::trim)
        .find(|s| !s.is_empty() && s.len() <= 512 && !s.chars().any(char::is_control))
        .map_or(Reply::Missing, |name| Reply::Artist(name.into()))
}

fn request(id: &str) -> Receiver<Reply> {
    let (send, receive) = mpsc::sync_channel(1);
    let url = format!("{}/cards/{id}", baylee_client_core::images::SCRYFALL_API);
    let mut request = ehttp::Request::get(url).with_timeout(Some(Duration::from_secs(10)));
    request.headers.insert("Accept", "application/json");
    request
        .headers
        .insert("User-Agent", "baylee-deckbuilder/0.1");
    crate::transport::fetch(request, move |result| {
        let answer = result.map_or(Reply::Retry(Duration::from_secs(3)), |response| {
            parse(
                response.status,
                response.headers.get("retry-after"),
                &response.bytes,
            )
        });
        let _ = send.send(answer);
    });
    receive
}

#[derive(Default, bevy::prelude::Resource)]
pub(in crate::lobby) struct Lookup {
    artists: Option<BTreeMap<String, String>>,
    pending: Option<(String, std::sync::Mutex<Receiver<Reply>>)>,
    wait: Option<(Instant, Duration)>,
    tried: BTreeSet<String>,
    retried: BTreeSet<String>,
}

impl Lookup {
    pub(in crate::lobby) fn missing(&self, id: &str) -> bool {
        self.tried.contains(id)
            && self
                .pending
                .as_ref()
                .is_none_or(|(waiting, _)| waiting != id)
            && self.artists.as_ref().is_none_or(|a| !a.contains_key(id))
    }

    /// Share the shelf's queue and rate limit with the player card.
    pub(in crate::lobby) fn credit(&mut self, id: &str) -> Option<String> {
        if let Some(name) = self.artists.get_or_insert_with(cached_artists).get(id) {
            return Some(name.clone());
        }
        if !cfg!(test)
            && self.pending.is_none()
            && self.wait.is_none()
            && id.len() == 36
            && uuid::Uuid::parse_str(id).is_ok_and(|value| !value.is_nil())
            && self.tried.insert(id.to_owned())
        {
            self.pending = Some((id.to_owned(), request(id).into()));
        }
        None
    }
    /// A cooldown expiring is itself a reason to look for more work. This
    /// keeps going even when a failed request left the lobby unchanged.
    pub(in crate::lobby) fn ready(&mut self) -> bool {
        if self
            .wait
            .is_some_and(|(started, delay)| started.elapsed() >= delay)
        {
            self.wait = None;
            return true;
        }
        let Some((id, receiver)) = &mut self.pending else {
            return false;
        };
        let mut delay = GAP;
        let mut found = false;
        match receiver
            .get_mut()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .try_recv()
        {
            Err(TryRecvError::Empty) => return false,
            Ok(Reply::Retry(wait)) => {
                delay = wait;
                if self.retried.insert(id.clone()) {
                    self.tried.remove(id);
                }
            }
            Ok(Reply::Artist(artist)) => {
                let map = self.artists.get_or_insert_with(cached_artists);
                map.insert(id.clone(), artist);
                if let Ok(json) = serde_json::to_string(map) {
                    crate::settings::store::write_named(ARTISTS_FILE, &json);
                }
                found = true;
            }
            Ok(Reply::Missing) | Err(TryRecvError::Disconnected) => {}
        }
        self.pending = None;
        self.wait = Some((Instant::now(), delay));
        found
    }

    pub(super) fn poll(&mut self, state: &mut ResMut<LobbyState>) {
        if !self.ready() && !state.is_changed() {
            return;
        }
        let artists = self.artists.get_or_insert_with(cached_artists);
        let mut missing = None;
        let mut can_fill = false;
        state.lobby.visit_missing_artists(|_, id| {
            if artists.get(id).is_some_and(|name| !name.trim().is_empty()) {
                can_fill = true;
            } else if missing.is_none()
                && self.pending.is_none()
                && self.wait.is_none()
                && !self.tried.contains(id)
                && id.len() == 36
                && uuid::Uuid::parse_str(id).is_ok_and(|value| !value.is_nil())
            {
                missing = Some(id.to_owned());
            }
        });
        if can_fill {
            state
                .lobby
                .fill_missing_artists(|_, id| artists.get(id).cloned());
        }
        if !cfg!(test)
            && let Some(id) = missing
        {
            self.tried.insert(id.clone());
            self.pending = Some((id.clone(), request(&id).into()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_front_face_artist_or_pauses_after_throttling() {
        let card = br#"{"artist":"","card_faces":[{"artist":"A"},{"artist":"B"}]}"#;
        assert_eq!(parse(200, None, card), Reply::Artist("A".into()));
        assert_eq!(parse(404, None, card), Reply::Missing);
        assert_eq!(
            parse(429, Some("75"), b""),
            Reply::Retry(Duration::from_secs(75))
        );
    }

    #[test]
    fn empty_result_does_not_stall_remaining_artwork() {
        let (send, receive) = mpsc::sync_channel(1);
        let mut queue = Lookup {
            pending: Some(("test".into(), receive.into())),
            ..Default::default()
        };
        send.send(Reply::Missing).unwrap();
        assert!(!queue.ready());
        assert!(queue.pending.is_none());
        let (_, wait) = queue.wait.as_mut().unwrap();
        assert_eq!(*wait, GAP);
        *wait = Duration::ZERO;
        assert!(queue.ready());
        assert!(queue.wait.is_none());
    }
}
