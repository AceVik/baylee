//! An administrator follows a running game unseen
//! (`docs/protocol/watching.md` §"Watching as an administrator").
//!
//! They are sent what a spectator is sent, the engine's public stream, and,
//! when their socket asks for it, what the table hides (`hidden.rs`): the hands,
//! the libraries, the sideboards and what lies face down. No question and no
//! chat. The owner allows this for administrators alone (25.12.2026), so it
//! takes everything the socket itself takes, and before each frame of hidden
//! cards their having no chair in the game is looked at again. It is off unless
//! the operator switches it on (`BAYLEE_ADMIN_WATCH_EVERYTHING=on`), and whoever
//! was shown it takes no chair at that table afterwards
//! ([`lobby::LobbyGame::refuse_who_saw`]). Nobody is told:
//! the count in the listing and at the table, the friends' list, presence and
//! the log say what they would say without them, and the engine is told apart
//! from the spectators so that no frame to anybody else changes
//! (`SpectatorsChanged.unseen`).
//!
//! The right is asked for twice, when the ticket is bought and at the
//! socket's door, and the socket ends with it: at once when Central revokes
//! the session, and at the latest [`crate::manage::PROOF_LASTS`] after Central
//! last vouched for it. A watcher who stops reading does not outlast it: what
//! they are sent waits [`SEND_WITHIN`] and no longer.
//!
//! The operator can switch it off (`BAYLEE_ADMIN_WATCH=off`): then no ticket is
//! given, so no socket opens. Following a game is a reading and is not logged
//! (owner, 18.12.2026).

use super::hidden::Hidden;
use super::{engine_ready, tell_engine};
use crate::routes::seat_socket::{
    MAX_SEAT_FRAME, PLAYER_READ_BUFFER, close_over_count, refuse_seat, table_protocol,
};
use crate::routes::tickets::WatchParams;
use crate::{
    ErrorBody, Json, LobbyState, Message, Mutex, RecvError, Shared, StatusCode, TICKET_REFUSED,
    WebSocket, WebSocketUpgrade, err, lobby, seatrate,
};
use std::sync::Arc;

/// How many games one administrator may follow at once.
const PER_ADMINISTRATOR: usize = 2;
/// How many administrators may follow one game at once.
const PER_GAME: usize = 2;
/// How many such sockets the gateway serves at once. The engine sends each
/// the public table of a game it might otherwise tell to nobody.
const PER_GATEWAY: usize = 8;

/// How long a frame may wait for a watcher who does not read.
const SEND_WITHIN: std::time::Duration = std::time::Duration::from_secs(5);

/// The engine link from which a game keeps the unseen apart
/// (`baylee_protocol::ENGINE_LINK`).
const LINK: u32 = 2;
/// The engine link from which a game can send them the hidden cards.
const EVERYTHING: u32 = 3;

/// Why an administrator may not follow a game, or not end it.
/// @openapi enum: [switched_off, not_playing, starting, before_update, seated, two_hosts, own_rules]
#[expect(clippy::doc_markdown, reason = "OpenAPI literal wire values")]
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Barred {
    /// This gateway lets nobody follow a game unseen (`BAYLEE_ADMIN_WATCH`).
    SwitchedOff,
    /// It is not being played.
    NotPlaying,
    /// Its engine has not come yet.
    Starting,
    /// It began before the update that lets an engine keep the unseen apart.
    BeforeUpdate,
    /// The administrator plays in it, a seat of it plays for them, or it is a
    /// pairing of the draft they are in.
    Seated,
    /// A ranked match on two hosts.
    TwoHosts,
    /// An Adventure encounter, a Tower run or a challenge, whose watching has
    /// rules of its own.
    OwnRules,
}

impl Barred {
    /// The sentence an answer says it with.
    pub(crate) const fn saying(self) -> &'static str {
        match self {
            Self::SwitchedOff => "following a game unseen is switched off here",
            Self::NotPlaying => "that table is not being played",
            Self::Starting => "that game is still starting",
            Self::BeforeUpdate => "that game started before the update and cannot be followed",
            Self::Seated => "you sit at that table or are in its draft",
            Self::TwoHosts => "that match runs on two hosts",
            Self::OwnRules => "that is not done from here at a game of that kind",
        }
    }
}

