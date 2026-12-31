//! The lobby: open games and seat bindings.
//!
//! A lobby game becomes a *running* game once its seats are filled: the
//! gateway asks an agent to start an engine for it, that engine dials back,
//! and from then on the gateway only routes. Seat tokens (256-bit, stored
//! hashed) bind a websocket to exactly one seat of one account; the engine
//! token does the same for the one process allowed to play the game.

use crate::routes::watch::unseen::UnseenWatcher;
use baylee_core::preset::GamePreset;
use baylee_protocol::v1::Envelope;
use bytes::Bytes;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use tokio::sync::{broadcast, mpsc, watch};

pub(crate) mod giant;
pub(crate) mod lineup;
pub(crate) mod pool;
mod removal;
pub(crate) mod rules;
pub(crate) mod warnings;

pub(crate) use removal::NotRemoved;

/// Lobby state of a game.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum LobbyState {
    /// Waiting for a second seat.
    Waiting,
    /// Both seats filled; the game is running.
    Playing,
    /// Finished.
    Over,
}

/// What is meant to sit in a seat.
///
/// Separate from whether anyone *has*: a human seat with no account is a
/// chair waiting for someone, and an AI seat is filled the moment it is
/// configured. Collapsing the two would make "is this table full?" ask the
/// wrong question.
///
/// @description What a chair is for: a person (`human`), once one takes
/// it, or the house AI (`ai`), which fills it the moment it is configured.
/// @openapi
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SeatKind {
    /// A person, once one takes it.
    Human,
    /// The house AI, at a named difficulty.
    Ai,
}

/// Where a game stands with the copy of it this gateway keeps across its
/// restart (`keep`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Kept {
    /// Its record is whole: kept for as long as it is a game to keep
    /// (`keep::keepable`).
    #[default]
    Whole,
    /// Read back after a restart and not yet attached: its engine is
    /// ordered on the artifact its record names and is sent the stored
    /// record to resume from.
    Restored,
    /// Its record stopped being stored before the game ended (its bound, or
    /// a piece out of order): no longer the whole game, so not kept.
    Cut,
}

/// A seat in a lobby game.
#[derive(Clone, Debug)]
pub struct LobbySeat {
    /// Seat index.
    pub seat: usize,
    /// Whether this chair is for a person or for the AI.
    pub kind: SeatKind,
    /// The AI's difficulty profile, by the key `AIProfile::NAMED` lists.
    /// `None` for a human seat.
    pub ai: Option<String>,
    /// Account id when a human took the seat (`None` = AI or open).
    pub account_id: Option<String>,
    /// SHA-256 of the seat token (empty until issued).
    pub seat_token_hash: Option<String>,
    /// Retired MCP bearer, accepted only to retry a still-unconfirmed persistence write.
    pub(crate) mcp_retirement: Option<String>,
    /// Ephemeral offer, never persisted or inherited by a rematch.
    pub(crate) mcp_offer: Option<crate::chair::Proposal>,
    /// Only an uploaded MCP deck may be replaced by the agent. This ID
    /// is assigned by the gateway and never taken from an upload.
    pub(crate) mcp_upload: Option<String>,
    /// Central-backed session that authorized this capability. A newly authenticated
    /// device must reclaim the seat; an old capability never inherits the new session.
    pub central_session: Option<Vec<u8>>,
    /// Latest socket admission attempt; a delayed older attempt cannot attach later.
    pub(crate) socket_pending: Option<uuid::Uuid>,
    /// Socket currently announced to the engine. Only this owner may detach it.
    pub(crate) socket_owner: Option<uuid::Uuid>,
    /// When the last socket went, in seconds. `None` while one is there and
    /// before the first.
    pub(crate) socket_lost: Option<u64>,
    /// The authenticated engine confirmed this participation ended: loss,
    /// concession, or a house-held chair after every human stopped playing.
    /// A dropped connection alone never sets this.
    pub(crate) participation_ended: bool,
    /// The deck the seat plays.
    pub deck_name: String,
    /// The seat's full deck. Present once the seat has one — a human's own
    /// choice, or the deck the host gave an AI — and what the preset is built
    /// from when the game starts.
    pub deck: Option<crate::store::Deck>,
    /// The decks an AI's chair draws one of at the start (`pool.rs`): none,
    /// or two and more. While the room waits, `deck` is `None` beside a set;
    /// once the game runs it is the one that was drawn.
    pub(crate) pool: Vec<pool::Pooled>,
    /// The deck the seat bridge in this chair brought or uploaded itself,
    /// which it plays again once the host takes back the decks it chose.
    /// Goes with the bridge.
    pub(crate) brought: Option<Box<crate::store::Deck>>,
    /// Ephemeral check of this exact deck. Never persisted with the game.
    pub(crate) review: Option<Box<warnings::Review>>,
    /// Whether the room's list, chosen over this deck, would turn it away.
    /// It stays in its chair and is refused at its next ready; this is what
    /// tells the table so until then.
    pub off_list: bool,
    /// Whether the person in this chair has said they are ready.
    ///
    /// Separate from having a deck, because they answer different questions:
    /// a chair with a deck in it is *able* to play, and this is the player
    /// saying they want to. Before it existed a room started the instant the
    /// last deck was chosen, which meant a player who picked a deck to look
    /// at it was already in a game.
    pub said_ready: bool,
    /// Which team this chair plays for, or `None` for a chair that plays for
    /// itself.
    ///
    /// A property of the *chair*, not of whoever is sitting in it: it is the
    /// host's arrangement of the table, and it survives a player leaving so
    /// that a 2v2 stays a 2v2 while it waits for someone to take the empty
    /// seat back.
    pub team: Option<u8>,
    /// Where in the arrival order this player sits, for handing the room on.
    ///
    /// Not the seat index: chairs may be taken in any order, and "the next
    /// player who joined" is a question about time. `None` for an empty or
    /// AI chair.
    pub joined_seq: Option<u64>,
    /// A seat bridge its host handed this chair to (`chair.rs`), sitting
    /// here with no account of its own. Always with `account_id` `None`:
    /// every route that finds "the caller's chair" by account must keep
    /// finding the host's own, not this one.
    pub delegate: Option<Delegate>,
    /// A model a seat agent runs for this chair, ordered by the room's host
    /// (`seathost.rs`): pending until its bridge sits in the chair as the
    /// host's [`Delegate`], then beside it; or, with a `note`, the order
    /// that failed and left the chair open.
    pub hosted: Option<HostedChair>,
}

/// A hosted model ordered for a chair (`seathost.rs`, `docs/protocol.md`
/// §"Hosted language-model seats").
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct HostedChair {
    /// The gateway's order, which its chair ticket and its seat agent know.
    pub order: String,
    /// The seat agent running it.
    pub host: String,
    /// The profile's id.
    pub profile: String,
    /// What players see.
    pub label: String,
    /// Who the game data goes to.
    pub vendor: String,
    /// The model.
    pub model: String,
    /// Why the order failed, for a chair it left open; `None` while it
    /// stands.
    pub note: Option<String>,
}

impl HostedChair {
    /// Whether the order still stands (it has not failed).
    #[must_use]
    pub const fn standing(&self) -> bool {
        self.note.is_none()
    }
}

/// A seat bridge sitting in a chair on its host's word (`chair.rs`).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Delegate {
    /// Assigned by the MCP reservation route. Historic bridge names carry no authority.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) mcp: bool,
    /// The account that handed the chair over and answers for it: the
    /// game's record names it (`game_record_seat.delegated_by`), and the
    /// chair goes when that account leaves the room or is deleted.
    pub by: String,
    /// The name the chair sits under, as the bridge chose it (`LLM-…`),
    /// held to the display-name rule.
    pub name: String,
    /// Whether the bridge said its mind answered its check
    /// (`POST …/chair/ready`). Not undone by the host rearranging the table,
    /// as a person's `said_ready` is: it says the model can play, and the
    /// host says yes to the table by pressing Start.
    pub ready: bool,
    /// Whether the bridge sent its game's report (`POST …/chair/report`,
    /// `report.rs`): one a chair a game, given back when it did not go.
    pub reported: bool,
}

impl LobbySeat {
    /// An empty chair for a person.
    #[must_use]
    pub fn open(seat: usize) -> Self {
        Self {
            seat,
            kind: SeatKind::Human,
            ai: None,
            account_id: None,
            seat_token_hash: None,
            mcp_retirement: None,
            mcp_offer: None,
            mcp_upload: None,
            central_session: None,
            socket_pending: None,
            socket_owner: None,
            socket_lost: None,
            participation_ended: false,
            deck_name: String::new(),
            deck: None,
            pool: Vec::new(),
            brought: None,
            review: None,
            off_list: false,
            said_ready: false,
            team: None,
            joined_seq: None,
            delegate: None,
            hosted: None,
        }
    }

    /// Since when nobody has been at this chair of a game that began at
    /// `began`. `None` while its player is there.
    pub(crate) fn away_since(&self, began: u64) -> Option<u64> {
        self.socket_owner
            .is_none()
            .then(|| self.socket_lost.unwrap_or(began))
    }

    /// Every other source, including lab and previously assigned decks,
    /// defaults to protected. The house fallback has no deck row.
    pub(crate) fn mcp_deck_locked(&self) -> bool {
        !self.pool.is_empty()
            || self
                .deck
                .as_ref()
                .is_some_and(|deck| self.mcp_upload.as_ref() != Some(&deck.id))
    }

    /// Whether anybody sits here: a player, or a host's delegate, or a
    /// hosted model ordered for it and on its way.
    #[must_use]
    pub fn occupied(&self) -> bool {
        self.account_id.is_some()
            || self.delegate.is_some()
            || self.hosted.as_ref().is_some_and(HostedChair::standing)
    }

    /// Whether the seat is settled enough for the game to start: somebody is
    /// in it, they have something to play, they can reach the table, and they
    /// have said so.
    ///
    /// The third of those is the one that is not obvious. Every way of taking
    /// a chair issues its seat token in the same breath — creating a room,
    /// creating the one-tap game, joining — so a chair with an account and no
    /// token could not exist, and the check would have been noise. A rematch
    /// room is the first place it can: it copies the arrangement of a table
    /// that is over, and a token can only be minted into a reply to the
    /// player it belongs to. Such a chair is *reserved*, not taken, and a
    /// game that started on one would be a game its player could not open a
    /// socket to.
    ///
    /// A host's delegate is ready once its bridge says its mind answered
    /// (`Delegate::ready`), and stays so.
    #[must_use]
    pub fn ready(&self) -> bool {
        match self.kind {
            SeatKind::Human => {
                self.occupied()
                    && self.assigned()
                    && self.seat_token_hash.is_some()
                    && self
                        .delegate
                        .as_ref()
                        .map_or(self.said_ready, |delegate| delegate.ready)
            }
            // An AI the host gave no deck plays the house deck, so there is
            // nothing left to wait for.
            SeatKind::Ai => true,
        }
    }

    /// A person with no personal deck. Outside Same deck and the dedicated
    /// competitions this identifies a match whose decks belong to its pod.
    #[must_use]
    pub fn drafted(&self) -> bool {
        self.kind == SeatKind::Human && self.account_id.is_some() && self.deck.is_none()
    }

    /// Empties the chair, keeping only which chair it is.
    ///
    /// A seat is reset in three places — a player leaving, the host turning a
    /// chair over to the AI, and a chair turned back to a human — and each
    /// one that forgot a field left something of the last occupant behind.
    pub fn vacate(&mut self) {
        let team = self.team;
        *self = Self::open(self.seat);
        // The team is the table's shape, which nobody changed by standing up.
        self.team = team;
    }

    /// The decks here that are `account_id`'s stop naming it: the house plays
    /// its guest's own deck outside Commander, and an AI or a bridge what its
    /// host lent. The chair plays on with the cards.
    fn forget_owner(&mut self, account_id: &str) {
        let unname = |deck: &mut crate::store::Deck| {
            GONE_OWNER.clone_into(&mut deck.account_id);
            deck.description = None;
            deck.origin = None;
        };
        let decks = self.deck.iter_mut().chain(self.brought.as_deref_mut());
        decks
            .filter(|deck| deck.account_id == account_id)
            .for_each(unname);
        for one in &mut self.pool {
            if one.deck.account_id == account_id {
                let mut deck = crate::store::Deck::clone(&one.deck);
                unname(&mut deck);
                one.deck = deck.into();
            }
        }
    }

    /// The same chair at the next table: who was in it, what they brought,
    /// and which side they played for.
    ///
    /// The mirror of [`LobbySeat::vacate`] and the same trap — a field
    /// forgotten here carries something of the finished game into the new
    /// one. Capabilities, session/socket ownership and readiness name this game
    /// alone; a player claims fresh authority at the next table.
    ///
    /// A host's delegate does not travel at all: its bridge plays one game
    /// and is gone, and nothing could claim the chair for it at the next
    /// table. The chair waits open, on its side, for the host to seat
    /// another, and keeps the set the host gave it.
    ///
    /// A set travels and the deck drawn from it does not: the next table
    /// draws again.
    #[must_use]
    pub fn again(&self) -> Self {
        if self.delegate.is_some() || self.hosted.is_some() {
            let mut open = self.clone();
            open.vacate_beside_the_set();
            return open;
        }
        Self {
            deck: self.deck.clone().filter(|_| self.pool.is_empty()),
            seat_token_hash: None,
            review: None,
            mcp_retirement: None,
            mcp_offer: None,
            mcp_upload: None,
            central_session: None,
            socket_pending: None,
            socket_owner: None,
            socket_lost: None,
            participation_ended: false,
            said_ready: false,
            ..self.clone()
        }
    }
}

/// The gateway's end of one engine process.
///
/// Everything the gateway has to say to a game goes down this channel, so a
/// game with no link is a game nobody can play — which is exactly what a seat
/// socket waits for before it announces itself.
pub type EngineLink = mpsc::UnboundedSender<Envelope>;

/// How many frames one seat's socket may fall behind before it is resynced
/// rather than fed the gap. Per seat: the game-wide channel before
/// [`LobbyGame::outboxes`] held 256 for every seat together, so a duel's
/// seat had about this many of its own.
pub const OUTBOX_DEPTH: usize = 128;

