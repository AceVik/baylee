//! Minimal Central host peer for the real gateway + engine integration test.
use super::{Shared, Stub};
use central_api::ranked::{Format, HostAssignment, HostRequest, HostResponse, Outcome};
use uuid::Uuid;

pub struct Reservation {
    assignment: HostAssignment,
    aliases: [(u8, Uuid); 2],
    claimed: [bool; 2],
    finished: Option<Outcome>,
    /// The match was given back without a result, after so many reports of one.
    voided: Option<usize>,
    attempts: usize,
    /// What `HostRequest::AiSeats` is answered, or `None` to refuse it as a
    /// Central built before the question does.
    ai_seats: Option<u8>,
    /// How long a host waits for the answer to its start.
    start_takes: std::time::Duration,
    friends: Vec<(u8, u8)>,
    blocks: Vec<(u8, u8)>,
}

/// A finished match, as the stub names it to its players.
struct Finished {
    game: Uuid,
    keys: [u8; 2],
    /// One bit per seat an AI plays.
    ai: u8,
}

/// How `HostRequest::Played` is answered.
#[derive(Clone, Copy, Default)]
pub enum Names {
    /// As Central does.
    #[default]
    Matches,
    /// Refused, as by a Central built before the question.
    Refused,
    /// Later than anybody waits.
    Late,
    /// With what was not asked for.
    Other,
}

#[derive(Default)]
pub struct History {
    finished: Vec<Finished>,
    names: Names,
    /// How often it was asked.
    asked: usize,
}

/// The stub's page: small, so that a few games need several.
const PLAYED: usize = 2;

pub(super) fn book(shared: &Shared, body: &[u8]) -> Option<serde_json::Value> {
    use serde_json::json;
    let request: serde_json::Value = serde_json::from_slice(body).ok()?;
    let mut public = shared.public.lock().unwrap();
    match request["operation"].as_str()? {
        "ranked_watch" => {
            let held = shared.ranked.lock().unwrap();
            let allowed = held.as_ref()?.visit(&request);
            Some(json!({"result":"ranked_watch", "allowed":allowed}))
        }
        "gateway_players" => {
            let accounts = shared.accounts.lock().unwrap();
            let ids = request["accounts"].as_array()?;
            assert!((1..=8).contains(&ids.len()));
            let players: Vec<_> = ids
                .iter()
                .filter_map(|id| {
                    let key = public
                        .iter()
                        .find(|k| accounts.get(k).is_some_and(|a| json!(a.as_bytes()) == *id))?;
                    Some(json!({"account":id, "handle":handle_of(*key)}))
                })
                .collect();
            let mut withdraw = shared.withdraw.lock().unwrap();
            if let Some(key) = *withdraw
                && players.iter().any(|p| p["handle"] == handle_of(key))
            {
                public.remove(&key);
                *withdraw = None;
            }
            Some(json!({"result":"gateway_players", "players":players}))
        }
        "ranked_host" => {
            let query = &request["request"]["public_played"];
            let handle = query["handle"].as_str()?;
            let key = public.iter().find(|k| handle_of(**k) == handle)?;
            let history = shared.history.lock().unwrap();
            let games: Vec<_> = history.finished.iter().rev().filter_map(|played| {
                let seat = played.keys.iter().position(|k| k == key)?;
                let other = played.keys[1 - seat];
                let ai = played.ai & (1 << (1 - seat)) != 0;
                let opponent = (ai || public.contains(&other)).then(|| handle_of(other));
                Some(json!({"game":played.game.as_bytes(),"seat":seat,"day":20100,
                    "format":"standard","result":"won","delta":12,"elo":1512,"opponent":{"handle":opponent,"ai":ai}}))
            }).collect();
            Some(
                json!({"result":"ranked_host","response":{"public_played":{"matches":games,"more":false}}}),
            )
        }
        _ => None,
    }
}

