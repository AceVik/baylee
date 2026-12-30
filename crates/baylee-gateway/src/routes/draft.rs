//! Account-owned draft pods. Packs never enter the public lobby. Only the
//! two frozen decks of a confirmed pairing cross into an ordinary game.

use std::{
    collections::BTreeSet,
    sync::Arc,
    time::{Duration, Instant},
};

use axum::{body::Bytes, extract::Path, http::header, response::IntoResponse};
use baylee_cards::draft::{DraftLobby, DraftRequest, DraftSets, DraftSource};
use baylee_draft::{Draft, draft_sets};
use baylee_protocol::social::TableBrief;
use parking_lot::Mutex;

use crate::{
    ErrorBody, HeaderMap, Json, Lobby, Shared, State, StatusCode, auth, authed, authed_session,
    closing::{ClosedTable, Closings},
    connection::Address,
    door, err, err_saying,
    social::Social,
};
use pod::{Player, Pod};

mod matches;
mod pod;
mod standings;
#[cfg(test)]
mod tests;

type Failure = (StatusCode, Json<ErrorBody>);
const PRIVATE: [(header::HeaderName, &str); 1] = [(header::CACHE_CONTROL, "private, no-store")];
const MAX_PODS: usize = 128;
static DEALS: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(4);

/// Whenever both locks are needed, acquire the pods before the game lobby.
/// No network, database access or pack generation while holding either.
pub(crate) struct Host {
    pods: Mutex<Vec<Pod>>,
    /// The list of sets, with the blocked cards it was made under. Held
    /// while the list is made, so a crowd that asks at once makes it once.
    sets: tokio::sync::Mutex<Option<(BTreeSet<u32>, Arc<DraftSets>)>>,
    requests: auth::RateLimiter,
}

impl Default for Host {
    fn default() -> Self {
        Self {
            pods: Mutex::default(),
            sets: tokio::sync::Mutex::default(),
            requests: auth::RateLimiter::new(Duration::from_secs(10), 60),
        }
    }
}

/// A draft as an administrator sees it.
pub(crate) struct Shown {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) locked: bool,
    pub(crate) started: bool,
    pub(crate) created: u64,
    /// What it opens, if that has a name.
    pub(crate) opens: Option<String>,
    /// How many chairs it has.
    pub(crate) chairs: usize,
    /// The accounts in the first of them. The house has the chair of a player
    /// who is `None`.
    pub(crate) players: Vec<Option<String>>,
}

impl Host {
    /// Ends the drafts that lasted too long, and the invites to them.
    pub(crate) fn expire(&self, social: &Social, now: u64) {
        expire(&mut self.pods.lock(), social, now);
    }

    /// Their invites go with the accounts (`Social::forget`).
    pub(crate) fn forget(&self, accounts: &[String], now: u64) {
        self.pods.lock().retain_mut(|pod| {
            for id in accounts {
                if let Some(seat) = pod.seat(id) {
                    pod.leave(seat, now);
                }
            }
            !pod.empty()
        });
    }

    /// The waiting draft `id` as `account`, who sits in it, invites to it, and
    /// what it opens. `None` for everybody else, and without a free seat.
    pub(crate) fn invitable(
        &self,
        id: &str,
        account: &str,
    ) -> Option<(TableBrief, Option<String>)> {
        let now = auth::now_secs();
        let pods = self.pods.lock();
        pods.iter()
            .find(|pod| pod.id == id && !pod.expired(now))
            .filter(|pod| pod.open() && pod.seat(account).is_some())
            .map(Pod::brief)
    }

    /// Every draft, for an administrator: those that wait and those that go on.
    pub(crate) fn shown(&self) -> Vec<Shown> {
        let now = auth::now_secs();
        let pods = self.pods.lock();
        pods.iter()
            .filter(|pod| !pod.expired(now))
            .map(Pod::shown)
            .collect()
    }

    /// Whether `account` sits in the draft `id`; `None` for no such draft.
    pub(crate) fn seats(&self, id: &str, account: &str) -> Option<bool> {
        let pods = self.pods.lock();
        let pod = pods.iter().find(|pod| pod.id == id)?;
        Some(pod.seat(account).is_some())
    }

    /// Whether `one` and `other` sit in the same draft.
    pub(crate) fn together(&self, one: &str, other: &str) -> bool {
        let pods = self.pods.lock();
        pods.iter()
            .any(|pod| pod.seat(one).is_some() && pod.seat(other).is_some())
    }

    /// The draft `account` sits in.
    pub(crate) fn at(&self, account: &str) -> Option<String> {
        let pods = self.pods.lock();
        let pod = pods.iter().find(|pod| pod.seat(account).is_some())?;
        Some(pod.id.clone())
    }