/// Whose a deck at a table is once its owner's account is gone. Not empty: a
/// deck of nobody's is the shared shelf's, whose lists everyone may read.
const GONE_OWNER: &str = "gone";

/// How long after a game's end its record may still be on its way to the
/// store ([`Lobby::unsettled`]).
const SETTLES_WITHIN_SECS: u64 = 60;

/// The list a room is held to, as the room holds it: its own copy, read from
/// the store while the room waits and fixed as the game starts
/// (`docs/banlists-and-formats.md`). A copy, so the owner deleting the list
/// or closing the account takes nothing from a room, and so a list's cards
/// reach those at the table without anyone reading the owner's list.
#[derive(Clone, Debug)]
pub struct RoomList {
    /// The list's id in the store.
    pub id: uuid::Uuid,
    /// The list and its cards, as those at the table may read them. `mine`
    /// is always false here: whose it is stays the store's.
    pub body: std::sync::Arc<baylee_cardtext::ListBody>,
    /// What it says, as a check reads it.
    pub rules: std::sync::Arc<baylee_cardtext::ListRules>,
}

/// Two copies of one version of a list say the same.
impl PartialEq for RoomList {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.body.row.version == other.body.row.version
    }
}

impl RoomList {
    /// A copy of `list` as a room holds it.
    #[must_use]
    pub fn of(id: uuid::Uuid, body: baylee_cardtext::ListBody) -> Self {
        let rules = body.rules();
        Self {
            id,
            body: std::sync::Arc::new(body),
            rules: std::sync::Arc::new(rules),
        }
    }
}

/// A lobby game.
pub struct LobbyGame {
    /// Participant-only cosmetic presentations for this running casual game.
    pub(crate) event_looks: crate::routes::event_looks::Looks,
    /// Present only on a two-account table admitted by Central.
    pub(crate) ranked: Option<crate::ranked::Binding>,
    /// Present only on a lab table (`lab.rs`): its format and seed, never in
    /// a view.
    pub(crate) lab: Option<Box<crate::lab::LabTable>>,
    /// Private Adventure table. Only its realm can initiate another encounter.
    pub(crate) world: Option<crate::world::duel::Binding>,
    /// Private Central attempt; never included in room listings or game views.
    pub(crate) challenge: Option<[u8; 16]>,
    /// Public task identity, carried only in its player's authenticated seat grant.
    pub(crate) challenge_task: Option<[u8; 16]>,
    pub(crate) challenge_executor: Option<String>,
    /// Exact artifact reserved before an engine sees the private game setup.
    pub(crate) execution: Option<baylee_protocol::execution::Identity>,
    /// The ordered writer is still committing this game's authoritative outcome.
    pub(crate) record_finalizing: bool,
    /// Where the game stands with the copy this gateway keeps across its
    /// restart (`keep`, `docs/proposals/games-survive-restarts.md`).
    pub(crate) kept: Kept,
    /// A restored game's preset as its record's header holds it, written by
    /// the engine build that plays it: what that engine is sent again, byte
    /// for byte, since this build's `GamePreset` may write fields an older
    /// one refuses. Let go once the engine has it.
    pub(crate) resume_preset: Option<Box<serde_json::value::RawValue>>,
    /// Game id (`UUIDv7`).
    pub id: String,
    /// State.
    pub state: LobbyState,
    /// The account that opened the room and configures it. `None` for the
    /// two-seat tables that predate rooms.
    pub host: Option<String>,
    /// What the host called the table. Empty is fine; the list falls back to
    /// the host's name.
    pub name: String,
    /// Seats, in turn order. Two or more.
    pub seats: Vec<LobbySeat>,
    /// Ephemeral waiting-room seat assignments. Never travels to a rematch.
    pub(crate) places: baylee_protocol::seating::SeatLayout,
    /// Display names for this room only. Never copied into the engine preset.
    pub(crate) team_names: baylee_protocol::seating::TeamNames,
    /// Whom the host removed from it (`removal.rs`).
    pub(crate) removals: removal::Removals,
    /// The preset the engine is asked to build the game from (present once
    /// both seats are decided).
    pub preset: Option<GamePreset>,
    /// The clock this table plays at, chosen when the room was opened.
    ///
    /// Kept on the room rather than only in the preset because a room has no
    /// preset until it starts — the listing has to be able to say what pace a
    /// table plays at while a player is still deciding whether to sit down.
    pub house_rules: baylee_core::preset::HouseRules,
    /// The custom starting state, visible to every participant.
    pub setup: baylee_core::preset::RoomSetup,
    /// What a deck is held to here. While the room waits its lists are read
    /// again before every check; from the moment the game starts they stay
    /// the versions the decks passed, so neither a refresh nor an edit can
    /// reach a running game.
    pub rules: rules::RoomRules,
    /// SHA-256 of the token the engine proves itself with. One game's worth
    /// of authority: it is issued when the engine is ordered and is useless
    /// for anything but attaching to this game.
    pub engine_token_hash: Option<String>,
    /// A protected engine incarnation has its own agent job ID across replays.
    pub(crate) engine_job: Option<String>,
    /// The agent that was asked to run this game, so the gateway knows who to
    /// tell when it is over.
    pub agent_id: Option<String>,
    /// Whether that agent came in on this machine's unix socket
    /// (`BAYLEE_UNIX_SOCKET`). Kept on the game rather than read off the
    /// agent so assignment provenance survives connection cleanup. A graceful
    /// deploy drains these games before stopping their owner.
    pub engine_local: bool,
    /// The engine process, once it has dialled in.
    pub engine: Option<EngineLink>,
    /// The engine link that process speaks (`EngineHello.link`).
    pub engine_link: u32,
    /// That process's id, from its hello, kept only when the engine runs on
    /// this machine (`engine_local`): the server metrics read its CPU and
    /// memory off `/proc` for the admin console (`metrics.rs`). A pid on
    /// another machine names nothing here, so it is not kept.
    pub engine_pid: Option<u32>,
    /// What passes through this game, counted (`metrics/traffic.rs`).
    pub traffic: std::sync::Arc<crate::metrics::Traffic>,
    /// Flips to true when an engine is attached. A seat socket may open the
    /// moment the lobby says "playing", which is before the engine exists;
    /// this is what it waits on rather than polling.
    pub ready: watch::Sender<bool>,
    /// What the engine says to each seat, one channel per chair: every
    /// encoded player-facing envelope the engine addresses to seat `n` is
    /// broadcast on `outboxes[n]`, where that seat's sockets receive it — a
    /// player's own frames, and the frames the opponent's actions produced
    /// for them (human-vs-human depends on this; filtering per socket once
    /// dropped the opponent's envelopes entirely). Made as a seat first
    /// needs one ([`LobbyGame::outbox`]).
    ///
    /// One channel per seat rather than one per game, so a frame wakes only
    /// the sockets it is for. `Bytes`, the slice of the engine's frame it
    /// arrived in, so handing it to a socket is a reference count rather
    /// than a copy per listener. The gateway forwards the bytes and never
    /// has to understand them.
    pub outboxes: Vec<broadcast::Sender<Bytes>>,
    /// When the game was created (unix seconds).
    pub created_at: u64,
    /// When the game started playing (unix seconds): the moment its seats
    /// were decided and its engine ordered. `None` while it waits. The
    /// listing says how long a running table has been going from this.
    pub started_at: Option<u64>,
    /// When the game ended (unix seconds), for the cleanup grace period.
    pub finished_at: Option<u64>,
    /// SHA-256 of the room's password, if the host set one.
    ///
    /// Hashed rather than kept, because it is a password and people reuse
    /// them — but SHA-256 rather than Argon2 like an account's, because this
    /// one guards a table for an evening and is checked on every join. The
    /// listing says only whether a room *has* one.
    pub password_hash: Option<String>,
    /// Hands out [`LobbySeat::joined_seq`]. Monotonic for the room's life, so
    /// a player who leaves and comes back is at the back of the queue.
    pub next_seq: u64,
    /// The room opened to play this table again, once somebody asked for one.
    ///
    /// It lives on the finished game rather than in a map of its own because
    /// "has a rematch been opened yet" is a question about *this* table, and
    /// every caller already has it in hand. It is what makes the route
    /// idempotent: the second player to press the button joins the room the
    /// first one opened instead of opening a second one beside it.
    pub rematch: Option<String>,
    /// The finished game this room is a rematch of, if it is one.
    ///
    /// Two readers, and the second is the reason it is a field on the room
    /// rather than a flag on the route. The reaper answers what the pointer
    /// above cannot — a finished game whose room is still waiting has to
    /// outlive its grace period, or the player who takes a minute longer to
    /// press the button opens a second table instead of joining the first.
    /// And `set_ready` reads it to start such a room the moment its last
    /// chair is ready: everyone here has already asked to play again, so a
    /// room where all of them said so and nobody could press start would be
    /// stuck for no reason anyone at the table could see.
    pub parent: Option<String>,
    /// Whether people who hold no chair may watch the table
    /// (`docs/protocol.md` §"Spectators"). The host's choice; on unless
    /// they say otherwise or lock the room.
    pub allow_spectators: bool,
    /// What the host said about it, if anything ([`Self::settle_spectators`]).
    pub(crate) spectators_said: Option<bool>,
    /// Whether the decks' warnings are those of the table as it stands.
    pub(crate) judged: warnings::Judged,
    /// What the engine sends every spectator, one stream for all of them.
    pub spectator_outbox: broadcast::Sender<Bytes>,
    /// How many spectator sockets are open: the listing's count and the
    /// number the seats are told.
    pub watching: u32,
    /// The accounts of the administrators who follow this game unseen, one
    /// entry per socket (`manage.rs`). In no listing, count, log or record.
    pub(crate) unseen: Vec<UnseenWatcher>,
    /// What the engine sends those: the spectators' stream, and what brings
    /// one of them up to it.
    pub(crate) unseen_outbox: broadcast::Sender<Bytes>,
    /// The hidden cards, for those of the unseen who asked for everything
    /// (`routes/watch/hidden.rs`).
    pub(crate) hidden_outbox: broadcast::Sender<crate::routes::watch::hidden::Hidden>,
    /// The accounts of the administrators who were shown those, here or in a
    /// game this one is a rematch of. None of them takes a chair here
    /// ([`Self::refuse_who_saw`]). As [`Self::unseen`] in nothing that is
    /// listed, logged or kept: a restart forgets it.
    pub(crate) saw_everything: std::collections::BTreeSet<String>,
    /// Everybody of the draft this game is a pairing of, as it began. A draft
    /// takes nobody in once it plays, so whoever is in it is here; empty for
    /// every other game.
    pub(crate) pod: Vec<String>,
    /// How far this game is on its way to its end.
    pub(crate) ending: Ending,
}

/// What is known of a game's end before its engine says `GameEnded`.
#[derive(Default)]
pub(crate) struct Ending {
    /// An administrator's order to end the game while its engine has it
    /// (`moderation::close`): told whether the order ended it, or dropped when
    /// the game is over without a word of the engine.
    pub(crate) ordered: Option<tokio::sync::oneshot::Sender<bool>>,
    /// Whether the engine sent the last piece of its record, behind which only
    /// `GameEnded` comes.
    pub(crate) recorded: bool,
}

impl LobbyGame {
    /// Whether it was read back after a restart and waits to be resumed
    /// ([`Kept::Restored`]).
    pub(crate) fn restored(&self) -> bool {
        self.kept == Kept::Restored
    }

    /// Whether this table is a solo native Tower execution.
    #[must_use]
    pub(crate) fn is_tower(&self) -> bool {
        self.execution
            .as_ref()
            .is_some_and(|identity| identity.variant == baylee_protocol::execution::Variant::Tower)
    }

    /// Whether this game belongs in public lobby listings ([`Lobby::page`] and
    /// [`Lobby::tables`]).
    ///
    /// Finished tables, ranked matches, Adventure, private Central challenges, solo Tower
    /// runs, and frozen games restored after a restart (not yet attached to a
    /// live engine) stay hidden from public lobby listings while remaining
    /// resumable for their seated players through [`Lobby::resumable`].
    #[must_use]
    pub(crate) fn public_in_lobby(&self) -> bool {
        self.state != LobbyState::Over
            && self.ranked.is_none()
            && self.world.is_none()
            && self.challenge.is_none()
            && self.lab.is_none()
            && !self.restored()
            && !self.is_tower()
    }

    /// The protocol this table speaks to its seats and spectators: that of the
    /// engine build it was given, which after an update may be older than this
    /// gateway's (`baylee_protocol::table_refusal`); this build's before an
    /// engine is ordered.
    pub(crate) fn protocol(&self) -> u32 {
        self.execution
            .as_ref()
            .map_or(baylee_protocol::PROTOCOL_VERSION, |identity| {
                identity.protocol
            })
    }

    /// A chair whose capability may be exercised. Replicated seats are
    /// available only on a caught-up primary with an unexpired generation lease.
    pub(crate) fn ranked_seat(&self, index: usize) -> Option<&LobbySeat> {
        self.ranked
            .is_none_or(crate::ranked::Binding::seats_live)
            .then(|| self.seats.get(index))
            .flatten()
    }
    /// Whether an account sits in each chair, in seat order: what the engine
    /// is told as `GameSetup.seat_accounts`. A seat bridge its host handed a
    /// chair to has none (its `Delegate` names the host), and plays on when
    /// that account is free again, so the house searches only while a chair
    /// of an account still plays (`docs/house-ai.md` §"Foresight at a host").
    pub(crate) fn seat_accounts(&self) -> Vec<bool> {
        self.seats
            .iter()
            .map(|chair| chair.account_id.is_some())
            .collect()
    }

    /// Applies terminal-seat evidence from this game's authenticated engine.
    /// Validate the entire bounded report before releasing any admission hold.
    pub(crate) fn end_participation(&mut self, seats: &[u32]) -> bool {
        if self.state != LobbyState::Playing
            || seats.len() > self.seats.len()
            || seats
                .iter()
                .any(|&seat| usize::try_from(seat).map_or(true, |seat| seat >= self.seats.len()))
        {
            return false;
        }
        let mut changed = false;
        for &seat in seats {
            let chair = &mut self.seats[seat as usize];
            changed |= !chair.participation_ended;
            chair.participation_ended = true;
        }
        changed
    }