impl Reservation {
    fn visit(&self, query: &serde_json::Value) -> bool {
        use central_api::ranked::SeatProof;
        use serde_json::json;
        let proof = |key| json!(SeatProof::from_sid(&super::sid_of(key)).unwrap());
        let seats = self.aliases.map(|(key, _)| key);
        let Some(player) = seats.into_iter().find(|&k| proof(k) == query["player"]) else {
            return false;
        };
        if self.finished.is_some()
            || self.assignment.game.is_none()
            || query["match_id"] != json!(self.assignment.match_id)
            || query["game"] != json!(self.assignment.game)
        {
            return false;
        }
        query["viewer"].is_null()
            || self.friends.iter().any(|&(seat, friend)| {
                seat == player
                    && proof(friend) == query["viewer"]
                    && !seats.contains(&friend)
                    && seats.iter().all(|&s| {
                        !self.blocks.contains(&(s, friend)) && !self.blocks.contains(&(friend, s))
                    })
            })
    }
}

/// What the player of session `key` is called.
pub fn handle_of(key: u8) -> String {
    format!("Rival{key}#{:04x}", 0x1000 + u32::from(key))
}

impl Stub {
    /// A match between the home sessions `keys` that was finished as `game`.
    pub fn name_finished(&self, game: Uuid, keys: [u8; 2]) {
        let ai = 0;
        let finished = Finished { game, keys, ai };
        self.shared.history.lock().unwrap().finished.push(finished);
    }

    /// An AI played this seat in the last match.
    pub fn ranked_ai(&self, seat: u8) {
        self.shared
            .history
            .lock()
            .unwrap()
            .finished
            .last_mut()
            .unwrap()
            .ai = 1 << seat;
    }

    pub fn played_is(&self, names: Names) {
        self.shared.history.lock().unwrap().names = names;
    }

    pub fn played_asked(&self) -> usize {
        self.shared.history.lock().unwrap().asked
    }

    pub fn game_login(&self, port: u16, account: u8, id: Uuid) -> String {
        let mut claims = self.claims(port, account);
        let alias = self
            .shared
            .ranked
            .lock()
            .unwrap()
            .as_ref()
            .filter(|r| r.assignment.match_id == *id.as_bytes())
            .and_then(|r| r.aliases.iter().find(|(key, _)| *key == account))
            .map_or_else(Uuid::now_v7, |(_, alias)| *alias);
        assert_ne!(claims.sub, alias.to_string());
        claims.sub = alias.to_string();
        claims.sid = super::sid_of(account + 64);
        claims.purpose = central_crypto::jwt::Purpose::Ranked;
        claims.ranked_match = Some(*id.as_bytes());
        let signed = self.shared.key.sign(&claims).unwrap();
        serde_json::json!({"token":signed.as_str()}).to_string()
    }

    pub fn game_bearer(&self, port: u16, account: u8, id: Uuid) -> String {
        let body = self.game_login(port, account, id);
        // A gateway that has only just started answers 503 until it holds
        // Central's keys, and under load that takes a moment.
        let refused = (0..100)
            .map(|_| {
                let (status, _) =
                    super::common::http(port, "POST", "/auth/central/login", None, &body);
                if status == 503 {
                    std::thread::sleep(std::time::Duration::from_millis(100));
                }
                status
            })
            .find(|status| *status != 503);
        assert_eq!(refused, Some(401));
        let (status, response) =
            super::common::http(port, "POST", "/auth/ranked/login", None, &body);
        assert_eq!(status, 200, "ranked login");
        let session: serde_json::Value = serde_json::from_str(&response).unwrap();
        assert_eq!(session.as_object().unwrap().len(), 2);
        assert!(
            session["renew_in"]
                .as_i64()
                .is_some_and(|s| s > 0 && s <= 1800)
        );
        assert_eq!(
            super::common::http(port, "POST", "/auth/central/refresh", None, &body).0,
            401
        );
        super::common::json_field(&response, "token").to_owned()
    }
    pub fn ranked_capacity(&self) -> u64 {
        self.shared
            .ranked_capacity
            .load(std::sync::atomic::Ordering::Acquire)
    }
    pub fn reserve_ranked(&self, keys: [u8; 2], decks: [[u8; 32]; 2]) -> Uuid {
        self.reserve_ranked_naming(keys, decks, None)
    }

