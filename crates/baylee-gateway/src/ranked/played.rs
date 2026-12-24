//! A person's own ranked games, for their replay list and its routes.
//!
//! A ranked chair sits under a pseudonym made for the match, and the game's
//! record links no account (`central/routes.rs` `ranked_session`), so
//! nothing here says who played. Baylee Central knows: the official gateway
//! presents the session the person signed in with and is told which of the
//! ranked games it ran were that person's (`HostRequest::Played`). The
//! answer is kept in memory for a minute and never written down.
//!
//! No answer (Central busy, slow, down, or built before the question) is no
//! error: that person's list falls back to the one without ranked games, and
//! nobody else's does.

use crate::Shared;
use central_api::ranked::{HostRequest, HostResponse, Id, PlayedMatch, SeatProof};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};
use uuid::Uuid;

/// The longest a list waits for Central, every page and its turn included.
const WAIT: Duration = Duration::from_secs(2);
/// How long an answer is good for. A game that finished here ends it early
/// ([`Played::changed`]).
const KEPT: Duration = Duration::from_secs(60);
/// How long a session whose question got no answer goes without, and how long
/// nobody asks a Central that could not be reached.
const MISSED: Duration = Duration::from_secs(15);
/// Sessions whose answers are held at once.
const SESSIONS: usize = 1_024;
/// Questions on their way at once, so that lists never take the bridge from
/// the matches being played.
const ASKING: usize = 2;
/// Pages read for one person: 4,096 games. Older ones are not listed.
const PAGES: usize = 8;

/// A person's place at one of their ranked games.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Own {
    /// The seat they played.
    pub(crate) seat: u8,
    /// Who sat opposite.
    pub(crate) opponent: Opponent,
}

/// The opponent, as both players saw them at the table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Opponent {
    /// The public handle, if they have one.
    pub(crate) handle: Option<String>,
    /// Whether an AI's account played.
    pub(crate) ai: bool,
}

/// A person's ranked games here, by game id.
pub(crate) type Games = Arc<BTreeMap<String, Own>>;

pub(crate) struct Played {
    /// Each session's answer, none among them, and when it stops being good.
    known: parking_lot::Mutex<HashMap<Vec<u8>, (Instant, Games)>>,
    /// Counts [`Self::changed`]: an answer asked for before is not kept.
    round: AtomicU64,
    asking: tokio::sync::Semaphore,
}

impl Default for Played {
    fn default() -> Self {
        Self {
            known: parking_lot::Mutex::default(),
            round: AtomicU64::new(0),
            asking: tokio::sync::Semaphore::new(ASKING),
        }
    }
}

impl Played {
    /// Central took a result from here: whoever asks next hears of it. It
    /// ends everybody's answer, since nothing here knows whose game it was: a
    /// chair's session is one of its own under a pseudonym, and only Central
    /// can tell which person's it belongs to.
    pub(super) fn changed(&self) {
        self.round.fetch_add(1, Ordering::AcqRel);
        self.known.lock().clear();
    }

    fn held(&self, key: &[u8], now: Instant) -> Option<Games> {
        let known = self.known.lock();
        let (until, games) = known.get(key)?;
        (now < *until).then(|| games.clone())
    }

    /// Holds what `key`'s session was answered, asked for in `round`, until
    /// `until`. Where there is no room the one that ends soonest makes it.
    fn keep(&self, key: &[u8], games: &Games, round: u64, until: Instant) {
        let mut known = self.known.lock();
        if self.round.load(Ordering::Acquire) != round {
            return;
        }
        if known.len() >= SESSIONS && !known.contains_key(key) {
            let soonest = known.iter().min_by_key(|(_, (until, _))| *until);
            if let Some(key) = soonest.map(|(key, _)| key.clone()) {
                known.remove(&key);
            }
        }
        known.insert(key.to_vec(), (until, games.clone()));
    }
}

/// The ranked games `session` played on this gateway, as Central names
/// them; none where it does not.
pub(crate) async fn games(state: &Shared, session: &crate::store::Session) -> Games {
    let Some(bridge) = state.central.get().filter(|bridge| bridge.official()) else {
        return Games::default();
    };
    let Some(proof) = proof(&session.key) else {
        return Games::default();
    };
    let played = &state.ranked.played;
    if let Some(games) = played.held(&session.key, Instant::now()) {
        return games;
    }
    if bridge.unreached(MISSED) {
        return Games::default();
    }
    let round = played.round.load(Ordering::Acquire);
    let asked = tokio::time::timeout(WAIT, async {
        let _turn = played.asking.acquire().await.ok()?;
        // Another request of the same session may have asked meanwhile.
        if let Some(games) = played.held(&session.key, Instant::now()) {
            return Some(games);
        }
        ask(&bridge, &proof).await.map(Arc::new)
    })
    .await
    .ok()
    .flatten();
    let good = if asked.is_some() { KEPT } else { MISSED };
    let games = asked.unwrap_or_default();
    played.keep(&session.key, &games, round, Instant::now() + good);
    games
}