    /// A claimed, unfinished chair belonging to this account. A rematch
    /// reservation has no token yet and must be accepted through `/rematch`.
    #[must_use]
    pub fn resumable_seat(&self, account: &str) -> Option<usize> {
        if self.state == LobbyState::Over {
            return None;
        }
        self.seats
            .iter()
            .find(|seat| {
                seat.account_id.as_deref() == Some(account)
                    && seat.seat_token_hash.is_some()
                    && !seat.participation_ended
            })
            .map(|seat| seat.seat)
    }

    /// The host consents by pressing Start; other humans explicitly get ready.
    #[must_use]
    pub fn seat_ready(&self, seat: &LobbySeat) -> bool {
        if self.setup.modes.same_deck {
            return self.shared_seat().is_some()
                && (seat.kind == SeatKind::Ai
                    || (seat.occupied()
                        && seat.seat_token_hash.is_some()
                        && (seat.account_id == self.host
                            || seat.delegate.as_ref().map_or(seat.said_ready, |d| d.ready))));
        }
        seat.ready()
            || (seat.account_id.is_some()
                && seat.account_id == self.host
                && seat.deck.is_some()
                && seat.seat_token_hash.is_some())
    }

    /// Whether every occupied chair can enter the game.
    #[must_use]
    pub fn all_ready(&self) -> bool {
        (!self.setup.modes.same_deck
            || (self.lab.is_none()
                && self.ranked.is_none()
                && self.challenge_executor.is_none()
                && self.shared_seat().is_some()))
            && (self.setup.game_type.is_none()
                || (self.lab.is_none()
                    && self.ranked.is_none()
                    && self.challenge_executor.is_none()
                    && self.setup.validate_for_host(self.seats.len()).is_ok()
                    && self.seats.iter().all(|s| s.team.is_none())))
            && !self.places.offers.iter().any(|o| o.setup)
            && (!self.setup.two_headed_giant
                || baylee_core::preset::two_headed_giant_teams(self.seats.iter().map(|s| s.team)))
            && self.seats.iter().all(|seat| {
                self.seat_ready(seat)
                    && (seat.occupied()
                        || !seat.mcp_offer.as_ref().is_some_and(|o| o.view.approved))
            })
    }

    /// A room: `chairs` seats, the host in the first one, the rest open.
    ///
    /// The host owns the table until it starts — who else may sit, which
    /// chairs the AI takes and at what difficulty. Everyone else configures
    /// exactly one thing, which is the deck they themselves will play.
    #[must_use]
    #[cfg(test)]
    pub fn room(
        id: String,
        account_id: String,
        deck_name: String,
        deck: crate::store::Deck,
        chairs: usize,
        name: String,
        created_at: u64,
    ) -> Self {
        let mut seats: Vec<LobbySeat> = (0..chairs).map(LobbySeat::open).collect();
        if let Some(first) = seats.first_mut() {
            first.account_id = Some(account_id.clone());
            first.deck_name = deck_name;
            first.deck = Some(deck);
            first.joined_seq = Some(0);
        }
        Self {
            state: LobbyState::Waiting,
            seats,
            host: Some(account_id),
            name,
            next_seq: 1,
            ..Self::blank(id, created_at)
        }
    }

    /// The next arrival number, for a player sitting down.
    pub fn claim_seq(&mut self) -> u64 {
        let seq = self.next_seq;
        self.next_seq += 1;
        seq
    }

    /// Whether `account_id` may arrange this room.
    #[must_use]
    pub fn hosted_by(&self, account_id: &str) -> bool {
        self.host.as_deref() == Some(account_id)
    }

    /// Hands the room to the player who joined next, and says whether it
    /// found one.
    ///
    /// The rule is arrival order, not seat order: the chairs of a room are
    /// taken in whatever order people pick them, and "who has been here
    /// longest" is the only answer that does not depend on where they chose
    /// to sit. A room this leaves with no host at all has nobody to arrange
    /// it and is the caller's to close.
    pub fn hand_over_host(&mut self) -> bool {
        let host = self.host.clone();
        let next = self
            .seats
            .iter()
            .filter(|s| s.kind == SeatKind::Human && s.account_id.is_some())
            .filter(|s| s.account_id != host)
            .min_by_key(|s| s.joined_seq.unwrap_or(u64::MAX));
        match next.and_then(|s| s.account_id.clone()) {
            Some(account_id) => {
                self.hand_to(account_id);
                true
            }
            None => false,
        }
    }

    /// Makes `account_id` the host. The decks of a table that goes by its
    /// host's are then to be read by another format, which is not done here
    /// under the lobby's lock but right after it, by the caller
    /// ([`warnings::catch_up`]).
    pub(crate) fn hand_to(&mut self, account_id: String) {
        if self.setup.modes.same_deck {
            self.reset_shared_ready();
            if let Some(next) = self
                .seats
                .iter_mut()
                .find(|s| s.account_id.as_ref() == Some(&account_id))
            {
                next.deck = None;
                next.deck_name.clear();
                next.drop_set();
                next.review = None;
            }
        }
        for seat in &mut self.seats {
            seat.mcp_offer = None;
        }
        self.host = Some(account_id);
        self.judged = warnings::Judged::No;
    }

    /// `account_id` gives up its chair in this waiting room; whether it had
    /// one. The one rule for leaving a room, shared by `POST …/leave` and by
    /// a player whose client went away ([`Lobby::leave_waiting_rooms`]).
    ///
    /// A room outlives its host: it passes to whoever has been here longest,
    /// and only a room with nobody left in it is closed. The earlier version
    /// closed it the moment the host stood up, which threw everyone else out
    /// of a table they were sitting at.
    pub fn leave(&mut self, account_id: &str, now: u64) -> bool {
        let Some(chair) = self
            .seats
            .iter_mut()
            .find(|s| s.account_id.as_deref() == Some(account_id))
        else {
            return false;
        };
        self.places.vacate(chair.seat);
        let departing = chair.seat;
        chair.vacate();
        // A seat bridge it seated goes with it: nobody is left at the table
        // to answer for the chair (`chair.rs`).
        for seat in &mut self.seats {
            if seat
                .mcp_offer
                .as_ref()
                .is_some_and(|o| o.view.from == departing)
            {
                seat.mcp_offer = None;
            }
            if seat.delegate.as_ref().is_some_and(|d| d.by == account_id) {
                seat.vacate();
            }
        }
        if self.hosted_by(account_id) && !self.hand_over_host() {
            self.finish(now);
        }
        true
    }

    /// A game whose seats are decided and whose engine has been ordered.
    #[must_use]
    pub fn playing(id: String, seats: Vec<LobbySeat>, preset: GamePreset, created_at: u64) -> Self {
        Self {
            state: LobbyState::Playing,
            seats,
            preset: Some(preset),
            started_at: Some(created_at),
            ..Self::blank(id, created_at)
        }
    }

    /// Whether it may be watched, after its password changed: what the host
    /// said, and else only an open room.
    pub(crate) fn settle_spectators(&mut self) {
        let open = self.password_hash.is_none();
        self.allow_spectators = self.spectators_said.unwrap_or(open);
    }

    /// The fields every game starts with, whatever else is true of it.
    pub(crate) fn blank(id: String, created_at: u64) -> Self {
        Self {
            id,
            ranked: None,
            world: None,
            lab: None,
            event_looks: crate::routes::event_looks::Looks::default(),
            challenge: None,
            challenge_task: None,
            challenge_executor: None,
            execution: None,
            record_finalizing: false,
            kept: Kept::Whole,
            resume_preset: None,
            state: LobbyState::Waiting,
            host: None,
            name: String::new(),
            seats: Vec::new(),
            places: baylee_protocol::seating::SeatLayout::default(),
            team_names: baylee_protocol::seating::TeamNames::default(),
            removals: removal::Removals::default(),
            preset: None,
            house_rules: baylee_core::preset::HouseRules::new_table(),
            setup: baylee_core::preset::RoomSetup::default(),
            rules: rules::RoomRules::default(),
            engine_token_hash: None,
            engine_job: None,
            agent_id: None,
            engine_local: false,
            engine: None,
            engine_link: 0,
            engine_pid: None,
            traffic: std::sync::Arc::default(),
            ready: watch::channel(false).0,
            outboxes: Vec::new(),
            created_at,
            started_at: None,
            finished_at: None,
            password_hash: None,
            next_seq: 0,
            rematch: None,
            parent: None,
            allow_spectators: true,
            spectators_said: None,
            judged: warnings::Judged::Yes,
            spectator_outbox: broadcast::channel(OUTBOX_DEPTH).0,
            watching: 0,
            unseen: Vec::new(),
            unseen_outbox: broadcast::channel(OUTBOX_DEPTH).0,
            hidden_outbox: crate::routes::watch::hidden::outbox(),
            saw_everything: std::collections::BTreeSet::new(),
            pod: Vec::new(),
            ending: Ending::default(),
        }
    }

    /// A fresh room with a finished table's arrangement already in it.
    ///
    /// Everything that made the table what it was travels: how many chairs,
    /// who sat in them, which were the AI and at what difficulty, the sides
    /// they played for, the name and the password. Nothing of the *game*
    /// does — [`LobbyGame::blank`] supplies the preset, the engine link and
    /// the broadcast, so the room builds its own from the seats when it
    /// starts rather than inheriting one that was already played.
    ///
    /// The host is the old host, and where there was none it is whoever
    /// joined earliest — the rule that already applies when a host leaves.
    /// A two-seat table against the house predates rooms and has no host at
    /// all, and a room nobody may arrange is one nobody can change their
    /// mind at.
    #[must_use]
    pub fn rematch_of(parent: &Self, id: String, created_at: u64) -> Self {
        Self {
            state: LobbyState::Waiting,
            host: parent.host.clone().or_else(|| {
                parent
                    .seats
                    .iter()
                    .filter(|s| s.kind == SeatKind::Human)
                    .min_by_key(|s| s.joined_seq.unwrap_or(u64::MAX))
                    .and_then(|s| s.account_id.clone())
            }),
            name: parent.name.clone(),
            seats: parent.seats.iter().map(LobbySeat::again).collect(),
            // The clock travels with the arrangement. Pressing *play again*
            // at a blitz table is a request for another blitz game, and
            // there is no screen between the button and the new room on
            // which anybody could have said otherwise.
            house_rules: parent.house_rules.clone(),
            setup: parent.setup.clone(),
            // The rules travel too. It is a new game, so its lists are read
            // again before it starts: what froze was the last game's.
            rules: parent.rules.clone(),
            password_hash: parent.password_hash.clone(),
            next_seq: parent.next_seq,
            parent: Some(parent.id.clone()),
            allow_spectators: parent.allow_spectators,
            spectators_said: parent.spectators_said,
            // The same decks again, for whoever has read them.
            saw_everything: parent.saw_everything.clone(),
            ..Self::blank(id, created_at)
        }
    }

    /// Refuses `account` a chair, for themselves or for a model that plays for
    /// them, when they were shown the hidden cards of this table.
    ///
    /// # Errors
    /// The answer to give, when they were.
    pub(crate) fn refuse_who_saw(
        &self,
        account: &str,
    ) -> Result<(), (crate::StatusCode, crate::Json<crate::ErrorBody>)> {
        if self.saw_everything.contains(account) {
            return Err(crate::err(
                crate::StatusCode::CONFLICT,
                "you have seen the hidden cards of this table and cannot play at it",
            ));
        }
        Ok(())
    }

    /// Marks the game finished. Idempotent: the engine says a game is over
    /// and its socket then closes, and both paths land here.
    pub fn finish(&mut self, now: u64) {
        self.event_looks.finish();
        if self.state != LobbyState::Over {
            self.state = LobbyState::Over;
            self.finished_at = Some(now);
        }
        self.engine = None;
        self.ending.ordered = None;
        // The socket drains its queued views before broadcast reports
        // Closed. Retaining a sender here would leave a read-only seat
        // waiting for another view after the engine died without a result.
        self.outboxes.clear();
        // `send_replace` for the same reason as the attach path: a game that
        // ends while nobody is watching must still read "not ready".
        self.ready.send_replace(false);
        self.notify_world_if_finished();
    }

    /// The table and its record writer can finish in either order. The realm
    /// must never settle against an earlier, partial record.
    pub(crate) fn notify_world_if_finished(&mut self) {
        if self.state == LobbyState::Over
            && !self.record_finalizing
            && let Some(binding) = &mut self.world
        {
            binding.notify();
        }
    }

    /// Seat `seat`'s channel from the engine, made the first time a socket
    /// or the engine's frames need it.
    pub fn outbox(&mut self, seat: usize) -> broadcast::Sender<Bytes> {
        if self.outboxes.len() <= seat {
            self.outboxes
                .resize_with(seat + 1, || broadcast::channel(OUTBOX_DEPTH).0);
        }
        self.outboxes[seat].clone()
    }
}

/// What a caller wants out of the listing.
///
/// Every field has a sane absence, so a client that asks for nothing gets the
/// first page of everything — which is what `GET /lobby/games` did before any
/// of this existed.
///
/// @description Which page of the lobby, and what to search it for. Every
/// parameter may be left out; a value that does not read as a number or a
/// flag counts as left out rather than being refused.
/// @openapi
#[derive(Clone, Debug, Default, serde::Deserialize)]
pub struct LobbyQuery {
    /// @description Text to find, case-insensitively and anywhere, in a
    /// table's name or its host's display name; a table's exact id also
    /// matches. Blank matches every table.
    /// @internal
    /// Free text matched against the table's name and its host's name.
    #[serde(default)]
    pub q: String,
    /// @description How many matching tables to skip; 0 when absent.
    /// @internal
    /// How many rows to skip.
    #[serde(default, deserialize_with = "loose_usize")]
    pub offset: usize,
    /// @description How many tables the page holds: 25 when absent, and
    /// anything outside 1 to 100 is taken as the nearer of the two.
    /// @internal
    /// How many rows to return. Clamped to [`LobbyQuery::MAX_LIMIT`].
    /// @openapi default: 25
    #[serde(default, deserialize_with = "loose_opt_usize")]
    pub limit: Option<usize>,
    /// @description Whether to leave out the games already being played;
    /// `true`, `1` and `yes` say so.
    /// @internal
    /// Whether to leave out rooms that are already playing.
    #[serde(default, deserialize_with = "loose_bool")]
    pub waiting_only: bool,
}