    /// [`Self::reserve_ranked`], with `ai_seats` the answer to the host's
    /// question which seats are AIs (`None` refuses it).
    pub fn reserve_ranked_naming(
        &self,
        keys: [u8; 2],
        decks: [[u8; 32]; 2],
        ai_seats: Option<u8>,
    ) -> Uuid {
        let id = Uuid::now_v7();
        let aliases = keys.map(|key| (key, Uuid::now_v7()));
        *self.shared.ranked.lock().unwrap() = Some(Reservation {
            assignment: HostAssignment {
                match_id: *id.as_bytes(),
                format: Format::Standard,
                accounts: aliases.map(|(_, alias)| *alias.as_bytes()),
                decks,
                game: None,
            },
            aliases,
            claimed: [false; 2],
            finished: None,
            voided: None,
            attempts: 0,
            ai_seats,
            start_takes: std::time::Duration::ZERO,
            friends: Vec::new(),
            blocks: Vec::new(),
        });
        id
    }

    pub fn ranked_contacts(&self, friends: Vec<(u8, u8)>, blocks: Vec<(u8, u8)>) {
        let mut held = self.shared.ranked.lock().unwrap();
        let game = held.as_mut().expect("a match");
        game.friends = friends;
        game.blocks = blocks;
    }

    /// Central holds a started game for so long before its host hears of it.
    pub fn ranked_start_takes(&self, long: std::time::Duration) {
        let mut held = self.shared.ranked.lock().unwrap();
        held.as_mut().expect("a match").start_takes = long;
    }

    /// The game the match was started with, as Central tells its players.
    pub fn ranked_game(&self) -> Option<Uuid> {
        let held = self.shared.ranked.lock().unwrap();
        held.as_ref()?.assignment.game.map(Uuid::from_bytes)
    }

    /// The match a game was started for.
    pub(super) fn ranked_match_of(&self, game: Uuid) -> Option<Uuid> {
        let held = self.shared.ranked.lock().unwrap();
        let assignment = &held.as_ref()?.assignment;
        (assignment.game == Some(game.into_bytes())).then(|| Uuid::from_bytes(assignment.match_id))
    }

    pub fn ranked_result(&self) -> Option<(Outcome, usize)> {
        let held = self.shared.ranked.lock().unwrap();
        let r = held.as_ref()?;
        Some((r.finished?, r.attempts))
    }

    /// Whether the match was given back without a result: how many results its
    /// host had reported by then.
    pub fn ranked_voided(&self) -> Option<usize> {
        self.shared.ranked.lock().unwrap().as_ref()?.voided
    }
}

/// The finished matches of the person whose home session `proof` is, newest
/// first and a page at a time.
fn played(
    shared: &Shared,
    proof: &central_api::ranked::SeatProof,
    before: Option<central_api::ranked::Id>,
) -> Option<HostResponse> {
    use central_api::ranked::{PlayedMatch, PlayedOpponent, SeatProof, ai::AiKind};
    let names = {
        let mut history = shared.history.lock().unwrap();
        history.asked += 1;
        history.names
    };
    match names {
        Names::Matches => {}
        Names::Refused => return None,
        Names::Late => std::thread::sleep(std::time::Duration::from_secs(6)),
        Names::Other => return Some(HostResponse::Done),
    }
    let mine = |key: u8| SeatProof::from_sid(&super::sid_of(key)).ok().as_ref() == Some(proof);
    let history = shared.history.lock().unwrap();
    let mut matches: Vec<PlayedMatch> = history
        .finished
        .iter()
        .filter(|played| before.is_none_or(|before| *played.game.as_bytes() < before))
        .filter_map(|played| {
            let seat = played.keys.iter().position(|key| mine(*key))?;
            let opponent = 1 - seat;
            let handle = handle_of(played.keys[opponent]);
            let (name, tag) = handle.split_once('#')?;
            Some(PlayedMatch {
                game: *played.game.as_bytes(),
                seat: u8::try_from(seat).ok()?,
                opponent: PlayedOpponent {
                    name: Some(name.to_owned()),
                    tag: u32::from_str_radix(tag, 16).ok(),
                    ai: (played.ai & (1 << opponent) != 0).then_some(AiKind::Model),
                },
            })
        })
        .collect();
    matches.sort_by_key(|played| std::cmp::Reverse(played.game));
    let more = matches.len() > PLAYED;
    matches.truncate(PLAYED);
    Some(HostResponse::Played { matches, more })
}