/// Whether `account` has a seat in `game`, a seat plays for them, or they are in
/// the draft it is a pairing of: they meet its players next, with the same
/// decks. A seat keeps counting after its player lost, and a draft after its
/// player left it: they are still at the table.
pub(crate) fn seated(game: &lobby::LobbyGame, account: &str) -> bool {
    game.pod.iter().any(|player| player == account)
        || game.seats.iter().any(|seat| {
            seat.account_id.as_deref() == Some(account)
                || seat.delegate.as_ref().is_some_and(|d| d.by == account)
        })
}

/// Why the administrator `account` may not follow `game`; `None` when they may.
pub(crate) fn barred(game: &lobby::LobbyGame, account: &str) -> Option<Barred> {
    if game.state != LobbyState::Playing {
        Some(Barred::NotPlaying)
    } else if seated(game, account) {
        Some(Barred::Seated)
    } else if crate::moderation::two_hosts(game) {
        Some(Barred::TwoHosts)
    } else if game.world.is_some() || game.is_tower() || game.challenge.is_some() {
        Some(Barred::OwnRules)
    } else if game.engine.is_none() {
        Some(Barred::Starting)
    } else if game.engine_link < LINK {
        Some(Barred::BeforeUpdate)
    } else {
        None
    }
}

/// One of the unseen at one game.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct UnseenWatcher {
    /// Their account at Central.
    pub(crate) account: String,
    /// Whether they are shown what the table hides.
    pub(crate) everything: bool,
}

/// Why a watcher of a game is shown what a spectator sees and no more.
/// @openapi enum: [switched_off, before_update]
#[expect(clippy::doc_markdown, reason = "OpenAPI literal wire values")]
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Withheld {
    /// The operator has not switched the hidden cards on
    /// (`BAYLEE_ADMIN_WATCH_EVERYTHING`).
    SwitchedOff,
    /// Its engine is one of before the update that lets it send them.
    BeforeUpdate,
}

/// Why the hidden cards of `game` are kept from its watchers; `None` when they
/// may have them. `switched_on` is what the operator said.
pub(crate) const fn withheld(game: &lobby::LobbyGame, switched_on: bool) -> Option<Withheld> {
    if !switched_on {
        Some(Withheld::SwitchedOff)
    } else if game.engine_link < EVERYTHING {
        Some(Withheld::BeforeUpdate)
    } else {
        None
    }
}

/// How many of `game`'s unseen watchers are shown what the table hides.
pub(super) fn everything(game: &lobby::LobbyGame) -> u32 {
    let shown = game.unseen.iter().filter(|watcher| watcher.everything);
    u32::try_from(shown.count()).unwrap_or(u32::MAX)
}

/// A place among a game's unseen watchers. Dropping it, however its socket
/// ended, takes the watcher out and tells the engine.
struct Place {
    lobby: Arc<Mutex<lobby::Lobby>>,
    game_id: String,
    watcher: UnseenWatcher,
}

impl Place {
    /// Takes one, or says why there is none. `everything` is what they asked
    /// for; the operator has to have `switched_on` that anybody is shown it, and
    /// the engine has to be able to send it. This is the word that counts: the
    /// engine sends the hidden cards only while a watcher here has it.
    fn take(
        tables: &Arc<Mutex<lobby::Lobby>>,
        game_id: &str,
        account: &str,
        everything: bool,
        switched_on: bool,
    ) -> Result<Self, (StatusCode, Json<ErrorBody>)> {
        let mut lobby = tables.lock();
        room(&lobby, game_id, account)?;
        let game = lobby
            .games
            .get_mut(game_id)
            .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such game"))?;
        let watcher = UnseenWatcher {
            account: account.to_owned(),
            everything: everything && withheld(game, switched_on).is_none(),
        };
        if watcher.everything {
            game.saw_everything.insert(account.to_owned());
        }
        game.unseen.push(watcher.clone());
        Ok(Self {
            lobby: Arc::clone(tables),
            game_id: game_id.to_owned(),
            watcher,
        })
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let mut lobby = self.lobby.lock();
        if let Some(game) = lobby.games.get_mut(&self.game_id)
            && let Some(at) = game.unseen.iter().position(|held| *held == self.watcher)
        {
            game.unseen.swap_remove(at);
            tell_engine(game, false, false);
        }
    }
}