/// A query-string value that may arrive typed or as the text it was written
/// as.
///
/// The lobby socket takes its token *and* this query out of one query string,
/// which serde flattens — and a flattened struct is deserialized from a map of
/// **strings**, so `offset=8` reaches a `usize` field as `"8"` and is refused.
/// The HTTP route, which parses the same struct without a flatten, never saw
/// it. Rather than keep two shapes of the one query in step, both read either.
#[derive(serde::Deserialize)]
#[serde(untagged)]
enum Loose<T> {
    /// What `GET /lobby/games` sends it as.
    Typed(T),
    /// What the flattened socket query sends it as.
    Text(String),
}

/// A `usize` written either way.
fn loose_usize<'de, D: serde::Deserializer<'de>>(d: D) -> Result<usize, D::Error> {
    Ok(loose_opt_usize(d)?.unwrap_or_default())
}

/// An optional `usize` written either way. An unreadable number is `None`
/// rather than a `400`: a listing is not worth refusing over a typo in a page
/// number, and the default page is a perfectly good answer.
fn loose_opt_usize<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<usize>, D::Error> {
    use serde::Deserialize as _;
    Ok(match Option::<Loose<usize>>::deserialize(d)? {
        Some(Loose::Typed(n)) => Some(n),
        Some(Loose::Text(text)) => text.trim().parse().ok(),
        None => None,
    })
}

/// A flag written either way. Absent, empty and unreadable all mean `false`.
fn loose_bool<'de, D: serde::Deserializer<'de>>(d: D) -> Result<bool, D::Error> {
    use serde::Deserialize as _;
    Ok(match Option::<Loose<bool>>::deserialize(d)? {
        Some(Loose::Typed(flag)) => flag,
        Some(Loose::Text(text)) => matches!(text.trim(), "true" | "1" | "yes"),
        None => false,
    })
}

impl LobbyQuery {
    /// How many rows one page may hold, whatever a caller asks for.
    ///
    /// A cap rather than a suggestion: the listing is built by rendering every
    /// row, and an unbounded `limit` makes one request as expensive as the
    /// whole lobby is large.
    pub const MAX_LIMIT: usize = 100;
    /// How many rows a caller that did not say gets.
    pub const DEFAULT_LIMIT: usize = 25;

    /// The page size this query actually gets.
    #[must_use]
    pub fn page(&self) -> usize {
        self.limit
            .unwrap_or(Self::DEFAULT_LIMIT)
            .clamp(1, Self::MAX_LIMIT)
    }

    /// Whether a game matches the text being searched for.
    ///
    /// Name *and* host, because a player looking for a table knows one or the
    /// other and rarely both. Case-insensitive on the plain lowercase mapping
    /// — this is a search box, not a collation.
    fn matches(&self, game: &LobbyGame, host_name: Option<&str>) -> bool {
        if self.waiting_only && game.state != LobbyState::Waiting {
            return false;
        }
        if self.q.trim().is_empty() {
            return true;
        }
        let needle = self.q.trim().to_lowercase();
        game.id == needle
            || game.name.to_lowercase().contains(&needle)
            || host_name.is_some_and(|h| h.to_lowercase().contains(&needle))
    }
}

/// The lobby registry.
#[derive(Default)]
pub struct Lobby {
    /// Games by id.
    pub games: HashMap<String, LobbyGame>,
}

impl Lobby {
    /// The tables still waiting for players to sit down and start.
    ///
    /// One definition for `/health` and `/lobby/stats`, so the operator's
    /// number and the players' number cannot disagree.
    pub fn waiting(&self) -> impl Iterator<Item = &LobbyGame> + Clone {
        self.games
            .values()
            .filter(|game| game.state == LobbyState::Waiting)
    }

    /// The games being played right now (not the finished tables a rematch
    /// may still copy).
    pub fn running(&self) -> impl Iterator<Item = &LobbyGame> + Clone {
        self.games
            .values()
            .filter(|game| game.state == LobbyState::Playing)
    }

    /// The running games and those that ended within [`SETTLES_WITHIN_SECS`]
    /// before `now`: a game leaves the running ones at once, and its record
    /// gets its end with its last piece, a moment later.
    pub fn unsettled(&self, now: u64) -> impl Iterator<Item = &LobbyGame> + Clone {
        self.games.values().filter(move |game| match game.state {
            LobbyState::Playing => true,
            LobbyState::Over => game
                .finished_at
                .is_some_and(|at| now.saturating_sub(at) < SETTLES_WITHIN_SECS),
            LobbyState::Waiting => false,
        })
    }

    /// The accounts in a chair of a running game: their own, or the one a
    /// seat bridge answers for.
    #[must_use]
    pub fn playing_accounts(&self) -> BTreeSet<String> {
        self.running()
            .flat_map(|game| {
                game.seats.iter().filter_map(|seat| {
                    seat.account_id
                        .clone()
                        .or_else(|| seat.delegate.as_ref().map(|d| d.by.clone()))
                })
            })
            .collect()
    }

    /// The chairs of running ranked duels, by the pseudonym each sits under
    /// (`ranked/<alias>`, one per match), and whether Baylee Central gave
    /// the chair to an AI account (`ranked::Binding::ai_seats`). An AI in
    /// four duels holds four of them, and a person holds one beside their
    /// own account's sockets, so the activity reported to Central counts
    /// none of them as a player of its own (`central::activity_snapshot`).
    #[must_use]
    pub fn ranked_chairs(&self) -> BTreeMap<String, bool> {
        self.running()
            .filter_map(|game| Some((game, game.ranked?.ai_seats)))
            .flat_map(|(game, ai)| {
                game.seats.iter().filter_map(move |seat| {
                    let bit = u32::try_from(seat.seat)
                        .ok()
                        .and_then(|seat| 1_u8.checked_shl(seat))
                        .unwrap_or(0);
                    Some((seat.account_id.clone()?, ai & bit != 0))
                })
            })
            .collect()
    }

    /// The accounts whose seat bridge plays a chair of a running game: they
    /// count as here although no socket of theirs is open
    /// (`GET /lobby/stats`).
    #[must_use]
    pub fn bridging_accounts(&self) -> BTreeSet<String> {
        self.running()
            .flat_map(|game| {
                game.seats
                    .iter()
                    .filter_map(|seat| seat.delegate.as_ref().map(|d| d.by.clone()))
            })
            .collect()
    }

    /// Every account id sitting at a visible table.
    ///
    /// The caller resolves these to display names against the store, which
    /// this module has no business locking.
    #[must_use]
    pub fn seated_accounts(&self) -> Vec<String> {
        let mut out: Vec<String> = self
            .games
            .values()
            .filter(|g| g.state != LobbyState::Over)
            .flat_map(|g| {
                g.seats.iter().filter_map(|s| {
                    s.account_id
                        .clone()
                        .or_else(|| s.delegate.as_ref().map(|d| d.by.clone()))
                })
            })
            .collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    /// Takes a deleted account out of every table (#292), and says whether
    /// it sat at any.
    ///
    /// Its chairs are emptied whatever the table is doing, since a chair
    /// keeps the player's account, deck and seat token. A finished table
    /// matters too: a rematch copies its chairs, deck included. A waiting
    /// room it hosted passes on as when its host leaves, and closes when
    /// nobody is left to take it. A running game plays on: the engine's
    /// house plays the emptied chair once its reconnect window has run out,
    /// and no player is left to hand a table to that has nobody.
    pub fn forget_account(&mut self, account_id: &str, now: u64) -> bool {
        let mut sat = false;
        for game in self.games.values_mut() {
            game.removals.forget(account_id);
            for chair in &mut game.seats {
                if chair.mcp_offer.as_ref().is_some_and(|o| o.by == account_id) {
                    chair.mcp_offer = None;
                }
                // A chair it handed to a bridge goes with it: nobody is left
                // to answer for it.
                let vouched = chair.delegate.as_ref().is_some_and(|d| d.by == account_id);
                if chair.account_id.as_deref() == Some(account_id) || vouched {
                    game.places.vacate(chair.seat);
                    chair.vacate();
                    sat = true;
                } else {
                    chair.forget_owner(account_id);
                }
            }
            if game.hosted_by(account_id) {
                sat = true;
                if !game.hand_over_host() {
                    game.host = None;
                    if game.state == LobbyState::Waiting {
                        game.finish(now);
                    }
                }
            }
        }
        sat
    }

    /// `account_id` stands up from every room still waiting, as its own
    /// `POST …/leave` would: the chair is emptied, a seat bridge it seated
    /// goes with it, and a room it hosted passes to whoever has been there
    /// longest or closes when nobody is left. A running game is not touched:
    /// its chair is the engine's to hold (`docs/protocol.md` §"Leaving, and
    /// losing the connection").
    ///
    /// Returns the ids of the rooms it stood up from.
    pub fn leave_waiting_rooms(&mut self, account_id: &str, now: u64) -> Vec<String> {
        let mut left = Vec::new();
        for (id, game) in &mut self.games {
            if game.state == LobbyState::Waiting && game.leave(account_id, now) {
                left.push(id.clone());
            }
        }
        left.sort();
        left
    }

    /// Games visible in the lobby (waiting or playing), searched and paged.
    ///
    /// `me` is the account asking, so a seat can say whether it is theirs
    /// without the answer having to carry anyone's account id. `names` maps
    /// the ids from [`Lobby::seated_accounts`] to display names: a room is
    /// arranged in the open, and "who is that" is answered with a name.
    ///
    /// Returns the page and how many rows matched in total, so a client can
    /// say "25 of 140" without asking twice.
    ///
    /// **The order is fixed and it has to be.** Games live in a `HashMap`, so
    /// before there were pages the listing came out in whatever order the map
    /// felt like — which nobody could see, because there was only ever one
    /// page. Paging that would hand out rows twice and drop others. Rooms
    /// still waiting come first (they are the ones a player can do something
    /// about), then the newest, and the id breaks a tie so two rooms opened
    /// in the same second never swap places between requests.
    #[must_use]
    pub fn page(
        &self,
        me: &str,
        names: &crate::namebook::Names,
        query: &LobbyQuery,
    ) -> (Vec<LobbyTable>, usize) {
        let mut matched: Vec<&LobbyGame> = self
            .games
            .values()
            .filter(|g| g.public_in_lobby())
            .filter(|g| {
                query.matches(
                    g,
                    g.host
                        .as_ref()
                        .and_then(|h| names.get(h))
                        .map(String::as_str),
                )
            })
            .collect();
        matched.sort_by(|a, b| {
            let waiting = |g: &LobbyGame| u8::from(g.state != LobbyState::Waiting);
            waiting(a)
                .cmp(&waiting(b))
                .then(b.created_at.cmp(&a.created_at))
                .then(a.id.cmp(&b.id))
        });
        let total = matched.len();
        let rows = matched
            .into_iter()
            .skip(query.offset)
            .take(query.page())
            .map(|g| self.row(g, me, names))
            .collect();
        (rows, total)
    }

    /// [`Lobby::page`] as the JSON it is sent as, which this module's tests
    /// read.
    #[cfg(test)]
    #[must_use]
    pub fn page_for(
        &self,
        me: &str,
        names: &crate::namebook::Names,
        query: &LobbyQuery,
    ) -> (Vec<serde_json::Value>, usize) {
        let (rows, total) = self.page(me, names, query);
        (as_json(rows), total)
    }

    /// At most 32 of this account's own resumable chairs, independent of any
    /// public search or page. Running games precede waiting rooms, then newer
    /// games first and IDs as a stable tie-breaker. The temporary collection
    /// stays bounded even if a legacy account owns many rooms.
    #[must_use]
    pub fn resumable(&self, account: &str) -> Vec<ResumableSeat> {
        const LIMIT: usize = 32;
        let mut games: Vec<(&LobbyGame, usize)> = Vec::with_capacity(LIMIT + 1);
        for game in self.games.values().filter(|game| game.ranked.is_none()) {
            let Some(seat) = game.resumable_seat(account) else {
                continue;
            };
            let key = |g: &LobbyGame| {
                (
                    u8::from(g.state != LobbyState::Playing),
                    std::cmp::Reverse(g.created_at),
                )
            };
            let at = games.partition_point(|(old, _)| {
                key(old).cmp(&key(game)).then(old.id.cmp(&game.id)).is_lt()
            });
            if at < LIMIT {
                games.insert(at, (game, seat));
                games.truncate(LIMIT);
            }
        }
        games
            .into_iter()
            .map(|(game, seat)| ResumableSeat {
                game_id: game.id.clone(),
                seat,
                playing: game.state == LobbyState::Playing,
            })
            .collect()
    }

    /// [`Lobby::resumable`] as the JSON it is sent as, which this module's
    /// tests read.
    #[cfg(test)]
    #[must_use]
    pub fn resumable_for(&self, account: &str) -> Vec<serde_json::Value> {
        as_json(self.resumable(account))
    }

    /// Every visible game, for a caller that wants no paging at all.
    #[must_use]
    pub fn tables(&self, me: &str, names: &crate::namebook::Names) -> Vec<LobbyTable> {
        self.games
            .values()
            .filter(|g| g.public_in_lobby())
            .map(|g| self.row(g, me, names))
            .collect()
    }

    /// [`Lobby::tables`] as the JSON it is sent as, which this module's
    /// tests read.
    #[cfg(test)]
    #[must_use]
    pub fn list_for(&self, me: &str, names: &crate::namebook::Names) -> Vec<serde_json::Value> {
        as_json(self.tables(me, names))
    }

    /// One row of the listing.
    #[expect(
        clippy::unused_self,
        reason = "a method so the row shape stays beside the two callers that \
                  render it, rather than a free function reachable from \
                  anywhere in the crate"
    )]
    fn row(&self, g: &LobbyGame, me: &str, names: &crate::namebook::Names) -> LobbyTable {
        let now = crate::auth::now_secs();
        let seated = g.state == LobbyState::Waiting && g.resumable_seat(me).is_some();
        LobbyTable {
            id: g.id.clone(),
            shared_deck: seated.then(|| g.shared_list()).flatten(),
            team_names: (g.host.is_some() && g.parent.is_none() && g.resumable_seat(me).is_some())
                .then(|| g.team_names.clone()),
            places: (g.state == LobbyState::Waiting && g.host.is_some() && g.parent.is_none())
                .then(|| g.resumable_seat(me))
                .flatten()
                .and_then(|i| u8::try_from(i).ok())
                .map(|i| g.places.visible(i, g.hosted_by(me))),
            removed: g.removals.of(me),
            name: g.name.clone(),
            setup: g.setup.clone(),
            rules: TableRules::of(g, me),
            host: g.host.as_ref().and_then(|h| names.get(h)).cloned(),
            host_guest: g.host.as_ref().is_some_and(|h| names.is_guest(h)),
            yours: g.host.as_deref() == Some(me),
            // Whether, never what: a client needs to know to ask for
            // a password, and nothing else about it belongs on a
            // listing every signed-in player can read.
            locked: g.password_hash.is_some(),
            // Whether a player may watch it, and how many do.
            spectators_allowed: g.allow_spectators,
            spectators: g.watching,
            // Whether the room could start if the host said so. It is
            // the host's button, but every player can see why it is
            // not lit yet.
            startable: g.state == LobbyState::Waiting && g.all_ready(),
            state: match g.state {
                LobbyState::Waiting => "waiting",
                LobbyState::Playing => "playing",
                LobbyState::Over => "over",
            },
            // Whether this room is the next table of one that
            // finished. A player takes their chair here by pressing
            // rematch, not ready: the chair is *reserved* until they
            // do, because that is the only reply their seat token can
            // be minted into. A client that could not tell the two
            // rooms apart would send the wrong one, be answered
            // `200`, and leave the player looking at a chair that
            // still says it is not ready.
            rematch: g.parent.is_some(),
            // How long a running table has been going, in seconds as
            // of this answer; `null` for a room still waiting. A
            // span rather than the start instant, so a client whose
            // clock is off still reads the right number.
            running_secs: g
                .started_at
                .filter(|_| g.state == LobbyState::Playing)
                .map(|at| now.saturating_sub(at)),
            // What pace this table plays at, stated once, here.
            //
            // The limit is *not* sent to a seat during a game — see
            // `#69`, which draws its warning from the remaining time
            // alone so that a thirty-second table does not get a
            // clock for three seconds. But the same design asks for
            // the limit to be said once in the room, and this is the
            // room: a player choosing a table is choosing a pace,
            // and finding out by losing a decision is not a choice.
            clock: TableClock {
                decide_secs: g.house_rules.decision_timeout_secs,
                reconnect_secs: g.house_rules.reconnect_window_secs,
            },
            // Everything a player needs to decide whether to sit
            // down: how many chairs, which are people, which are the
            // AI and how hard, and what everyone brought. A room is
            // configured in the open — that is what makes it a room
            // rather than a matchmaking queue.
            seats: g
                .seats
                .iter()
                .map(|s| LobbyChair {
                    removable: g.hosted_by(me) && g.removable(s),
                    mcp_deck_locked: g.state == LobbyState::Waiting
                        && s.account_id.is_none()
                        && (g.setup.modes.same_deck || s.mcp_deck_locked()),
                    mcp_offer: s
                        .mcp_offer
                        .as_ref()
                        .filter(|o| {
                            g.state == LobbyState::Waiting
                                && !s.occupied()
                                && (g.hosted_by(me) || o.owned_by(g, me))
                        })
                        .map(|o| o.view.clone()),
                    seat: s.seat,
                    kind: s.kind,
                    ai: s.ai.clone(),
                    taken: s.occupied(),
                    // A name, never an account id: the listing is
                    // public to every signed-in player, and knowing
                    // who is at a table does not require knowing
                    // their account.
                    player: s
                        .account_id
                        .as_ref()
                        .and_then(|a| names.get(a))
                        .or_else(|| s.delegate.as_ref().map(|d| &d.name))
                        .cloned(),
                    // Whose seat bridge sits here (`chair.rs`), by
                    // handle; `null` for every other chair.
                    delegated_by: s.delegate.as_ref().and_then(|d| names.get(&d.by)).cloned(),
                    guest: s.account_id.as_ref().is_some_and(|a| names.is_guest(a)),
                    off_list: g.shared_seat().unwrap_or(s).off_list,
                    deck_warning: if seated {
                        g.warning_for(g.shared_seat().unwrap_or(s), me)
                    } else {
                        None
                    },
                    // A model a seat agent runs for this chair
                    // (`seathost.rs`); `null` for every other chair.
                    hosted: crate::seathost::hosted_seat(s),
                    you: s.account_id.as_deref() == Some(me),
                    host: s.account_id.is_some() && s.account_id == g.host,
                    deck: if g.setup.modes.same_deck {
                        g.shared_seat()
                            .map_or_else(String::new, |host| host.deck_name.clone())
                    } else {
                        s.deck_name.clone()
                    },
                    format: g
                        .shared_seat()
                        .unwrap_or(s)
                        .deck_format()
                        .unwrap_or("commander")
                        .to_owned(),
                    ready: g.seat_ready(s),
                    // `null` for a chair that plays for itself, which
                    // is every chair at a table with no teams on it.
                    team: s.team,
                })
                .collect(),
        }
    }
}

