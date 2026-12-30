//! Public profiles are verified by immutable Central id. A gateway's
//! fallback tag can belong to somebody else at Central. Never use a
//! local name to decide that an account is public.
use super::Bridge;
use central_api::ranked::{Format, Id, PLAYED_PAGE, export::Verdict};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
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

// Separate operations so an older Central can reject them without
// changing the meaning of any existing, closed wire type.
#[derive(Serialize)]
#[serde(tag = "operation", rename_all = "snake_case")]
enum Question<'a> {
    GatewayPlayers { accounts: Vec<Id> },
    RankedHost { request: HostQuestion<'a> },
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum HostQuestion<'a> {
    PublicPlayed { handle: &'a str, before: Option<Id> },
}

#[derive(Deserialize)]
#[serde(tag = "result", rename_all = "snake_case", deny_unknown_fields)]
enum Answer {
    GatewayPlayers { players: Vec<Player> },
    RankedHost { response: HostAnswer },
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
enum HostAnswer {
    PublicPlayed { matches: Vec<Rated>, more: bool },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Player {
    account: Id,
    handle: String,
}

/// A finished ranked match this gateway hosted. Only Central can
/// associate its pseudonymous chair with a public player.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Rated {
    game: Id,
    pub(crate) seat: u8,
    // The local recording supplies the date and the book shows only the change.
    #[serde(rename = "day")]
    _day: i64,
    #[serde(rename = "elo")]
    _elo: i32,
    pub(crate) format: Format,
    pub(crate) result: Verdict,
    pub(crate) delta: i32,
    pub(crate) opponent: Opponent,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Opponent {
    pub(crate) handle: Option<String>,
    pub(crate) ai: bool,
}

fn canonical(handle: &str) -> bool {
    central_api::profile::parse_handle(handle)
        .is_ok_and(|(name, tag)| central_api::profile::handle(name, tag) == handle)
}

impl Bridge {
    async fn book_answer(&self, question: Question<'_>) -> Option<Answer> {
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
        let Some(Answer::GatewayPlayers { players }) = self
            .book_answer(Question::GatewayPlayers { accounts })
            .await
        else {
            return names;
        };
        let mut verified = BTreeMap::new();
        let mut requested = missing.iter();
        for player in players {
            let id = Uuid::from_bytes(player.account);
            if !requested.any(|account| *account == id) || !canonical(&player.handle) {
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
    pub(crate) async fn public_ranked(&self, handle: &str) -> BTreeMap<String, Rated> {
        let mut found = BTreeMap::new();
        let mut before = None;
        for _ in 0..8 {
            let request = HostQuestion::PublicPlayed { handle, before };
            let Some(Answer::RankedHost {
                response: HostAnswer::PublicPlayed { matches, more },
            }) = self.book_answer(Question::RankedHost { request }).await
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
                        .is_some_and(|s| !canonical(s))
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
