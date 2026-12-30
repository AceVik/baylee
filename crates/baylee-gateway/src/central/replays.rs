//! Public profiles are verified by immutable Central id. A gateway's
//! fallback tag can belong to somebody else at Central. Never use a
//! local name to decide that an account is public.
use super::Bridge;
use central_api::{
    profile::parse_canonical_handle,
    ranked::{HostRequest, HostResponse, PLAYED_PAGE, PublicPlayedMatch},
    wire::{Request, Response},
};
use parking_lot::Mutex;
use std::collections::{BTreeMap, HashMap};
use std::time::{Duration, Instant};
use uuid::Uuid;

const KEEP: Duration = Duration::from_secs(30);
const CAPACITY: usize = 2048;

#[derive(Clone)]
struct Checked {
    asked: Instant,
    name: Option<String>,
}

#[derive(Default)]
pub(super) struct Profiles(Mutex<HashMap<Uuid, Checked>>);

impl Profiles {
    fn get(&self, id: Uuid, now: Instant) -> Option<Checked> {
        self.0
            .lock()
            .get(&id)
            .filter(|entry| now.saturating_duration_since(entry.asked) < KEEP)
            .cloned()
    }

    fn keep(&self, id: Uuid, asked: Instant, name: Option<String>) {
        let mut map = self.0.lock();
        if map.len() >= CAPACITY {
            map.retain(|_, entry| asked.saturating_duration_since(entry.asked) < KEEP);
            if map.len() >= CAPACITY && !map.contains_key(&id) {
                return;
            }
        }
        if map.get(&id).is_none_or(|entry| entry.asked <= asked) {
            map.insert(id, Checked { asked, name });
        }
    }
}

impl Bridge {
    async fn book_answer(&self, question: Request) -> Option<Response> {
        let _queued = self.pending.try_acquire().ok()?;
        let _turn = self.in_flight.acquire().await.ok()?;
        self.transport
            .post_json_once(
                "/v1/native",
                &question,
                &self.credential,
                Duration::from_secs(2),
                central_api::MAX_WIRE_BYTES,
            )
            .await
            .ok()
    }

    /// Check at most one table's accounts, with a fresh answer for a tape.
    /// No reply, an unrelated id or an invalid name grants nothing.
    pub(crate) async fn public_names(&self, ids: &[Uuid], fresh: bool) -> BTreeMap<Uuid, String> {
        let mut names = BTreeMap::new();
        let asked = Instant::now();
        let mut missing = Vec::new();
        for &id in ids {
            let held = (!fresh).then(|| self.profiles.get(id, asked)).flatten();
            match held {
                Some(Checked {
                    name: Some(name), ..
                }) => {
                    names.insert(id, name);
                }
                None if !missing.contains(&id) => missing.push(id),
                _ => {}
            }
        }
        if missing.is_empty() || missing.len() > 8 {
            return names;
        }
        let accounts = missing.iter().map(|id| *id.as_bytes()).collect();
        let Some(Response::GatewayPlayers { players }) =
            self.book_answer(Request::GatewayPlayers { accounts }).await
        else {
            return names;
        };
        let mut verified = BTreeMap::new();
        let mut requested = missing.iter();
        for player in players {
            let id = Uuid::from_bytes(player.account);
            if !requested.any(|account| *account == id)
                || parse_canonical_handle(&player.handle).is_err()
            {
                return names;
            }
            verified.insert(id, player.handle);
        }
        for id in missing {
            self.profiles.keep(id, asked, verified.get(&id).cloned());
        }
        names.extend(verified);
        names
    }

    /// Bounded like the seated replay list. Never guess a game id from
    /// day, result or position in the public ranked history.
    pub(crate) async fn public_ranked(&self, handle: &str) -> BTreeMap<String, PublicPlayedMatch> {
        let mut found = BTreeMap::new();
        let mut before = None;
        for _ in 0..8 {
            let request = HostRequest::PublicPlayed {
                handle: handle.to_owned(),
                before,
            };
            let Some(Response::RankedHost {
                response: HostResponse::PublicPlayed { matches, more },
            }) = self.book_answer(Request::RankedHost { request }).await
            else {
                return BTreeMap::new();
            };
            if matches.len() > PLAYED_PAGE || (more && matches.is_empty()) {
                return BTreeMap::new();
            }
            for game in matches {
                if game.seat >= 2
                    || before.is_some_and(|id| game.game >= id)
                    || game
                        .opponent
                        .handle
                        .as_deref()
                        .is_some_and(|s| parse_canonical_handle(s).is_err())
                {
                    return BTreeMap::new();
                }
                before = Some(game.game);
                found.insert(Uuid::from_bytes(game.game).to_string(), game);
            }
            if !more {
                break;
            }
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visibility_expires_from_the_request_and_an_old_answer_cannot_restore_it() {
        let cache = Profiles::default();
        let id = Uuid::now_v7();
        let at = Instant::now();
        cache.keep(id, at, Some("Public#abcd".to_owned()));
        assert!(cache.get(id, at).unwrap().name.is_some());
        assert!(cache.get(id, at + KEEP).is_none());
        assert!(KEEP < Duration::from_mins(1));
        cache.keep(id, at + KEEP, None);
        cache.keep(id, at, Some("Stale#abcd".to_owned()));
        assert!(cache.get(id, at + KEEP).unwrap().name.is_none());
    }
}