/// Whether `account` may follow `game_id` now and there is a place for it.
pub(crate) fn room(
    lobby: &lobby::Lobby,
    game_id: &str,
    account: &str,
) -> Result<(), (StatusCode, Json<ErrorBody>)> {
    let game = lobby
        .games
        .get(game_id)
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such game"))?;
    if let Some(why) = barred(game, account) {
        return Err(err(StatusCode::CONFLICT, why.saying()));
    }
    let (mut all, mut own) = (0, 0);
    for watcher in lobby.games.values().flat_map(|game| &game.unseen) {
        all += 1;
        own += usize::from(watcher.account == account);
    }
    if game.unseen.len() >= PER_GAME || own >= PER_ADMINISTRATOR || all >= PER_GATEWAY {
        return Err(err(
            StatusCode::TOO_MANY_REQUESTS,
            "too many games are being followed",
        ));
    }
    Ok(())
}

/// The door of `/games/{id}/watch` for a ticket bought at `/manage`: the
/// session behind it is asked for again, as it stands now.
pub(super) async fn open(
    state: Shared,
    game_id: String,
    params: &WatchParams,
    session: &[u8],
    ws: WebSocketUpgrade,
) -> Result<axum::response::Response, (StatusCode, Json<ErrorBody>)> {
    let live = state
        .sessions
        .get(session, crate::sessions::now())
        .ok_or_else(|| err(StatusCode::UNAUTHORIZED, TICKET_REFUSED))?;
    let admin = crate::central::administrator(&state, live)
        .await
        .map_err(|status| err(status, TICKET_REFUSED))?
        .filter(crate::manage::vouched)
        .ok_or_else(|| err(StatusCode::UNAUTHORIZED, TICKET_REFUSED))?;
    let protocol = params.protocol;
    let table = table_protocol(&state, &game_id);
    if let Some(why) = baylee_protocol::table_refusal("This client", protocol, table)
        .or_else(|| crate::routes::game_types::socket_refusal(&state, &game_id, &params.game_types))
    {
        return Ok(ws.on_upgrade(move |socket| refuse_seat(socket, why, protocol, table)));
    }
    let place = Place::take(
        &state.lobby,
        &game_id,
        admin.live.account(),
        params.everything,
        state.manage.shows_everything(),
    )?;
    Ok(ws
        .max_message_size(MAX_SEAT_FRAME)
        .max_frame_size(MAX_SEAT_FRAME)
        .read_buffer_size(PLAYER_READ_BUFFER)
        .on_upgrade(move |socket| run(place, admin, socket)))
}

/// Sends `first` and what is queued behind it, for as long as the session stands
/// and no longer than [`SEND_WITHIN`]. Says whether they fell behind the
/// stream; `None` when the socket is to close.
async fn hand_over<S: futures_util::Sink<Message> + Unpin>(
    socket: &mut S,
    first: bytes::Bytes,
    rx: &mut tokio::sync::broadcast::Receiver<bytes::Bytes>,
    live: &crate::sessions::Live,
) -> Option<bool> {
    let sent = crate::routes::seat_socket::send_broadcast_batch(socket, first, rx);
    let behind = in_time(sent, live).await?.ok()?;
    Some(behind.is_some())
}

/// What `sending` came to, for as long as the session stands and no longer than
/// [`SEND_WITHIN`].
async fn in_time<T>(sending: impl Future<Output = T>, live: &crate::sessions::Live) -> Option<T> {
    tokio::select! {
        biased;
        _ = live.ended() => None,
        sent = tokio::time::timeout(SEND_WITHIN, sending) => sent.ok(),
    }
}