/// Rows as the JSON they are sent as, for the tests that read them so.
#[cfg(test)]
fn as_json<T: serde::Serialize>(rows: Vec<T>) -> Vec<serde_json::Value> {
    rows.into_iter()
        .map(|row| serde_json::to_value(row).unwrap_or_default())
        .collect()
}

/// One table of the lobby listing, as one account sees it.
///
/// @description One table of the lobby listing, as the caller sees it: a
/// room completely, because deciding whether to sit down means seeing what
/// is at the table. Never an account id: players are named by handle, and
/// `yours`, `you` say what is the caller's.
/// @openapi
#[derive(serde::Serialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "a table's facts the listing states side by side"
)]
pub struct LobbyTable {
    /// @description The list for seated players at a Same deck table.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shared_deck: Option<baylee_core::deckrow::SharedDeck>,
    /// @description Team labels and revision for a participant in an ordinary room.
    #[serde(skip_serializing_if = "Option::is_none")]
    team_names: Option<baylee_protocol::seating::TeamNames>,
    /// @description Seating controls and decisions for a seated reader in a waiting room.
    #[serde(skip_serializing_if = "Option::is_none")]
    places: Option<baylee_protocol::seating::SeatLayout>,
    /// @description Present when the host removed the caller from this table
    /// and they have not sat down there since: which removal it was, a later
    /// one having a higher number. Nobody else is told.
    #[serde(skip_serializing_if = "Option::is_none")]
    removed: Option<u64>,
    // In key order: the bytes the `json!` it replaced wrote (serde_json sorts keys).
    /// @description The pace the table plays at.
    clock: TableClock,
    /// @description The host's handle (`Alice#af03`), `null` for a table
    /// with no host.
    host: Option<String>,
    /// @description Whether the host is a guest, whom nobody can add.
    host_guest: bool,
    /// @description The game's id, which every `/lobby/games/{id}/…` route
    /// takes.
    id: String,
    /// @description Whether joining needs a password.
    locked: bool,
    /// @description What the table is called; empty when its host named
    /// it nothing, and a client then shows the host's name.
    name: String,
    /// @description Whether this room is the next table of one that
    /// finished: its players take their reserved chairs with
    /// `POST /lobby/games/{id}/rematch`, not `…/ready`.
    rematch: bool,
    /// @description How long a running game has been going, in seconds as
    /// of this answer; `null` for a room still waiting.
    running_secs: Option<u64>,
    /// @description What the table holds a deck to.
    rules: TableRules,
    /// @description Every chair, in seat order.
    seats: Vec<LobbyChair>,
    /// @description The room's shared rules (starting life, free
    /// mulligans, each seat's own start, the table format), as
    /// `POST /lobby/games/{id}/configure` sets them.
    setup: baylee_core::preset::RoomSetup,
    /// @description How many spectators watch it now.
    spectators: u32,
    /// @description Whether players who hold no chair may watch it.
    spectators_allowed: bool,
    /// @description Whether the room could start if its host pressed Start:
    /// it is waiting and every chair is ready.
    startable: bool,
    /// @description `waiting` for a room, `playing` for a running game. A
    /// finished table (`over`) is in no listing.
    /// @openapi enum: [waiting, playing, over]
    state: &'static str,
    /// @description Whether the caller hosts it.
    yours: bool,
}

/// A table's pace, as its listing row states it.
///
/// @description The pace a table plays at.
/// @openapi
#[derive(serde::Serialize)]
pub struct TableClock {
    // In key order: the bytes the `json!` it replaced wrote (serde_json sorts keys).
    /// @description Seconds a player has for each decision; 0 for no
    /// decision clock.
    decide_secs: u32,
    /// @description Seconds a seat that lost its connection is held before
    /// the house answers for it.
    reconnect_secs: u32,
}

/// What a table holds a deck to, as the caller sees it.
///
/// @description What a table holds a deck to. `terms` says all of it;
/// `format` and `list` say it to a client before 0.5.0, as far as one format
/// and one list that must be kept can.
/// @openapi
#[derive(serde::Serialize)]
pub struct TableRules {
    /// @description The one format the host says the table plays, by
    /// Scryfall's key; `null` for none, and for several.
    format: Option<String>,
    /// @description The one list every deck must keep to; `null` for none,
    /// for several, and where the table only warns.
    list: Option<TableList>,
    /// @description The formats admitted, the bans that hold for each and
    /// whether they must be kept.
    terms: baylee_cardtext::TableTerms,
}

/// The list a table holds decks to, as the caller sees it.
///
/// @description The list a table holds decks to. Anyone who can see the
/// table sees that it has one, because deciding to sit down means knowing
/// it; only those at the table see what an own list is called.
/// @openapi
#[derive(serde::Serialize)]
pub struct TableList {
    /// @description Whether it is an official list.
    builtin: bool,
    /// @description Its name; an official list's is its format's key, and an
    /// own list's is `null` to anyone not at the table.
    name: Option<String>,
    /// @description The version a running game froze, or the one a waiting
    /// room last read; `null` to anyone not at the table.
    version: Option<i64>,
    /// @description Whether the game has started, so the version stands for
    /// good.
    frozen: bool,
}

impl TableRules {
    /// What `me` may see of what `game` holds a deck to.
    fn of(game: &LobbyGame, me: &str) -> Self {
        let here = game.hosted_by(me)
            || game
                .seats
                .iter()
                .any(|seat| seat.account_id.as_deref() == Some(me));
        let (format, list) = game.rules.pair();
        Self {
            format: format.map(str::to_owned),
            list: list.map(|list| {
                let row = &list.body.row;
                TableList {
                    builtin: row.builtin,
                    name: (here || row.builtin).then(|| row.name.clone()),
                    version: here.then_some(row.version),
                    frozen: game.state != LobbyState::Waiting,
                }
            }),
            terms: game.table_terms(me),
        }
    }
}

/// One chair of a listing row.
///
/// @description One chair of a table, as the caller sees it.
/// @openapi
#[derive(serde::Serialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "a chair's facts the listing states side by side"
)]
pub struct LobbyChair {
    /// @description The host assigned a deck. A local agent cannot replace it.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    mcp_deck_locked: bool,
    /// @description Local agent offered by a seated player, visible to that player and the host.
    #[serde(skip_serializing_if = "Option::is_none")]
    mcp_offer: Option<crate::chair::McpOffer>,
    /// @description Whether the caller, who hosts the table, may remove the
    /// player in this chair now (`POST /lobby/games/{id}/remove`). Absent
    /// everywhere else, and from a gateway that has no such call.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    removable: bool,
    // In key order: the bytes the `json!` it replaced wrote (serde_json sorts keys).
    /// @description The AI's difficulty, for an AI chair; `null` for a
    /// person's. `seer` alone reads the other chairs' hidden cards.
    /// @openapi enum: [novice, casual, steady, sharp, expert, seer, null]
    ai: Option<String>,
    /// @description The name of the deck the chair plays; empty while it
    /// has none.
    deck: String,
    /// @description The handle of the player whose seat bridge sits here;
    /// `null` for every other chair.
    delegated_by: Option<String>,
    /// @description The format of that deck; `commander` while it has
    /// none.
    format: String,
    /// @description Whether a guest sits here, whom nobody can add.
    guest: bool,
    /// @description Whether the room's host sits here.
    host: bool,
    /// @description Whether the room's list would turn this chair's deck away
    /// at its next ready; the reasons are its player's alone.
    off_list: bool,
    /// @description Format violations for claimed participants of a waiting room only.
    #[serde(skip_serializing_if = "Option::is_none")]
    deck_warning: Option<baylee_cardtext::DeckWarning>,
    /// @description The hosted model ordered for this chair; `null` for
    /// every other chair.
    hosted: Option<crate::seathost::HostedSeat>,
    /// @description Whether it is a person's chair or the house AI's.
    kind: SeatKind,
    /// @description Who sits there: a player's handle, or the name a seat
    /// bridge sat down under (`LLM-…`); `null` for an open or AI chair.
    player: Option<String>,
    /// @description Whether the chair is ready to start.
    ready: bool,
    /// @description The chair's seat number, counted from 0.
    seat: usize,
    /// @description Whether somebody (a player, a seat bridge, or a hosted
    /// model on its way) holds it.
    taken: bool,
    /// @description The side it plays for, from 1; `null` for a chair
    /// playing for itself.
    team: Option<u8>,
    /// @description Whether it is the caller's chair.
    you: bool,
}

/// A chair of the caller's own that it may open again.
///
/// @description A chair the caller holds and may take back
/// (`POST /lobby/games/{id}/seat`).
/// @openapi
#[derive(serde::Serialize)]
pub struct ResumableSeat {
    // In key order: the bytes the `json!` it replaced wrote (serde_json sorts keys).
    /// @description The game it is at.
    game_id: String,
    /// @description Whether the game is running (`false`: a room still
    /// waiting).
    playing: bool,
    /// @description The chair's seat number, counted from 0.
    seat: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn deck() -> crate::store::Deck {
        crate::store::Deck {
            id: "deck".into(),
            account_id: "someone".into(),
            kind: "account".into(),
            name: "Deck".into(),
            format: "freeform".into(),
            description: None,
            origin: None,
            version: 1,
            cards: vec!["60 Forest".into()],
            sideboard: vec![],
            commanders: vec![],
            sleeve: None,
            playmat: None,
            updated_at: 0,
            offered: true,
        }
    }