    /// Takes the draft `id` away, whether it waits or goes on, and tells who
    /// sits in it why. The answer is the games its players are in, which run on
    /// without it; `None` for no such draft.
    pub(crate) fn close(&self, id: &str, reason: &str, closings: &Closings) -> Option<Vec<String>> {
        let mut pods = self.pods.lock();
        let at = pods.iter().position(|pod| pod.id == id)?;
        let pod = pods.remove(at);
        let shown = pod.shown();
        let table = ClosedTable {
            id: shown.id,
            name: shown.name,
            reason: reason.to_owned(),
        };
        closings.note(table, shown.players.into_iter().flatten().collect());
        let mut games: Vec<String> = pod.round.games.into_iter().flatten().collect();
        games.sort_unstable();
        games.dedup();
        Some(games)
    }

    /// Whether `game` is a match of a draft. Call without the lobby lock.
    pub(crate) fn holds(&self, game: &str) -> bool {
        let pods = self.pods.lock();
        pods.iter()
            .flat_map(|pod| pod.round.games.iter().flatten())
            .any(|id| id == game)
    }

    /// The engine named the winners of a game. One of a draft is over in the
    /// lobby before anybody can read its result here: whoever has read it asks
    /// for the next round, and the round moves on only from a game that is over.
    /// Call without the lobby lock.
    pub(crate) fn ended(&self, lobby: &Mutex<Lobby>, game: &str, winners: &[u32]) {
        let mut pods = self.pods.lock();
        if pods.iter_mut().any(|pod| pod.ended(game, winners))
            && let Some(game) = lobby.lock().games.get_mut(game)
        {
            game.finish(auth::now_secs());
        }
    }

    fn admit(&self, account: &str) -> Result<(), Failure> {
        if self.requests.allow(account) {
            Ok(())
        } else {
            Err(err(
                StatusCode::TOO_MANY_REQUESTS,
                "too many draft requests",
            ))
        }
    }

    fn snapshot(&self, state: &Shared, account: &str) -> DraftLobby {
        let now = auth::now_secs();
        let mut pods = self.pods.lock();
        expire(&mut pods, &state.social, now);
        let mut result = DraftLobby {
            doors: true,
            ..DraftLobby::default()
        };
        for pod in pods.iter_mut() {
            if let Some(seat) = pod.seat(account) {
                pod.tick(now);
                let lobby = state.lobby.lock();
                pod.advance(&lobby, now);
                result.current = Some(pod.table(seat, &lobby, now));
            } else if pod.open() {
                result.rooms.push(pod.room());
            }
        }
        result
    }
}

fn expire(pods: &mut Vec<Pod>, social: &Social, now: u64) {
    for over in pods.extract_if(.., |pod| pod.expired(now)) {
        let tell = social.invites.lock().close_started(&over.id);
        social.tell(tell);
    }
}