/// The session a person signed in to this gateway with, as Central knows
/// it; `None` for a session Central did not sign in.
pub(crate) fn proof(key: &[u8]) -> Option<SeatProof> {
    let sid = std::str::from_utf8(key.strip_prefix(b"central:")?).ok()?;
    SeatProof::from_sid(sid).ok()
}

async fn ask(bridge: &crate::central::Bridge, proof: &SeatProof) -> Option<BTreeMap<String, Own>> {
    let mut games = BTreeMap::new();
    let mut before: Option<Id> = None;
    for _ in 0..PAGES {
        let request = HostRequest::Played {
            proof: proof.clone(),
            before,
        };
        let (matches, more) = match bridge.ranked(request).await {
            Ok(HostResponse::Played { matches, more }) => (matches, more),
            Ok(_) => return None,
            Err(status) => {
                tracing::info!(%status, "Central named no ranked games for a replay list");
                return None;
            }
        };
        let last = matches.last().map(|played| played.game);
        games.extend(matches.into_iter().filter_map(own));
        // An answer that names nothing older ends the walk, whatever it says.
        if !more || last.is_none() || before.is_some_and(|before| last >= Some(before)) {
            break;
        }
        before = last;
    }
    Some(games)
}

fn own(played: PlayedMatch) -> Option<(String, Own)> {
    let seat = Some(played.seat).filter(|seat| *seat < 2)?;
    let handle = played
        .opponent
        .name
        .zip(played.opponent.tag)
        .and_then(|(name, tag)| Some(crate::handle::handle(&name, i32::try_from(tag).ok()?)));
    Some((
        Uuid::from_bytes(played.game).to_string(),
        Own {
            seat,
            opponent: Opponent {
                handle,
                ai: played.opponent.ai.is_some(),
            },
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use central_api::ranked::{PlayedOpponent, ai::AiKind};

    fn named(seat: u8, tag: u32) -> PlayedMatch {
        PlayedMatch {
            game: [7; 16],
            seat,
            opponent: PlayedOpponent {
                name: Some("Synthetic".into()),
                tag: Some(tag),
                ai: Some(AiKind::House),
            },
        }
    }

    #[test]
    fn only_central_s_own_sessions_are_presented() {
        let sid = "0a".repeat(16);
        let key = format!("central:{sid}");
        assert_eq!(proof(key.as_bytes()), SeatProof::from_sid(&sid).ok());
        for other in [sid.as_str(), "central:", "central:0a", "local:0a"] {
            assert_eq!(proof(other.as_bytes()), None, "{other}");
        }
    }

    #[test]
    fn a_seat_no_duel_has_is_not_believed() {
        let (game, own) = own(named(1, 0xAF03)).expect("a seat of a duel");
        assert_eq!(game, Uuid::from_bytes([7; 16]).to_string());
        assert_eq!((own.seat, own.opponent.ai), (1, true));
        assert_eq!(
            own.opponent.handle,
            Some(crate::handle::handle("Synthetic", 0xAF03))
        );
        assert!(super::own(named(2, 1)).is_none());
        let nameless = super::own(named(0, u32::MAX)).expect("a seat of a duel");
        assert_eq!(nameless.1.opponent.handle, None, "no tag of ours");
    }

    #[test]
    fn an_answer_is_good_for_its_time_and_until_a_result() {
        let played = Played::default();
        let now = Instant::now();
        let games: Games = Arc::new(own(named(0, 1)).into_iter().collect());
        played.keep(b"one", &games, 0, now + KEPT);
        assert_eq!(played.held(b"one", now), Some(games.clone()));
        assert_eq!(played.held(b"two", now), None, "somebody else's session");
        assert_eq!(played.held(b"one", now + KEPT), None);
        played.changed();
        assert_eq!(played.held(b"one", now), None);
        // Asked before the result came: it may lack the game.
        played.keep(b"one", &games, 0, now + KEPT);
        assert_eq!(played.held(b"one", now), None);
    }

    #[test]
    fn full_it_lets_go_of_the_one_that_ends_soonest() {
        let played = Played::default();
        let now = Instant::now();
        let names: Vec<_> = (0..=SESSIONS).map(usize::to_be_bytes).collect();
        for (name, n) in names.iter().zip(0..) {
            let until = now + KEPT + Duration::from_millis(n);
            played.keep(name, &Games::default(), 0, until);
        }
        assert_eq!(played.known.lock().len(), SESSIONS);
        assert_eq!(played.held(&names[0], now), None);
        assert!(
            names[1..]
                .iter()
                .all(|name| played.held(name, now).is_some())
        );
        // One already held needs no room.
        played.keep(&names[1], &Games::default(), 0, now + KEPT);
        assert!(played.held(&names[2], now).is_some());
    }
}