    /// A chair with everything in it, so a field this module forgets
    /// somewhere is a field this test can see move.
    fn occupied(seat: usize, account: &str, joined: u64) -> LobbySeat {
        LobbySeat {
            seat,
            kind: SeatKind::Human,
            ai: None,
            account_id: Some(account.into()),
            seat_token_hash: Some("hash".into()),
            mcp_retirement: None,
            mcp_offer: None,
            mcp_upload: None,
            central_session: Some(vec![7; 32]),
            socket_pending: Some(uuid::Uuid::now_v7()),
            socket_owner: Some(uuid::Uuid::now_v7()),
            socket_lost: Some(9),
            participation_ended: false,
            deck_name: "Deck".into(),
            deck: Some(deck()),
            pool: Vec::new(),
            brought: None,
            review: None,
            off_list: false,
            said_ready: true,
            team: Some(1),
            joined_seq: Some(joined),
            delegate: None,
            hosted: None,
        }
    }

    /// A game leaves the running ones at once, and its record is not taken
    /// for one that was cut off while its last piece is on its way.
    #[test]
    fn a_game_that_has_just_ended_waits_for_its_records_end() {
        let mut lobby = Lobby::default();
        for (id, state) in [
            ("waits", LobbyState::Waiting),
            ("plays", LobbyState::Playing),
            ("ends", LobbyState::Playing),
        ] {
            let mut game = LobbyGame::blank(id.into(), 0);
            game.state = state;
            lobby.games.insert(id.into(), game);
        }
        let ended = 1000;
        lobby.games.get_mut("ends").unwrap().finish(ended);
        let unsettled = |now| {
            let mut ids: Vec<_> = lobby.unsettled(now).map(|game| &*game.id).collect();
            ids.sort_unstable();
            ids
        };
        let last = ended + SETTLES_WITHIN_SECS - 1;
        assert_eq!(unsettled(ended), ["ends", "plays"]);
        assert_eq!(unsettled(last), ["ends", "plays"]);
        assert_eq!(unsettled(last + 1), ["plays"]);
        assert!(lobby.running().all(|game| game.id == "plays"));
    }

    /// The engine is told which chairs an account sits in: a person's, and
    /// neither a seat bridge its host handed a chair to (no account of its
    /// own, so it plays on when the host is free to start another game) nor
    /// the house's, nor a chair nobody took.
    #[test]
    fn the_engine_is_told_which_chairs_an_account_sits_in() {
        let mut game = LobbyGame::blank("g".into(), 0);
        let person = occupied(0, "host", 1);
        let mut bridge = LobbySeat::open(1);
        bridge.delegate = Some(Delegate {
            mcp: false,
            by: "host".into(),
            name: "LLM-bridge".into(),
            ready: true,
            reported: false,
        });
        let mut house = LobbySeat::open(2);
        house.kind = SeatKind::Ai;
        house.ai = Some("expert".into());
        game.seats = vec![person, bridge, house, LobbySeat::open(3)];
        assert_eq!(game.seat_accounts(), [true, false, false, false]);
    }

    /// Four things have to be true before a chair may start a game, and the
    /// third is the one that is not obvious: a **reserved** chair — one a
    /// rematch room copied over, with an account and a deck but no token —
    /// would be a game its player cannot open a socket to. A token is only
    /// ever minted into a reply to the player it belongs to.
    /// A two-chair room hosted by `host`, filed under `id`.
    fn room_in(
        lobby: &mut Lobby,
        id: &str,
        name: &str,
        host: &str,
        created_at: u64,
        state: LobbyState,
    ) {
        let mut game = LobbyGame::room(
            id.to_string(),
            host.to_string(),
            "Deck".to_string(),
            deck(),
            2,
            name.to_string(),
            created_at,
        );
        game.state = state;
        lobby.games.insert(id.to_string(), game);
    }

    fn ids(rows: &[serde_json::Value]) -> Vec<String> {
        rows.iter()
            .map(|r| r["id"].as_str().unwrap_or_default().to_string())
            .collect()
    }

    #[test]
    fn a_range_change_warns_without_naming_a_private_card() {
        use baylee_core::preset::{EmperorRange, EmperorSettings, SpecialGameType};
        let mut game = LobbyGame::blank("g".into(), 0);
        game.state = LobbyState::Waiting;
        game.host = Some("host".into());
        game.seats = vec![occupied(0, "host", 1), occupied(1, "guest", 2)];
        let guest = game.seats[1].deck.as_mut().unwrap();
        guest.format = "freeform".into();
        let refused = baylee_cards::all()
            .find(|card| baylee_engine::emperor::unsupported(card).is_some())
            .unwrap();
        guest.cards = vec!["59 Forest".into(), format!("1 {}", refused.name())];
        game.review_decks(None, Some(1));
        for range in [
            EmperorRange::Wide,
            EmperorRange::Official,
            EmperorRange::Wide,
        ] {
            game.setup.game_type = Some(SpecialGameType::Emperor(EmperorSettings { range }));
            let warning = game.warning_for(&game.seats[1], "host").unwrap_or_default();
            assert_eq!(warning.emperor, range == EmperorRange::Official);
            assert!(warning.problems.is_empty());
        }
    }

    #[test]
    fn format_warnings_reach_claimed_chairs_but_never_observers_or_reservations() {
        let lobby = Lobby::default();
        let mut game = LobbyGame::blank("g".into(), 0);
        game.state = LobbyState::Waiting;
        game.host = Some("host".into());
        game.seats = vec![occupied(0, "host", 1), occupied(1, "guest", 2)];
        let guest = game.seats[1].deck.as_mut().unwrap();
        guest.format = "highlander".into();
        guest.cards = vec!["98 Forest".into(), "2 Sol Ring".into()];
        let names = crate::namebook::Names::default();
        let warning = |game: &LobbyGame, me: &str| {
            let row = serde_json::to_value(lobby.row(game, me, &names)).unwrap();
            row["seats"][1].get("deck_warning").cloned()
        };
        game.review_decks(None, Some(1));
        let report = warning(&game, "guest").unwrap();
        assert_eq!(report["format"], "highlander");
        assert_eq!(report["unchecked"], true);
        assert_eq!(report["catalog_missing"], true);
        assert_eq!(report["problems"][0]["kind"], "too_many_copies");
        assert_eq!(warning(&game, "host"), Some(report));
        assert!(warning(&game, "observer").is_none());
        // A host cannot repeatedly change a seated player's format to
        // discover what cards a different catalog would have rejected.
        game.rules = rules::RoomRules::of_pair(Some("commander".into()), None);
        game.review_decks(None, None);
        assert_eq!(warning(&game, "guest").unwrap()["format"], "commander");
        let changed = warning(&game, "host").unwrap();
        assert_eq!(changed["hidden"], serde_json::json!(["too_many_copies"]));
        assert_eq!(
            changed["problems"],
            serde_json::json!([{"kind":"leaders","have":0}])
        );
        assert!(warning(&game, "guest").unwrap().get("hidden").is_none());
        game.review_decks(None, Some(1));
        assert_eq!(warning(&game, "host"), warning(&game, "guest"));
        game.seats[1].seat_token_hash = None;
        assert!(warning(&game, "host").is_none());
        assert!(warning(&game, "guest").is_none());
        game.seats[1].seat_token_hash = Some("token".into());
        game.state = LobbyState::Playing;
        assert!(warning(&game, "host").is_none());
    }

    #[test]
    fn a_new_format_names_all_banned_cards_only_after_the_player_confirms() {
        use baylee_cardtext::{CardLine, HiddenViolation, PoolFacts, PoolFactsBody, Problem};
        use std::sync::Arc;
        let rows = ["Forest", "Sol Ring", "Mind Stone"]
            .into_iter()
            .map(|name| {
                let verdict = if name == "Forest" { "legal" } else { "banned" };
                CardLine {
                    index: baylee_cards::decks::by_name(name).unwrap().get(),
                    legalities: ["standard", "commander", "vintage"]
                        .map(|key| (key.to_owned(), verdict.to_owned()))
                        .into(),
                    printed: Vec::new(),
                }
            })
            .collect();
        let facts = Arc::new(PoolFacts::from(PoolFactsBody::assemble(Vec::new(), rows)));
        let mut game = LobbyGame::blank("g".into(), 0);
        game.host = Some("host".into());
        game.seats = vec![occupied(0, "host", 1), occupied(1, "guest", 2)];
        game.seats[1].deck.as_mut().unwrap().cards = vec![
            "98 Forest".into(),
            "1 Sol Ring".into(),
            "1 Mind Stone".into(),
        ];
        game.review_decks(Some(&facts), Some(1));
        for key in ["standard", "commander", "highlander"] {
            game.rules = rules::RoomRules::of_pair(Some(key.into()), None);
            game.review_decks(Some(&facts), None);
            let guest = &game.seats[1];
            let private = game.warning_for(guest, "guest").unwrap();
            let public = game.warning_for(guest, "host").unwrap();
            assert!(!public.unchecked && !public.catalog_missing);
            assert_eq!(public.hidden, [HiddenViolation::Banned]);
            assert!(public.problems.iter().all(|p| p.card().is_none()));
            let banned: std::collections::BTreeSet<_> = private
                .problems
                .iter()
                .filter_map(|p| {
                    if let Problem::Banned { card } = p {
                        Some(*card)
                    } else {
                        None
                    }
                })
                .collect();
            assert_eq!(
                banned,
                BTreeSet::from(
                    ["Sol Ring", "Mind Stone"]
                        .map(|name| baylee_cards::decks::by_name(name).unwrap().get())
                )
            );
            game.review_decks(Some(&facts), Some(1));
            assert_eq!(game.warning_for(&game.seats[1], "host"), Some(private));
        }
    }

    #[test]
    fn switching_to_giant_does_not_name_a_previously_legal_card_without_confirmation() {
        use baylee_cardtext::{HiddenViolation, Problem};
        let mut game = LobbyGame::blank("g".into(), 0);
        game.host = Some("host".into());
        game.seats = vec![occupied(0, "host", 1), occupied(1, "guest", 2)];
        game.seats[1].deck.as_mut().unwrap().cards =
            vec!["59 Forest".into(), "1 Erayo, Soratami Ascendant".into()];
        game.review_decks(None, Some(1));
        assert!(game.warning_for(&game.seats[1], "host").is_none());
        game.setup.two_headed_giant = true;
        game.setup.starting_life = 30;
        game.review_decks(None, None);
        let public = game.warning_for(&game.seats[1], "host").unwrap();
        assert!(public.problems.is_empty());
        assert_eq!(public.hidden, [HiddenViolation::Banned]);
        let private = game.warning_for(&game.seats[1], "guest").unwrap();
        assert!(matches!(
            private.problems.as_slice(),
            [Problem::Banned { .. }]
        ));
        game.review_decks(None, Some(1));
        assert_eq!(game.warning_for(&game.seats[1], "host"), Some(private));
    }

    #[test]
    fn giant_overlap_names_no_cards_and_needs_both_chairs_ready() {
        let mut game = LobbyGame::blank("g".into(), 0);
        game.host = Some("host".into());
        game.setup.two_headed_giant = true;
        game.setup.starting_life = 30;
        game.seats = ["host", "guest", "third", "fourth"]
            .into_iter()
            .enumerate()
            .map(|(at, name)| {
                let mut seat = occupied(at, name, at as u64);
                seat.team = Some(if at < 2 { 1 } else { 2 });
                seat.said_ready = true;
                let deck = seat.deck.as_mut().unwrap();
                deck.cards = vec!["59 Forest".into(), "1 Llanowar Elves".into()];
                seat
            })
            .collect();
        game.review_decks(None, None);
        let overlap = |game: &LobbyGame, account| {
            game.warning_for(&game.seats[0], account)
                .is_some_and(|warning| {
                    warning
                        .problems
                        .contains(&baylee_cardtext::Problem::TeamOverlap)
                })
        };
        assert!(overlap(&game, "host"));
        assert!(overlap(&game, "third"));
        let public = game.warning_for(&game.seats[0], "third").unwrap();
        assert!(public.problems.iter().all(|p| p.card().is_none()));
        game.seats[1].said_ready = false;
        assert!(!overlap(&game, "third"));
        assert!(!overlap(&game, "host"));
        game.seats[1].said_ready = true;
        game.seats[1].seat_token_hash = None;
        assert!(!overlap(&game, "host"));
        assert!(!overlap(&game, "third"));
    }

    #[test]
    fn team_names_only_reach_participants_in_their_room_and_game() {
        let lobby = Lobby::default();
        let mut game = LobbyGame::blank("g".into(), 0);
        game.host = Some("host".into());
        game.seats = vec![occupied(0, "host", 1), occupied(1, "guest", 2)];
        game.seats[0].team = Some(2);
        let cmd = baylee_protocol::seating::TeamNameCommand {
            team: 2,
            name: "Ravens".into(),
            revision: 0,
        };
        assert_eq!(game.team_names.rename(&cmd, [2].into_iter()), Ok(true));
        let names = crate::namebook::Names::default();
        for state in [LobbyState::Waiting, LobbyState::Playing] {
            game.state = state;
            for me in ["host", "guest"] {
                let row = serde_json::to_value(lobby.row(&game, me, &names)).unwrap();
                assert_eq!(row["team_names"]["labels"][1], "Ravens");
            }
            let other = serde_json::to_value(lobby.row(&game, "observer", &names)).unwrap();
            assert!(other.get("team_names").is_none());
        }
    }