/// @route GET /lobby/draft
/// @scope public
/// @summary Discover open drafts and recover the caller's own seat
/// @description Returns `DraftLobby` with open rooms and the signed-in player's
/// private draft table. Reconnecting with the same account recovers their pack,
/// pool, registration and current game. A gateway restart ends every draft: the
/// answer then has no `current`.
/// @tag Lobby
/// @security bearer
/// @insert `SessionRefusals`
/// @return 200: `$DraftLobby` "Rooms and the caller's own draft"
/// @return 429: `$ErrorBody` "Too many draft requests"
pub(crate) async fn list_drafts(
    State(state): State<Shared>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, Failure> {
    let account = authed(&state, &headers).await?;
    state.drafts.admit(&account)?;
    Ok((PRIVATE, Json(state.drafts.snapshot(&state, &account))))
}

/// @route GET /lobby/draft/sets
/// @scope public
/// @summary List every set a draft can open and what its packs hold
/// @description Returns `DraftSets`, newest set first. A set without missing
/// cards is opened with its real boosters, the others as Baylee packs. A card
/// blocked on this gateway counts as missing. Older gateways have no such
/// route and answer 404.
/// @tag Lobby
/// @security bearer
/// @insert `SessionRefusals`
/// @return 200: `$DraftSets` "The sets and their packs"
/// @return 429: `$ErrorBody` "Too many draft requests"
/// @return 503: `$ErrorBody` "The list could not be made"
pub(crate) async fn list_sets(
    State(state): State<Shared>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, Failure> {
    let account = authed(&state, &headers).await?;
    state.drafts.admit(&account)?;
    let blocked = blocked(&state);
    let mut known = state.drafts.sets.lock().await;
    if let Some((with, sets)) = &*known
        && *with == blocked
    {
        return Ok((PRIVATE, Json(Arc::clone(sets))));
    }
    let (blocked, sets) = tokio::task::spawn_blocking(move || {
        let mut sets = draft_sets(|card| !blocked.contains(&card.get()));
        sets.pick_seconds = pod::PICK as u32;
        sets.build_seconds = pod::BUILD as u32;
        (blocked, Arc::new(sets))
    })
    .await
    .map_err(|_| err(StatusCode::SERVICE_UNAVAILABLE, "draft sets unavailable"))?;
    *known = Some((blocked, Arc::clone(&sets)));
    Ok((PRIVATE, Json(sets)))
}

/// @route GET /lobby/draft/{id}/standings
/// @scope public
/// @summary Read the round robin of the caller's own draft
/// @description Returns `DraftStandings` with every chair's match in every
/// round, best chair first; equal results share a place. A draft this gateway
/// no longer holds answers 404: it ended with a restart, or its time ran out.
/// Older gateways have no such route.
/// @tag Lobby
/// @security bearer
/// @insert `SessionRefusals`
/// @return 200: `$DraftStandings` "The standings so far"
/// @return 404: `$ErrorBody` "Draft unavailable to this player"
/// @return 429: `$ErrorBody` "Too many draft requests"
pub(crate) async fn standings(
    State(state): State<Shared>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, Failure> {
    let account = authed(&state, &headers).await?;
    state.drafts.admit(&account)?;
    let now = auth::now_secs();
    let mut pods = state.drafts.pods.lock();
    let pod = pods
        .iter_mut()
        .find(|pod| pod.id == id && !pod.expired(now) && pod.seat(&account).is_some())
        .ok_or_else(missing)?;
    pod.tick(now);
    pod.advance(&state.lobby.lock(), now);
    Ok((PRIVATE, Json(pod.standings())))
}

/// @route POST /lobby/draft
/// @scope public
/// @summary Create, join, start or leave a draft, answer a pack or play a round
/// @description Send one `DraftRequest` with the room identifier after creation.
/// The server chooses the seat from the session. A confirmed match returns a
/// game identifier for the usual seat claim.
/// @tag Lobby
/// @security bearer
/// @insert `SessionRefusals`
/// @body `$DraftRequest` "One externally tagged draft command"
/// @return 200: `$DraftLobby` "The caller's refreshed draft lobby"
/// @return 400: `$ErrorBody` "Invalid source or request, or a password over 128 bytes"
/// @return 403: `$ErrorBody` "The draft is locked and the password wrong or missing (`wrong password`)"
/// @return 404: `$ErrorBody` "Draft unavailable to this player"
/// @return 409: `$ErrorBody` "Stale action or unavailable seat"
/// @return 429: `$ErrorBody` "Draft or game limit reached, or too many wrong passwords in five minutes: eight for this draft by this account, 32 from this address, or 96 for this draft"
/// @return 503: `$ErrorBody` "No engine or account store available"
pub(crate) async fn change_draft(
    State(state): State<Shared>,
    Address(address): Address,
    headers: HeaderMap,
    bytes: Bytes,
) -> Result<impl IntoResponse, Failure> {
    let session = authed_session(&state, &headers).await?;
    let (account, guest) = (session.account_id, session.guest);
    state.drafts.admit(&account)?;
    state.drafts.expire(&state.social, auth::now_secs());
    let request = serde_json::from_slice(&bytes)
        .map_err(|_| err(StatusCode::BAD_REQUEST, "invalid draft request"))?;
    match request {
        DraftRequest::Create {
            name,
            seats,
            source,
            password,
        } => {
            let lock = door::lock(&password)?;
            super::rooms::may_make_a_game(&state, &account)?;
            check_space(&state.drafts.pods.lock(), &account, guest)?;
            let (draft, product) = deal(&state, source, seats).await?;
            let host = player(&state, &account).await?;
            let mut pods = state.drafts.pods.lock();
            check_space(&pods, &account, guest)?;
            {
                let lobby = state.lobby.lock();
                super::participation::account(&lobby, &account, None)?;
                super::rooms::place_here(&state.settings, &lobby)?;
            }
            let mut pod = Pod::new(
                host,
                super::rooms::listed_name(&name),
                product,
                seats,
                draft,
                auth::now_secs(),
            );
            pod.lock = lock;
            pod.guest = guest;
            pods.push(pod);
        }
        DraftRequest::Join {
            id,
            password,
            invite,
        } => {
            let joining = player(&state, &account).await?;
            let mut pods = state.drafts.pods.lock();
            check_free(&pods, &account)?;
            super::participation::account(&state.lobby.lock(), &account, None)?;
            let now = auth::now_secs();
            let pod = pods
                .iter_mut()
                .find(|pod| pod.id == id && pod.open() && !pod.expired(now))
                .ok_or_else(missing)?;
            let asked = Instant::now();
            let invites = &state.social.invites;
            let invite = invite.filter(|invite| invites.lock().fits(invite, &account, &id, asked));
            door::pass(
                &state.door,
                &id,
                (&account, address.as_deref()),
                pod.lock.as_deref(),
                password.as_deref(),
                invite.is_some(),
            )?;
            pod.join(joining);
            drop(pods);
            let tell = invites
                .lock()
                .spend_joined(invite.as_deref(), &account, &id, asked);
            state.social.tell(tell);
        }
        request => apply(&state, &account, request)?,
    }
    Ok((PRIVATE, Json(state.drafts.snapshot(&state, &account))))
}

/// Cards this gateway keeps out of play now.
fn blocked(state: &Shared) -> BTreeSet<u32> {
    state
        .blocks
        .now_in_force(time::OffsetDateTime::now_utc())
        .into_iter()
        .map(|block| block.index)
        .collect()
}

fn missing() -> Failure {
    err(StatusCode::NOT_FOUND, "no such draft seat")
}

fn check_free(pods: &[Pod], account: &str) -> Result<(), Failure> {
    if pods.iter().any(|pod| pod.seat(account).is_some()) {
        return Err(err(StatusCode::CONFLICT, "leave your current draft first"));
    }
    Ok(())
}

/// Room for one more table of `account`'s. Guests' tables take up half of it
/// at most.
fn check_space(pods: &[Pod], account: &str, guest: bool) -> Result<(), Failure> {
    check_free(pods, account)?;
    let guests = || pods.iter().filter(|pod| pod.guest).count();
    if pods.len() >= MAX_PODS || (guest && guests() >= MAX_PODS / 2) {
        return Err(err(
            StatusCode::TOO_MANY_REQUESTS,
            "all draft tables are occupied",
        ));
    }
    Ok(())
}

async fn player(state: &Shared, account: &str) -> Result<Player, Failure> {
    let row = crate::store::account(&state.db, account)
        .await
        .map_err(|e| crate::db_down(&e))?
        .ok_or_else(missing)?;
    Ok(Player {
        account: row.id,
        handle: crate::handle::handle(&row.display_name, row.tag),
    })
}

/// Validate and shuffle once before advertising the room. Keep neither
/// untrusted cube text nor the secret used to shuffle it in the lobby.
async fn deal(
    state: &Shared,
    source: DraftSource,
    seats: usize,
) -> Result<(Draft, baylee_cards::draft::DraftProduct), Failure> {
    if !(2..=8).contains(&seats) {
        return Err(err(StatusCode::BAD_REQUEST, "a pod seats two to eight"));
    }
    let slot = DEALS
        .try_acquire()
        .map_err(|_| err(StatusCode::TOO_MANY_REQUESTS, "all dealers busy"))?;
    let blocked = blocked(state);
    tokio::task::spawn_blocking(move || {
        let _slot = slot;
        let seats = vec![false; seats];
        Draft::new_filtered(&source, seats, auth::new_game_seed, |card| {
            !blocked.contains(&card.get())
        })
        .map(|draft| {
            let product = draft.product(&source);
            (draft, product)
        })
    })
    .await
    .map_err(|_| err(StatusCode::SERVICE_UNAVAILABLE, "draft dealer unavailable"))?
    .map_err(|reason| err_saying(StatusCode::BAD_REQUEST, reason))
}

fn apply(state: &Shared, account: &str, request: DraftRequest) -> Result<(), Failure> {
    let id = match &request {
        DraftRequest::Start { id }
        | DraftRequest::Leave { id }
        | DraftRequest::Act { id, .. }
        | DraftRequest::Play { id, .. } => id,
        DraftRequest::Create { .. } | DraftRequest::Join { .. } => return Err(missing()),
    };
    let now = auth::now_secs();
    let mut pods = state.drafts.pods.lock();
    let pod = pods
        .iter_mut()
        .find(|pod| pod.id == *id && !pod.expired(now))
        .ok_or_else(missing)?;
    let seat = pod.seat(account).ok_or_else(missing)?;
    pod.tick(now);
    match request {
        DraftRequest::Start { .. } => {
            pod.start(seat, now)?;
            let tell = state.social.invites.lock().close_started(&pod.id);
            state.social.tell(tell);
        }
        DraftRequest::Leave { id } => {
            pod.leave(seat, now);
            pods.retain(|pod| !pod.empty());
            // An empty one has no others: whoever left before took theirs.
            state.social.close_invites_of(&id, account);
        }
        DraftRequest::Act { action, .. } => pod.act(seat, action, now)?,
        DraftRequest::Play { round, .. } => {
            pod.advance(&state.lobby.lock(), now);
            pod.play(state, seat, round, now)?;
        }
        DraftRequest::Create { .. } | DraftRequest::Join { .. } => return Err(missing()),
    }
    Ok(())
}