/// Sends one frame of hidden cards, if `allowed` still says so at that moment.
/// Says whether the socket goes on.
async fn show<S: futures_util::Sink<Message> + Unpin>(
    socket: &mut S,
    frame: Hidden,
    live: &crate::sessions::Live,
    allowed: impl FnOnce() -> bool,
) -> bool {
    use futures_util::SinkExt as _;
    allowed()
        && matches!(
            in_time(socket.send(frame.into_message()), live).await,
            Some(Ok(()))
        )
}

/// Whether hidden cards may go to this watcher now: Central vouches for them and
/// they have no chair in the game, looked at for every frame. A chair taken a
/// moment ago is not left to the recheck.
fn may_be_shown(place: &Place, admin: &crate::central::Administrator) -> bool {
    crate::manage::vouched(admin) && !sits_there(place)
}

/// Whether the watcher has a chair in the game they follow, or there is no such
/// game any more.
fn sits_there(place: &Place) -> bool {
    place
        .lobby
        .lock()
        .games
        .get(&place.game_id)
        .is_none_or(|game| seated(game, &place.watcher.account))
}

/// One unseen watcher's socket: the public stream out and, when they asked for
/// everything, the hidden cards beside it. Nothing in.
async fn run(place: Place, admin: crate::central::Administrator, mut socket: WebSocket) {
    let live = Arc::clone(&admin.live);
    let subscribed = {
        let lobby = place.lobby.lock();
        lobby.games.get(&place.game_id).map(|game| {
            (
                game.unseen_outbox.subscribe(),
                game.hidden_outbox.subscribe(),
                game.ready.subscribe(),
            )
        })
    };
    let Some((mut rx, mut hidden, mut ready)) = subscribed else {
        return;
    };
    if !engine_ready(&mut ready).await {
        return;
    }
    // Subscribed before the engine hears of us, so the table it answers with
    // is not missed.
    let catch_up = || {
        if let Some(game) = place.lobby.lock().games.get(&place.game_id) {
            tell_engine(game, false, true);
        }
    };
    catch_up();
    let mut recheck = tokio::time::interval(std::time::Duration::from_secs(5));
    let mut allowance =
        seatrate::Allowance::new(std::time::Instant::now(), seatrate::RATE, seatrate::BURST);
    let mut over = false;
    loop {
        tokio::select! {
            biased;
            _ = live.ended() => break,
            // A model may have been given a seat to play for them since.
            _ = recheck.tick() => if !may_be_shown(&place, &admin) { break; },
            frame = socket.recv() => match frame {
                // Nothing they send reaches the game.
                Some(Ok(_)) if allowance.admit(std::time::Instant::now()) => {}
                Some(Ok(_)) => {
                    over = true;
                    break;
                }
                Some(Err(_)) | None => break,
            },
            update = rx.recv() => {
                let behind = match update {
                    Ok(bytes) => {
                        if !crate::manage::vouched(&admin) { break; }
                        let Some(behind) = hand_over(&mut socket, bytes, &mut rx, &live).await
                        else {
                            break;
                        };
                        behind
                    }
                    Err(RecvError::Lagged(_)) => true,
                    Err(RecvError::Closed) => break,
                };
                if behind { catch_up(); }
            },
            update = hidden.recv(), if place.watcher.everything => match update {
                Ok(frame) => {
                    if !show(&mut socket, frame, &live, || may_be_shown(&place, &admin)).await {
                        break;
                    }
                }
                Err(RecvError::Lagged(_)) => catch_up(),
                Err(RecvError::Closed) => break,
            },
            ended = ready.changed() => if ended.is_err() || !*ready.borrow() { break; }
        }
    }
    // Out of the game before the farewell, which a peer may let wait.
    drop(place);
    let vouched = crate::manage::vouched(&admin);
    if over && vouched {
        close_over_count(&mut socket).await;
        return;
    }
    let farewell = (!vouched).then(|| axum::extract::ws::CloseFrame {
        code: baylee_protocol::refusal::REFUSAL_CLOSE,
        reason: live.refusal_code().into(),
    });
    let _ = tokio::time::timeout(
        std::time::Duration::from_secs(1),
        socket.send(Message::Close(farewell)),
    )
    .await;
}

#[cfg(test)]
mod tests;