    #[test]
    fn own_seat_discovery_is_bounded_stable_private_and_excludes_reservations() {
        let mut lobby = Lobby::default();
        for index in 0..40 {
            let id = format!("own-{index:02}");
            room_in(
                &mut lobby,
                &id,
                "private name",
                "owner",
                index,
                LobbyState::Waiting,
            );
            lobby.games.get_mut(&id).unwrap().seats[0] = occupied(0, "owner", 0);
        }
        for (id, owner, state, token, ended) in [
            ("live-a", "owner", LobbyState::Playing, true, false),
            ("live-b", "owner", LobbyState::Playing, true, false),
            ("finished", "owner", LobbyState::Over, true, false),
            ("reserved", "owner", LobbyState::Waiting, false, false),
            ("conceded", "owner", LobbyState::Playing, true, true),
            ("stranger", "someone-else", LobbyState::Playing, true, false),
        ] {
            room_in(&mut lobby, id, "hidden deck and name", owner, 100, state);
            let game = lobby.games.get_mut(id).unwrap();
            game.seats[0] = occupied(0, owner, 0);
            game.seats[0].participation_ended = ended;
            if !token {
                game.seats[0].seat_token_hash = None;
            }
            // A running, accepted rematch is resumable; an unclaimed one is not.
            if id == "live-a" || id == "reserved" {
                game.parent = Some("old".into());
            }
        }
        let seats = lobby.resumable_for("owner");
        assert_eq!(seats.len(), 32);
        assert_eq!(
            seats[0],
            serde_json::json!({"game_id":"live-a", "seat":0, "playing":true})
        );
        assert_eq!(seats[1]["game_id"], "live-b");
        assert_eq!(seats[2]["game_id"], "own-39");
        assert_eq!(seats.last().unwrap()["game_id"], "own-10");
        assert_eq!(
            lobby.resumable_for("owner"),
            seats,
            "HashMap iteration never decides priority"
        );
        assert!(lobby.resumable_for("unknown").is_empty());
        assert_eq!(lobby.resumable_for("someone-else").len(), 1);
        for seat in seats {
            assert_eq!(seat.as_object().unwrap().len(), 3);
        }
        for id in ["finished", "reserved", "conceded", "stranger"] {
            assert_eq!(lobby.games[id].resumable_seat("owner"), None);
        }
    }