pub(super) fn reply(shared: &Shared, request: HostRequest) -> Option<HostResponse> {
    use central_api::ranked::replica;
    if let HostRequest::Played { proof, before } = &request {
        return played(shared, proof, *before);
    }
    if let HostRequest::Replicate { request } = request {
        let response = match request {
            replica::HostRequest::Ready { capacity, .. } => {
                shared
                    .ranked_capacity
                    .store(u64::from(capacity), std::sync::atomic::Ordering::Release);
                replica::HostResponse::Done
            }
            replica::HostRequest::Work => replica::HostResponse::Work {
                items: vec![],
                pending: vec![],
            },
            _ => return None,
        };
        return Some(HostResponse::Replica { response });
    }
    if let HostRequest::Ready { capacity } = request {
        shared
            .ranked_capacity
            .store(u64::from(capacity), std::sync::atomic::Ordering::Release);
        return Some(HostResponse::Ready);
    }
    let mut held = shared.ranked.lock().unwrap();
    let r = held.as_mut()?;
    match request {
        HostRequest::Claim {
            match_id,
            account,
            deck,
            proof,
        } if match_id == r.assignment.match_id => {
            let seat = r.assignment.accounts.iter().position(|a| *a == account)?;
            let expected =
                central_api::ranked::SeatProof::from_sid(&super::sid_of(r.aliases[seat].0 + 64))
                    .ok()?;
            if r.assignment.decks[seat] != deck || proof != expected {
                return None;
            }
            r.claimed[seat] = true;
            Some(HostResponse::Assignment {
                assignment: r.assignment.clone(),
            })
        }
        HostRequest::Start {
            match_id,
            game,
            pools,
        } if match_id == r.assignment.match_id && r.claimed == [true, true] => {
            if r.assignment.game.is_some_and(|old| old != game) {
                return None;
            }
            assert!(
                pools
                    .iter()
                    .all(|pool| pool.len() == 1 && pool[0].copies == 60)
            );
            r.assignment.game = Some(game);
            let takes = r.start_takes;
            drop(held);
            std::thread::sleep(takes);
            Some(HostResponse::Done)
        }
        HostRequest::Finish {
            match_id,
            game,
            outcome,
        } if match_id == r.assignment.match_id && Some(game) == r.assignment.game => {
            r.attempts += 1;
            if r.attempts == 1 {
                return None;
            }
            assert!(r.finished.is_none_or(|old| old == outcome));
            if r.finished.is_none() {
                shared.history.lock().unwrap().finished.push(Finished {
                    game: Uuid::from_bytes(game),
                    keys: r.aliases.map(|(key, _)| key),
                    ai: r.ai_seats.unwrap_or(0),
                });
            }
            r.finished = Some(outcome);
            Some(HostResponse::Done)
        }
        HostRequest::Void { match_id } if match_id == r.assignment.match_id => {
            r.voided = Some(r.attempts);
            Some(HostResponse::Done)
        }
        HostRequest::AiSeats { match_id } if match_id == r.assignment.match_id => {
            r.ai_seats.map(|seats| HostResponse::AiSeats { seats })
        }
        _ => None,
    }
}