    fn names_of(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(id, name)| ((*id).to_string(), (*name).to_string()))
            .collect()
    }

    fn lobby() -> (Lobby, crate::namebook::Names) {
        let mut lobby = Lobby::default();
        // Two waiting and two playing, with a tie on `created_at` so the id
        // has something to break.
        room_in(&mut lobby, "b", "Second", "amy", 100, LobbyState::Waiting);
        room_in(&mut lobby, "a", "First", "bob", 100, LobbyState::Waiting);
        room_in(&mut lobby, "c", "Older", "amy", 50, LobbyState::Waiting);
        room_in(&mut lobby, "d", "Running", "bob", 200, LobbyState::Playing);
        room_in(
            &mut lobby,
            "e",
            "Also running",
            "amy",
            10,
            LobbyState::Playing,
        );
        (lobby, names_of(&[("amy", "Amy"), ("bob", "Bob")]).into())
    }

    #[test]
    fn same_deck_only_shows_public_rows_to_claimed_chairs() {
        let lobby = Lobby::default();
        let names = crate::namebook::Names::default();
        let mut game = LobbyGame::blank("shared".into(), 0);
        game.state = LobbyState::Waiting;
        game.host = Some("host".into());
        game.setup.modes.same_deck = true;
        game.seats = vec![occupied(0, "host", 1), occupied(1, "guest", 2)];
        let host = game.seats[0].deck.as_mut().unwrap();
        host.cards = vec!["60 Island # private".into()];
        host.description = Some("private".into());
        let listing =
            |game: &LobbyGame, me: &str| serde_json::to_value(lobby.row(game, me, &names)).unwrap();
        for me in ["host", "guest"] {
            let row = listing(&game, me);
            assert_eq!(row["shared_deck"]["cards"][0], "60 Island");
            assert!(!row.to_string().contains("private"));
        }
        assert!(listing(&game, "observer").get("shared_deck").is_none());
        game.seats[1].seat_token_hash = None;
        assert!(listing(&game, "guest").get("shared_deck").is_none());
    }

    #[test]
    fn the_listing_names_modes_only_for_the_table_that_plays_them() {
        let (mut lobby, names) = lobby();
        let modes = baylee_core::preset::TableModes::supported();
        lobby.games.get_mut("a").unwrap().setup.modes = modes.clone();
        let rows = lobby.list_for("amy", &names);
        let row = |id: &str| rows.iter().find(|r| r["id"] == id).unwrap();
        assert_eq!(row("a")["setup"]["modes"], serde_json::json!(modes));
        assert!(row("b")["setup"].get("modes").is_none());
    }

    /// A handle does not say who is a guest, so the listing does, by the host
    /// and by the chair, and of an account it says nothing of the kind.
    #[test]
    fn the_listing_tells_a_guest_from_an_account() {
        let (lobby, _) = lobby();
        let names = crate::namebook::Names::with_guests(
            names_of(&[("amy", "Amy"), ("bob", "Bob")]),
            &["bob"],
        );
        let rows = lobby.list_for("amy", &names);
        let row = |id: &str| rows.iter().find(|r| r["id"] == id).expect("listed");
        assert_eq!(row("a")["host_guest"], true, "bob hosts a");
        assert_eq!(row("a")["seats"][0]["guest"], true, "and sits there");
        assert_eq!(row("b")["host_guest"], false, "amy hosts b");
        assert_eq!(row("b")["seats"][0]["guest"], false);
    }

    /// **The order is total and paging is a partition of it.** Games live in
    /// a `HashMap`, so before there were pages the listing came out in
    /// whatever order the map felt like — invisible while there was only
    /// ever one page, and a listing that hands out rows twice and drops
    /// others as soon as there is a second.
    ///
    /// Waiting rooms first, then the newest, then the id, so two rooms
    /// opened in the same second never swap places between requests. The
    /// partition is the assertion that matters: every page concatenated is
    /// the whole listing, once each.
    #[test]
    fn the_listing_has_one_order_and_every_page_is_a_slice_of_it() {
        let (lobby, names) = lobby();
        let all = |offset, limit| {
            lobby.page_for(
                "amy",
                &names,
                &LobbyQuery {
                    offset,
                    limit: Some(limit),
                    ..LobbyQuery::default()
                },
            )
        };

        let (rows, total) = all(0, 100);
        assert_eq!(total, 5);
        assert_eq!(
            ids(&rows),
            vec!["a", "b", "c", "d", "e"],
            "waiting first, then newest, then the id breaking the tie"
        );
        assert_eq!(
            ids(&all(0, 100).0),
            ids(&rows),
            "and the same order on the next request, whatever the map does"
        );

        let mut walked = Vec::new();
        for page in 0..3 {
            let (rows, count) = all(page * 2, 2);
            assert_eq!(count, total, "the total is of the listing, not the page");
            walked.extend(ids(&rows));
        }
        assert_eq!(walked, ids(&rows), "no row handed out twice and none lost");
        assert!(
            all(5, 2).0.is_empty(),
            "and walking past the end is an empty page rather than a wrap"
        );
    }

    /// A finished table is in no listing at all — not the page, not the
    /// unpaged list, and not the roll of who is sitting down. It is the one
    /// state that is filtered in three places, so it is asked in three.
    #[test]
    fn a_finished_table_is_in_no_listing() {
        let (mut lobby, names) = lobby();
        assert_eq!(lobby.seated_accounts(), vec!["amy", "bob"]);

        for id in ["a", "b", "c", "d"] {
            lobby.games.get_mut(id).expect("filed").state = LobbyState::Over;
        }
        let (rows, total) = lobby.page_for("amy", &names, &LobbyQuery::default());
        assert_eq!((ids(&rows), total), (vec!["e".to_string()], 1));
        assert_eq!(ids(&lobby.list_for("amy", &names)), vec!["e"]);
        assert_eq!(
            lobby.seated_accounts(),
            vec!["amy"],
            "and nobody is still sitting at a table that is over"
        );
    }

    /// The search box reads the table's name **and** its host's, because a
    /// player looking for a table knows one or the other and rarely both —
    /// and the host is matched on the display name a client sees, not on the
    /// account id it never gets.
    #[test]
    fn the_search_box_reads_a_name_and_a_host() {
        let (lobby, names) = lobby();
        let find = |q: &str, waiting_only| {
            let (rows, _) = lobby.page_for(
                "amy",
                &names,
                &LobbyQuery {
                    q: q.to_string(),
                    waiting_only,
                    ..LobbyQuery::default()
                },
            );
            ids(&rows)
        };

        assert_eq!(find("", false), vec!["a", "b", "c", "d", "e"]);
        assert_eq!(
            find("   ", false),
            vec!["a", "b", "c", "d", "e"],
            "blank is no search"
        );
        assert_eq!(find("first", false), vec!["a"], "case does not matter");
        assert_eq!(find("RUNN", false), vec!["d", "e"]);
        assert_eq!(
            find("bob", false),
            vec!["a", "d"],
            "the host's display name, which is what a client is shown"
        );
        assert!(
            find("amy@example.test", false).is_empty(),
            "and not an account id, which no listing carries"
        );
        assert_eq!(
            find("", true),
            vec!["a", "b", "c"],
            "waiting only leaves out the tables already playing"
        );
        assert_eq!(find("runn", true), Vec::<String>::new());
    }

    /// A page size is a cap and not a suggestion: the listing is built by
    /// rendering every row, so an unbounded `limit` makes one request as
    /// expensive as the whole lobby is large. Nought is not a page either.
    #[test]
    fn a_page_size_is_clamped_at_both_ends() {
        let page = |limit| {
            LobbyQuery {
                limit,
                ..LobbyQuery::default()
            }
            .page()
        };
        assert_eq!(page(None), LobbyQuery::DEFAULT_LIMIT);
        assert_eq!(page(Some(0)), 1, "a page of nothing is not a page");
        assert_eq!(page(Some(10)), 10);
        assert_eq!(page(Some(LobbyQuery::MAX_LIMIT + 1)), LobbyQuery::MAX_LIMIT);
        assert_eq!(page(Some(usize::MAX)), LobbyQuery::MAX_LIMIT);
    }

    /// The same query arrives typed from `GET /lobby/games` and as **text**
    /// from the lobby socket, whose token and query come out of one query
    /// string and are flattened — and a flattened struct is deserialized
    /// from a map of strings, so `offset=8` reached a `usize` field as
    /// `"8"` and was refused. Both readings are now one struct, so the two
    /// routes cannot drift.
    ///
    /// An unreadable number is the default rather than a `400`: a listing is
    /// not worth refusing over a typo in a page number.
    #[test]
    fn a_query_reads_the_same_written_as_text_or_as_numbers() {
        let typed: LobbyQuery =
            serde_json::from_str(r#"{"q":"x","offset":8,"limit":5,"waiting_only":true}"#)
                .expect("the typed shape");
        let text: LobbyQuery =
            serde_json::from_str(r#"{"q":"x","offset":"8","limit":"5","waiting_only":"true"}"#)
                .expect("the flattened shape");
        assert_eq!(
            (typed.offset, typed.limit, typed.waiting_only),
            (8, Some(5), true)
        );
        assert_eq!(
            (text.offset, text.limit, text.waiting_only),
            (typed.offset, typed.limit, typed.waiting_only)
        );

        let junk: LobbyQuery =
            serde_json::from_str(r#"{"offset":"eight","limit":"lots","waiting_only":"perhaps"}"#)
                .expect("a typo is not a refusal");
        assert_eq!(
            (junk.offset, junk.limit, junk.waiting_only),
            (0, None, false)
        );
        assert_eq!(junk.page(), LobbyQuery::DEFAULT_LIMIT);

        let empty: LobbyQuery = serde_json::from_str("{}").expect("a caller that asks for nothing");
        assert_eq!(
            (empty.offset, empty.limit, empty.waiting_only, empty.q),
            (0, None, false, String::new())
        );
        for yes in ["true", "1", "yes"] {
            let q: LobbyQuery =
                serde_json::from_str(&format!(r#"{{"waiting_only":"{yes}"}}"#)).expect("a flag");
            assert!(q.waiting_only, "{yes}");
        }
    }

    #[test]
    fn a_reserved_chair_is_not_a_ready_one() {
        let ready = occupied(0, "someone", 0);
        assert!(ready.ready());

        for spoil in [
            (|s: &mut LobbySeat| s.account_id = None) as fn(&mut LobbySeat),
            |s: &mut LobbySeat| s.deck = None,
            |s: &mut LobbySeat| s.seat_token_hash = None,
            |s: &mut LobbySeat| s.said_ready = false,
        ] {
            let mut seat = ready.clone();
            spoil(&mut seat);
            assert!(!seat.ready(), "a chair missing one of the four was ready");
        }

        let mut ai = LobbySeat::open(1);
        ai.kind = SeatKind::Ai;
        assert!(
            ai.ready(),
            "an AI the host gave no deck plays the house deck, so there is \
             nothing left to wait for"
        );
    }

    /// Standing up leaves nothing of the last occupant behind — a seat is
    /// reset in three places and each one that forgot a field left
    /// something. The team is the exception on purpose: it is the table's
    /// shape, which nobody changed by standing up.
    #[test]
    fn vacating_a_chair_keeps_the_chair_and_the_side_and_nothing_else() {
        let mut seat = occupied(3, "someone", 9);
        seat.kind = SeatKind::Ai;
        seat.vacate();

        let mut expected = LobbySeat::open(3);
        expected.team = Some(1);
        assert_eq!(seat.seat, 3);
        assert_eq!(seat.team, Some(1), "the side is the table's, not theirs");
        assert_eq!(seat.account_id, None);
        assert_eq!(seat.seat_token_hash, None);
        assert_eq!(seat.central_session, None);
        assert_eq!(seat.socket_pending, None);
        assert_eq!(seat.socket_owner, None);
        assert_eq!(seat.deck_name, String::new());
        assert!(seat.deck.is_none());
        assert!(!seat.said_ready);
        assert_eq!(seat.joined_seq, None);
        assert_eq!(seat.kind, SeatKind::Human, "an emptied chair is a person's");
        assert!(seat.ai.is_none());
        // Field by field above, and then the whole struct: `Debug` prints
        // every field it has, so a field added to `LobbySeat` and forgotten
        // by `vacate` shows up here without this test being touched.
        assert_eq!(
            format!("{seat:?}"),
            format!("{expected:?}"),
            "a field vacate forgot"
        );
    }

    /// The mirror, and the same trap: everything travels to the next table
    /// except the two that must not. A seat token names one game for the
    /// whole of its life, and saying ready is a statement about *this*
    /// table that only the player pressing the button gets to make.
    #[test]
    fn a_chair_at_the_next_table_brings_everything_but_its_token_and_its_yes() {
        let seat = occupied(2, "someone", 4);
        let next = seat.again();

        assert_eq!(next.seat_token_hash, None);
        assert_eq!(next.central_session, None);
        assert_eq!(next.socket_pending, None);
        assert_eq!(next.socket_owner, None);
        assert_eq!(next.socket_lost, None);
        assert!(!next.said_ready);

        let mut without = next;
        without.seat_token_hash = seat.seat_token_hash.clone();
        without.central_session.clone_from(&seat.central_session);
        without.socket_pending = seat.socket_pending;
        without.socket_owner = seat.socket_owner;
        without.socket_lost = seat.socket_lost;
        without.said_ready = seat.said_ready;
        assert_eq!(
            format!("{without:?}"),
            format!("{seat:?}"),
            "something else was left behind, or invented"
        );
    }

    /// Arrival order and not seat order: the chairs of a room are taken in
    /// whatever order people pick them, so "who has been here longest" is
    /// the only answer that does not depend on where they chose to sit. A
    /// room this leaves with no host has nobody to arrange it.
    #[test]
    fn the_room_is_handed_to_whoever_has_been_here_longest() {
        let mut room = LobbyGame::room(
            "room".into(),
            "host".into(),
            "Deck".into(),
            deck(),
            4,
            "Table".into(),
            0,
        );
        // Seat 3 sat down before seat 1, and an AI chair is nobody.
        room.seats[3] = occupied(3, "early", 1);
        room.seats[1] = occupied(1, "late", 2);
        room.seats[2].kind = SeatKind::Ai;

        assert!(room.hosted_by("host"));
        assert!(!room.hosted_by("early"));

        assert!(room.hand_over_host());
        assert!(
            room.hosted_by("early"),
            "the earliest arrival takes it, whichever chair they are in"
        );

        // The chair the first host was in empties; the next-earliest
        // arrival takes it. (While they are still seated they would take it
        // straight back, which is the same rule.)
        room.seats[0].vacate();
        assert!(room.hand_over_host());
        assert!(room.hosted_by("late"));

        room.seats[1].vacate();
        room.seats[3].vacate();
        assert!(
            !room.hand_over_host(),
            "a room with nobody left to arrange it says so"
        );
    }

    /// #292: a deleted account leaves nothing of itself at any table, in
    /// any state: no chair holds its account, seat token or deck, and no
    /// table names it as host. A waiting room passes to the next player or
    /// closes; a running game keeps running.
    #[test]
    fn a_deleted_account_leaves_every_table() {
        let mut lobby = Lobby::default();
        for (id, state) in [
            ("waiting", LobbyState::Waiting),
            ("alone", LobbyState::Waiting),
            ("playing", LobbyState::Playing),
            ("over", LobbyState::Over),
        ] {
            room_in(&mut lobby, id, id, "gone", 0, state);
        }
        for id in ["waiting", "playing", "over"] {
            lobby.games.get_mut(id).unwrap().seats[1] = occupied(1, "stays", 5);
        }
        assert!(lobby.forget_account("gone", 100));

        for game in lobby.games.values() {
            assert!(!game.hosted_by("gone"), "{} still names it host", game.id);
            for chair in &game.seats {
                assert_ne!(chair.account_id.as_deref(), Some("gone"), "{}", game.id);
                if chair.account_id.is_none() {
                    assert_eq!(chair.seat_token_hash, None, "{}", game.id);
                    assert!(
                        chair.deck.is_none() && chair.deck_name.is_empty(),
                        "{}",
                        game.id
                    );
                }
            }
        }
        let state = |id: &str| lobby.games[id].state;
        assert!(lobby.games["waiting"].hosted_by("stays"), "passed on");
        assert_eq!(state("waiting"), LobbyState::Waiting);
        assert_eq!(state("alone"), LobbyState::Over, "nobody to take it");
        assert_eq!(state("playing"), LobbyState::Playing, "the game plays on");
        assert_eq!(
            lobby.games["playing"].seats[1].account_id.as_deref(),
            Some("stays")
        );
        assert!(!lobby.forget_account("gone", 101), "nothing left of it");
    }

    /// The house plays its guest's own deck outside Commander, and an AI what
    /// its host lent. Those chairs stay when the account goes, and their decks
    /// no longer say whose they were, nor pass for the shelf's.
    #[test]
    fn a_deleted_account_is_named_by_no_deck_left_at_a_table() {
        let mut lobby = Lobby::default();
        room_in(&mut lobby, "g", "g", "left", 0, LobbyState::Playing);
        let deck = |owner: &str| {
            let mut deck = occupied(0, "left", 0).deck.expect("a deck");
            owner.clone_into(&mut deck.account_id);
            deck.description = Some("their words".to_owned());
            deck
        };
        let mut house = LobbySeat::open(1);
        house.kind = SeatKind::Ai;
        house.deck = Some(deck("left"));
        house.pool = ["left", "stays"]
            .map(|owner| pool::Pooled::from(deck(owner)))
            .into();
        lobby.games.get_mut("g").unwrap().seats[1] = house;
        assert!(lobby.forget_account("left", 1));

        let chair = &lobby.games["g"].seats[1];
        let left = chair.deck.as_ref().expect("the house plays on");
        assert_eq!((&*left.account_id, &left.description), (GONE_OWNER, &None));
        let owners: Vec<&str> = chair.pool.iter().map(|d| &*d.deck.account_id).collect();
        assert_eq!(owners, [GONE_OWNER, "stays"]);
    }

    /// An engine names the seats whose part in the game is over; one that
    /// names a chair the table does not have is not believed in any of them.
    #[test]
    fn an_engine_ends_the_part_of_chairs_the_table_has_and_of_no_others() {
        let table = || {
            let mut game = LobbyGame::blank("g".into(), 0);
            game.seats = vec![occupied(0, "a", 1), occupied(1, "b", 2)];
            game.state = LobbyState::Playing;
            game
        };
        let ended = |game: &LobbyGame| -> Vec<bool> {
            game.seats.iter().map(|s| s.participation_ended).collect()
        };
        for bad in [&[2][..], &[1, 2], &[u32::MAX], &[0, 1, 0], &[0, 0, 0, 0]] {
            let mut game = table();
            assert!(!game.end_participation(bad), "{bad:?}");
            assert_eq!(ended(&game), [false, false], "{bad:?}");
        }
        let mut game = table();
        assert!(!game.end_participation(&[]), "nothing to end");
        assert!(game.end_participation(&[1]));
        assert_eq!(ended(&game), [false, true]);
        assert!(!game.end_participation(&[1]), "already");
        assert!(game.end_participation(&[0, 1]), "one of them new");
        for state in [LobbyState::Waiting, LobbyState::Over] {
            let mut game = table();
            game.state = state;
            assert!(!game.end_participation(&[0]));
            assert_eq!(ended(&game), [false, false]);
        }
    }

    #[test]
    fn a_chair_is_gone_back_to_only_by_its_player_while_the_game_goes_on() {
        let mut game = LobbyGame::blank("g".into(), 0);
        game.seats = vec![occupied(0, "a", 1), occupied(1, "b", 2)];
        game.state = LobbyState::Playing;
        assert_eq!(game.resumable_seat("b"), Some(1));
        assert_eq!(game.resumable_seat("c"), None);
        assert_eq!(game.resumable_seat(""), None);
        game.seats[1].participation_ended = true;
        assert_eq!(game.resumable_seat("b"), None);
        game.seats[0].seat_token_hash = None;
        assert_eq!(game.resumable_seat("a"), None, "a chair kept for it");
        game.seats[0].seat_token_hash = Some("hash".into());
        game.state = LobbyState::Over;
        assert_eq!(game.resumable_seat("a"), None);
    }

    /// The host goes with the chair it handed to a bridge, and the table
    /// with the last person at it.
    #[test]
    fn a_host_who_leaves_takes_the_bridges_it_seated_along() {
        let bridge = |seat: usize, by: &str| {
            let mut chair = LobbySeat::open(seat);
            chair.delegate = Some(Delegate {
                mcp: false,
                by: by.into(),
                name: "LLM-x".into(),
                ready: true,
                reported: false,
            });
            chair
        };
        let mut lobby = Lobby::default();
        let mut game = LobbyGame::blank("g".into(), 0);
        game.host = Some("a".into());
        game.seats = vec![
            occupied(0, "a", 1),
            bridge(1, "a"),
            occupied(2, "b", 5),
            bridge(3, "b"),
        ];
        lobby.games.insert("g".into(), game);
        assert!(lobby.leave_waiting_rooms("stranger", 9).is_empty());
        assert_eq!(lobby.leave_waiting_rooms("a", 9), ["g"]);
        let game = &lobby.games["g"];
        assert_eq!(game.host.as_deref(), Some("b"));
        let taken: Vec<bool> = game.seats.iter().map(LobbySeat::occupied).collect();
        assert_eq!(taken, [false, false, true, true]);
        assert!(game.seats[0].seat_token_hash.is_none());
        assert_eq!(lobby.leave_waiting_rooms("b", 9), ["g"]);
        let game = &lobby.games["g"];
        assert_eq!(game.state, LobbyState::Over, "a bridge hosts nothing");
        assert!(game.seats.iter().all(|s| !s.occupied()));
        assert!(lobby.leave_waiting_rooms("b", 9).is_empty(), "once");
    }

    /// The listing is every signed-in player's, strangers included: names and
    /// facts, and nothing that opens a door or names an account.
    #[test]
    fn the_listing_tells_no_secret_and_no_account() {
        let mut lobby = Lobby::default();
        let mut game = LobbyGame::blank("table".into(), 1);
        game.state = LobbyState::Waiting;
        game.name = "Table".into();
        game.host = Some("account-host".into());
        game.password_hash = Some("secret-password".into());
        game.engine_token_hash = Some("secret-engine".into());
        game.engine_job = Some("secret-job".into());
        game.agent_id = Some("secret-agent".into());
        let mut host = occupied(0, "account-host", 1);
        host.seat_token_hash = Some("secret-seat".into());
        host.deck.as_mut().unwrap().cards = vec!["60 Secret Tech".into()];
        host.deck.as_mut().unwrap().id = "secret-deck-id".into();
        let mut bridge = LobbySeat::open(1);
        bridge.delegate = Some(Delegate {
            mcp: false,
            by: "account-host".into(),
            name: "LLM-x".into(),
            ready: false,
            reported: false,
        });
        let mut hosted = LobbySeat::open(2);
        hosted.hosted = Some(HostedChair {
            order: "secret-order".into(),
            host: "secret-host".into(),
            profile: "p".into(),
            label: "Label".into(),
            vendor: "V".into(),
            model: "m".into(),
            note: None,
        });
        game.seats = vec![host, bridge, hosted];
        lobby.games.insert("table".into(), game);
        let names: crate::namebook::Names = names_of(&[("account-host", "Host#0001")]).into();
        for me in ["stranger", "", "account-host"] {
            let row = &lobby.list_for(me, &names)[0];
            let text = row.to_string();
            for hidden in ["secret", "Secret", "account-"] {
                assert!(!text.contains(hidden), "{hidden} to {me:?}: {text}");
            }
            assert_eq!(row["locked"], true);
            assert_eq!(row["host"], "Host#0001");
            assert_eq!(row["seats"][1]["player"], "LLM-x");
            assert_eq!(row["seats"][1]["delegated_by"], "Host#0001");
            let mine = me == "account-host";
            assert_eq!(row["yours"], mine);
            assert_eq!(row["seats"][0]["you"], mine);
            assert_eq!(
                row["seats"][1]["you"], false,
                "a bridge's chair is nobody's"
            );
        }
    }

    #[test]
    fn restored_challenge_and_tower_games_are_hidden_from_public_listings_but_remain_resumable() {
        use baylee_protocol::execution::{Identity, Variant};

        let (mut lobby, names) = lobby();
        // Give Amy a live token on every table so `resumable` can see her chairs.
        for game in lobby.games.values_mut() {
            if let Some(seat) = game
                .seats
                .iter_mut()
                .find(|s| s.account_id.as_deref() == Some("amy"))
            {
                seat.seat_token_hash = Some("tok-hash".into());
            }
        }
        // `e` is Amy's running table: mark it restored (frozen across a restart).
        lobby.games.get_mut("e").unwrap().kept = Kept::Restored;
        // `b` is a private Central challenge.
        lobby.games.get_mut("b").unwrap().challenge = Some([7u8; 16]);
        // `c` is a solo Tower run.
        lobby.games.get_mut("c").unwrap().execution = Some(Identity::native(
            Variant::Tower,
            baylee_build::short(),
            baylee_build::COMMIT,
            1,
        ));

        let (rows, total) = lobby.page_for("bob", &names, &LobbyQuery::default());
        assert_eq!(
            (ids(&rows), total),
            (vec!["a".to_string(), "d".to_string()], 2),
            "page() must hide restored, challenge, and tower games"
        );
        let mut unpaged = ids(&lobby.list_for("bob", &names));
        unpaged.sort();
        assert_eq!(
            unpaged,
            vec!["a".to_string(), "d".to_string()],
            "tables() must hide restored, challenge, and tower games"
        );

        // Seated player still finds her restored/challenge/tower seats via resumable().
        let resumable_ids: Vec<String> = lobby
            .resumable("amy")
            .into_iter()
            .map(|seat| seat.game_id)
            .collect();
        assert!(
            resumable_ids.contains(&"e".to_string()),
            "restored game stays resumable for its seated player: {resumable_ids:?}"
        );

        // Once the restored game attaches an engine (`Kept::Whole`), it appears again.
        lobby.games.get_mut("e").unwrap().kept = Kept::Whole;
        let (rows_after, total_after) = lobby.page_for("bob", &names, &LobbyQuery::default());
        assert_eq!(total_after, 3);
        assert!(ids(&rows_after).contains(&"e".to_string()));
    }
}
