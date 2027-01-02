//! A serial, account-bound queue worker and an independent game socket. The
//! home lobby, presence, chat and its gateway session remain live throughout.
use crate::{
    DuelCommand, DuelPhase, InstalledHost,
    lobby::{
        LobbyState,
        central::{self, decks::rated::RatedCards},
    },
    net::{NetworkHost, SeatTicket, replica::Table},
};
use baylee_account::{
    Error, RankedConsent, RankedHost, RankedPlay, SeatRefusal,
    clerk::Clerk,
    ranked::{
        Format, Id, QueueState, Request, Response, ai::AiOpponents, bar::Bar, replica::SeatStatus,
    },
};
use baylee_client_core::lobby::Screen;
use baylee_core::ids::PlayerId;
use bevy::prelude::*;
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};
use uuid::Uuid;
use web_time::Instant;

pub(in crate::lobby) mod consent;
mod deck;
pub(super) use deck::Rejection;
mod host_documents;
mod preview;
pub(crate) use preview::{clear_preview, matches_deck, preview};
pub(crate) mod public;
mod replication;
mod room_rating;
pub(in crate::lobby) use room_rating::recorded_deck;
pub(crate) use room_rating::{
    RoomRating, install_room_rating, request_room_rating, room_rating_status,
};

enum Reply {
    Frozen(u64, Result<deck::Frozen, deck::FreezeError>),
    Queue(Request, Result<QueueState, Error>),
    Seat(Box<SeatReply>),
    Accepted(Result<(), Error>),
    Renewed(
        baylee_account::ranked::replica::Fence,
        Result<Instant, Error>,
    ),
    Authority(Request, Result<Box<replication::Route>, Error>),
    /// Central keeps this player out of ranked matches: the search was refused.
    Barred(Request, Bar),
    Submitted(Id, Result<replication::Submission, Error>),
    Opponent(Id, Result<Opponent, Error>),
}

struct SeatReply {
    host: Option<RankedHost>,
    play: Result<Option<RankedPlay>, Error>,
    /// The host did not take the decks: `play` is then an error.
    refused: Option<Rejection>,
}

type Inbox = Arc<Mutex<Option<Reply>>>;

#[derive(Resource)]
pub(crate) struct RankedSocket {
    pub(crate) generation: u64,
    pub(crate) look: Option<baylee_account::advent::Equipment>,
    pub(crate) match_id: Id,
    pub(crate) game_id: Id,
    pub(crate) protected: bool,
    /// This player's seat and, when the opponent is an AI, its badge, as
    /// the assignment said: the table wears it from its first frame, before
    /// Central's list of participants confirms it.
    pub(crate) seat: u8,
    pub(crate) opponent_ai: Option<baylee_account::ranked::ai::AiBadge>,
    pub(crate) format: Format,
    pub(crate) arrival_deck: Option<ArrivalDeck>,
    pub(crate) decks: [Option<super::SeatDeck>; 2],
    /// The first question for `decks` has come back, whatever it brought.
    /// The next one is seconds away, so nobody waits for it.
    pub(crate) decks_heard: bool,
}

impl RankedSocket {
    #[cfg(test)]
    pub(crate) fn for_test() -> Self {
        Self {
            generation: 1,
            look: None,
            match_id: Uuid::now_v7().into_bytes(),
            game_id: Uuid::now_v7().into_bytes(),
            protected: true,
            seat: 0,
            opponent_ai: None,
            format: Format::Standard,
            decks: [None, None],
            decks_heard: false,
            arrival_deck: None,
        }
    }

    pub(crate) fn deck_details(&self, seat: u8) -> Option<&super::SeatDeck> {
        self.decks.get(usize::from(seat))?.as_ref()
    }
}

/// The local player's own frozen deck only. Other seats never receive it.
pub(crate) struct ArrivalDeck {
    pub(crate) name: String,
    pub(crate) rating: Option<baylee_account::ranked::DeckPreview>,
    pub(crate) pool: Arc<[baylee_account::ranked::PoolEntry]>,
}

/// What was confirmed of both seats while the game ran, for the hover cards
/// under its result. The transport is gone with [`RankedSocket`]: this one
/// asks nothing, renews nothing and leaves with the table.
#[derive(Resource)]
pub(crate) struct PlayedTable(pub(crate) RankedSocket);

pub(crate) fn close_game_transport(
    mut commands: Commands,
    live: Option<Res<RankedSocket>>,
    mut state: ResMut<LobbyState>,
) {
    let worker = &mut state.bypass_change_detection().ranked_net;
    if let Some(socket) = live.as_deref()
        && worker.played == Some(socket.match_id)
        && matches!(&worker.queue, QueueState::Assigned { assignment, .. } if assignment.match_id == socket.match_id)
    {
        // Wake the normal serial worker once. Its in-flight guard, retry
        // backoff and account checks still apply to the receipt.
        worker.next = Some(Instant::now());
    }
    if live.is_some() {
        commands.remove_resource::<InstalledHost>();
        commands.queue(|world: &mut World| {
            if let Some(socket) = world.remove_resource::<RankedSocket>() {
                world.insert_resource(PlayedTable(socket));
            }
        });
    }
}

pub(crate) fn clear_game_marker(mut commands: Commands, live: Option<Res<RankedSocket>>) {
    if live.is_some() {
        commands.remove_resource::<InstalledHost>();
        commands.remove_resource::<RankedSocket>();
    }
    commands.remove_resource::<PlayedTable>();
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "queue admission, game transport, deck preview and public reads advance independently"
)]
pub(crate) struct Worker {
    pub(crate) queue: QueueState,
    /// Whether Central has said how the queue stands in this session.
    heard: bool,
    pub(crate) needs_deck: bool,
    pub(crate) busy: bool,
    pub(crate) error: Option<Error>,
    /// Specific client-side ranked deck rejection reason (e.g. shape, coverage
    /// or legality) discovered before queuing.
    pub(super) deck_rejection: Option<Rejection>,
    /// What keeps this player out of ranked matches, as Central said when it
    /// refused their last search.
    pub(super) barred: Option<Bar>,
    /// The match whose host refused the decks. Its refusal stays on the desk
    /// after the match is gone, until the player searches or picks a deck.
    refused_match: Option<Id>,
    pub(crate) board: Option<Response>,
    pub(crate) board_busy: bool,
    pub(crate) board_error: Option<Error>,
    pub(crate) board_resolved: Option<public::ResolvedBoard>,
    pub(crate) preview: Option<(Format, Uuid, baylee_account::ranked::DeckPreview)>,
    pub(crate) preview_busy: bool,
    pub(crate) preview_error: Option<Error>,
    preview_jobs: preview::Jobs,
    room_ratings: room_rating::Session,
    pub(crate) revision: u64,
    pub(crate) played: Option<Id>,
    table: Table,
    session: Option<central::Handle>,
    inbox: Option<Inbox>,
    selecting: Option<(u64, Format, deck::Source)>,
    frozen: Option<(Id, Arc<deck::Frozen>)>,
    host: Option<RankedHost>,
    consent: Option<RankedConsent>,
    documents: Option<Arc<baylee_account::RankedHostDocuments>>,
    displayed_documents: Option<Arc<baylee_account::RankedHostDocuments>>,
    host_choice: Option<bool>,
    accepting: bool,
    pending_accepted_terms: Vec<(String, String)>,
    auto_approved_fence: Option<baylee_account::ranked::replica::Fence>,
    auto_approved_single: bool,
    renew_at: Option<Instant>,
    intent: Option<Request>,
    next: Option<Instant>,
    delay: Duration,
    play_paused: bool,
    recheck: bool,
    read_wanted: Option<public::BoardJob>,
    reading: Option<public::Inbox>,
    read_cancel: Option<Arc<std::sync::atomic::AtomicBool>>,
    discard_read: bool,
    /// Set when a public read finishes. The initial selection owns the first read.
    next_board_refresh: Option<Instant>,
    /// Whom the next ticket this worker mints accepts, as the person chose.
    pub(crate) ai: AiOpponents,
    /// Whom the ticket this worker minted accepts, by its key: a retry sends
    /// the same, since Central refuses a key whose choice moved (Central
    /// `central:docs/play/ai-matches.md` §3). A ticket found at launch has none,
    /// and nothing says its kind.
    ticket_ai: Option<(Id, AiOpponents)>,
    /// A search moving to another choice: Central has no way to change a
    /// ticket's, so it is cancelled and joined again under a new key while
    /// the desk keeps showing the search it was.
    switch: Option<Switch>,
    /// This clock minus Central's, in seconds, learnt from the join that
    /// minted the live ticket (its `queued_at` is Central's now then).
    skew: i64,
    /// When the person began this search, on Central's clock; kept across a
    /// switch, so the clock beside the search does not start again.
    since: Option<i64>,
    /// The opponent of the match the desk shows (found or settled), as
    /// Central's list of participants names it, and the match last asked.
    opponent: Option<Opponent>,
    asked_opponent: Option<Id>,
    /// Whether the match goes on with one of its two hosts.
    hosting: replication::Hosting,
}

/// A match as the games an update waits for name it.
// PLATFORM(browser, mobile): only a desktop client starts anew by itself.
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
fn name(id: Id) -> String {
    Uuid::from_bytes(id).to_string()
}

/// A match's opponent: its published handle and, for an AI player, its
/// badge, which stands beside the handle and never in its place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Opponent {
    match_id: Id,
    pub(crate) name: Option<String>,
    pub(crate) ai: Option<baylee_account::ranked::ai::AiBadge>,
}

/// A search being moved to another choice ([`Worker::switch`]).
struct Switch {
    /// The waiting search the desk shows meanwhile.
    shown: QueueState,
    /// Keep its illustration, credit and rating stable between cancellation
    /// and admission. Only the original matching ticket can provide these.
    snapshot: Option<Arc<deck::Frozen>>,
    /// The format and deck to search again with.
    format: Format,
    deck: String,
}

impl Default for Worker {
    fn default() -> Self {
        Self {
            queue: QueueState::Idle,
            heard: false,
            needs_deck: false,
            busy: false,
            error: None,
            deck_rejection: None,
            barred: None,
            refused_match: None,
            board: None,
            board_busy: false,
            board_error: None,
            board_resolved: None,
            preview: None,
            preview_busy: false,
            preview_error: None,
            preview_jobs: preview::Jobs::default(),
            room_ratings: room_rating::Session::default(),
            revision: 0,
            played: None,
            table: Table::default(),
            session: None,
            inbox: None,
            selecting: None,
            frozen: None,
            host: None,
            consent: None,
            documents: None,
            displayed_documents: None,
            host_choice: None,
            accepting: false,
            pending_accepted_terms: Vec::new(),
            auto_approved_fence: None,
            auto_approved_single: false,
            renew_at: None,
            intent: None,
            next: None,
            delay: POLL,
            play_paused: false,
            recheck: false,
            read_wanted: None,
            reading: None,
            read_cancel: None,
            discard_read: false,
            next_board_refresh: None,
            ai: AiOpponents::None,
            ticket_ai: None,
            switch: None,
            skew: 0,
            since: None,
            opponent: None,
            asked_opponent: None,
            hosting: replication::Hosting::default(),
        }
    }
}

/// The most this clock may stand off Central's before the difference is
/// taken for a slow reply rather than a clock, in seconds.
const MAX_SKEW: i64 = 6 * 3600;

/// Whether a search accepting `ai` takes the opponent a match found: a
/// person always, an AI as the choice allows (the local AIs are the free
/// kinds, house and net).
fn takes(ai: AiOpponents, opponent: Option<&baylee_account::ranked::ai::AiBadge>) -> bool {
    opponent.is_none_or(|badge| match ai {
        AiOpponents::None => false,
        AiOpponents::Local => badge.kind.free(),
        AiOpponents::Any => true,
    })
}

const POLL: Duration = Duration::from_secs(3);
const MAX_DELAY: Duration = Duration::from_secs(30);

impl Worker {
    // PLATFORM(browser, mobile): Adventure is played on a desktop.
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    pub(crate) fn free_to_explore(&self) -> bool {
        matches!(
            self.shown_queue(),
            QueueState::Idle | QueueState::Finished { .. }
        ) && self.switch.is_none()
            && self.intent.is_none()
    }

    fn changed(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }

    pub(super) fn waiting_consent(&self) -> bool {
        self.table.waiting_consent()
    }

    /// The queue as the desk shows it: while a search moves to another
    /// choice, the search it was, so nothing on the desk blinks through Idle.
    pub(super) fn shown_queue(&self) -> &QueueState {
        self.switch.as_ref().map_or(&self.queue, |s| &s.shown)
    }

    /// Only expose an immutable snapshot owned by this exact ticket.
    pub(super) fn registered_deck(
        &self,
    ) -> Option<(Uuid, &baylee_client_core::lobby::DeckSummary)> {
        let frozen = self.registered()?;
        Some((frozen.version.0, &frozen.summary))
    }

    fn registered(&self) -> Option<&deck::Frozen> {
        if let Some(switch) = &self.switch {
            return switch.snapshot.as_deref();
        }
        let (QueueState::Waiting { key, .. } | QueueState::Assigned { key, .. }) =
            self.shown_queue()
        else {
            return None;
        };
        let (ticket, frozen) = self.frozen.as_ref()?;
        (ticket == key).then_some(frozen.as_ref())
    }

    /// Whether a search is moving to another choice.
    pub(super) fn switching(&self) -> bool {
        self.switch.is_some()
    }

    /// Central's clock now, in Unix seconds, as near as this one knows it.
    pub(super) fn central_now(&self) -> i64 {
        self.central_now_ms() / 1000
    }

    /// Central's clock now, in Unix milliseconds.
    pub(super) fn central_now_ms(&self) -> i64 {
        let local = web_time::SystemTime::now()
            .duration_since(web_time::UNIX_EPOCH)
            .map_or(0, |since| {
                i64::try_from(since.as_millis()).unwrap_or(i64::MAX)
            });
        local.saturating_sub(self.skew.saturating_mul(1000))
    }

    /// When Central may seat an AI in the live search; none while it moves
    /// to another choice, or when the search takes none.
    pub(super) fn fill_in_at(&self) -> Option<i64> {
        match (&self.switch, &self.queue) {
            (None, QueueState::Waiting { ai_fill_in_at, .. }) => *ai_fill_in_at,
            _ => None,
        }
    }

    /// Whom the live search accepts, when this worker sent it.
    pub(super) fn ticket_choice(&self) -> Option<AiOpponents> {
        match &self.queue {
            QueueState::Waiting { key, .. } | QueueState::Assigned { key, .. } => self
                .ticket_ai
                .filter(|(minted, _)| minted == key)
                .map(|(_, ai)| ai),
            QueueState::Idle | QueueState::Finished { .. } => None,
        }
    }

    /// When the person began searching, on Central's clock.
    pub(in crate::lobby) fn searching_since(&self) -> Option<i64> {
        self.since
    }

    /// The match the desk shows a found or settled game of, and this
    /// player's seat in it.
    fn shown_match(&self) -> Option<(Id, u8)> {
        match self.shown_queue() {
            QueueState::Assigned { assignment, .. } => Some((assignment.match_id, assignment.seat)),
            QueueState::Finished { match_id, seat, .. } => Some((*match_id, *seat)),
            QueueState::Idle | QueueState::Waiting { .. } => None,
        }
    }

    /// The shown match, while its opponent has not been asked for.
    fn unnamed_match(&self) -> Option<(Id, u8)> {
        self.shown_match()
            .filter(|(id, _)| self.asked_opponent != Some(*id))
    }

    /// The opponent of the match the desk shows, once Central named it.
    pub(super) fn opponent(&self) -> Option<&Opponent> {
        let (shown, _) = self.shown_match()?;
        self.opponent_in(shown)
    }

    pub(crate) fn opponent_in(&self, match_id: Id) -> Option<&Opponent> {
        self.opponent.as_ref().filter(|o| o.match_id == match_id)
    }

    /// Handle of the currently assigned or shown ranked opponent, used to
    /// prefetch their public profile/awards before the pre-table loading cover opens.
    pub(crate) fn active_opponent_handle(&self) -> Option<&str> {
        self.opponent()?.name.as_deref()
    }

    /// Simulate a preview received earlier in the fixture's account session.
    #[cfg(feature = "dev-control")]
    pub(super) fn recorded_for_fixture(
        &mut self,
        handle: central::Handle,
        id: Uuid,
        rating: baylee_account::ranked::DeckPreview,
    ) {
        handle.set_listed_revision_for_test(id, 1);
        // The fixture's shelf has no readable list behind it.
        let pool = room_rating::stand_in_pool(id);
        handle.learn_deck_cards(id, 1, RatedCards::of(rating.format, &pool));
        self.session(Some(handle));
        self.room_ratings.remember(&pool, rating, Instant::now());
    }

    /// The rendering fixture names its match's opponent (`visual_fixture`).
    #[cfg(feature = "dev-control")]
    pub(super) fn name_for_fixture(
        &mut self,
        match_id: Id,
        name: &str,
        ai: Option<baylee_account::ranked::ai::AiBadge>,
    ) {
        self.opponent = Some(Opponent {
            match_id,
            name: Some(name.to_owned()),
            ai,
        });
        self.asked_opponent = Some(match_id);
        self.changed();
    }

    /// The rendering fixture's reply, as if Central had answered a join this
    /// worker minted to accept `ai` (`visual_fixture`).
    #[cfg(feature = "dev-control")]
    pub(super) fn show_for_fixture(&mut self, queue: QueueState, ai: AiOpponents) {
        self.ai = ai;
        if let QueueState::Waiting { key, queued_at, .. } = &queue {
            self.ticket_ai = Some((*key, ai));
            self.since.get_or_insert(*queued_at);
        } else {
            self.since = None;
        }
        self.queue = queue;
        self.changed();
    }

    /// Learns Central's clock from the answer to a join this worker minted:
    /// a new ticket's `queued_at` is Central's now as it answered.
    fn learn_clock(&mut self, request: &Request, queue: &QueueState) {
        let (Request::Join { key: sent, .. }, QueueState::Waiting { key, queued_at, .. }) =
            (request, queue)
        else {
            return;
        };
        if sent != key {
            return;
        }
        let local = i64::try_from(crate::lobby::parts::now_secs()).unwrap_or(i64::MAX);
        let skew = local.saturating_sub(*queued_at);
        self.skew = if skew.abs() <= MAX_SKEW { skew } else { 0 };
    }

    fn failed(&mut self, error: Error) {
        let barred = self.barred.take().is_some();
        if self.error != Some(error) || self.deck_rejection.is_some() || barred || self.busy {
            self.error = Some(error);
            self.deck_rejection = None;
            self.busy = false;
            self.changed();
        }
        self.next = Some(Instant::now() + self.delay);
        self.delay = (self.delay * 2).min(MAX_DELAY);
    }

    /// The seat to ask the host for now: the one of a match that is found, or
    /// at a running duel (`playing`) the one whose socket is gone.
    ///
    /// A refusal at the desk waits for the player (`play_paused`). At a table
    /// nobody is there to ask again, and the match goes on without this seat
    /// while its clock runs, so there it is asked for until Central says the
    /// match is over.
    fn seat_to_take(&self, can_play: bool, playing: bool) -> Option<(Id, SeatStatus)> {
        let again = playing && self.table.needs_ticket();
        if !(again || can_play && !self.play_paused)
            || self.intent.is_some()
            || self.needs_deck
            || self.consent.is_some()
            || self.documents.is_some()
            || self.recheck
        {
            return None;
        }
        let QueueState::Assigned { key, assignment } = &self.queue else {
            return None;
        };
        if self.refused_match == Some(assignment.match_id)
            || self.played == Some(assignment.match_id) && !again
        {
            return None;
        }
        Some((*key, self.table.expected(assignment)?))
    }

    /// Whether the match at hand has no game yet. A game that exists is
    /// played: nothing a host says about a deck gives it up.
    fn unopened(&self) -> bool {
        matches!(&self.queue, QueueState::Assigned { assignment, .. }
            if assignment.game.is_none() && self.played != Some(assignment.match_id))
    }

    /// Whether the refusal on the desk says why, and so stays there until the next
    /// search.
    const fn told_why(&self) -> bool {
        self.deck_rejection.is_some() || self.barred.is_some()
    }

    fn failed_deck(&mut self, reason: Rejection) {
        self.error = Some(Error::Rejected);
        self.deck_rejection = Some(reason);
        self.busy = false;
        self.changed();
    }

    pub(crate) fn clear_deck_rejection(&mut self) {
        self.refused_match = None;
        if self.deck_rejection.take().is_some() {
            if self.error == Some(Error::Rejected) {
                self.error = None;
            }
            self.changed();
        }
    }

    fn submit(
        &mut self,
        operation: impl AsyncFnOnce(&mut Clerk) -> Reply + Send + 'static,
    ) -> bool {
        let Some(handle) = self.session.as_ref() else {
            return false;
        };
        let inbox: Inbox = Arc::default();
        let writer = Arc::clone(&inbox);
        if handle.submit(async move |account| {
            let reply = operation(account).await;
            if let Ok(mut slot) = writer.lock() {
                *slot = Some(reply);
            }
        }) {
            self.inbox = Some(inbox);
            true
        } else {
            self.failed(Error::Busy);
            false
        }
    }

    fn keep_deck(&mut self, frozen: deck::Frozen) -> Result<(), Error> {
        let key = match &self.queue {
            QueueState::Assigned { assignment, .. } if assignment.deck != frozen.digest => {
                return Err(Error::Conflict);
            }
            QueueState::Waiting { key, .. } | QueueState::Assigned { key, .. } => *key,
            QueueState::Idle | QueueState::Finished { .. } => {
                let key = *Uuid::now_v7().as_bytes();
                self.intent = Some(Request::Join {
                    key,
                    format: frozen.deck.format,
                    deck: frozen.digest,
                });
                self.ticket_ai = Some((key, self.ai));
                key
            }
        };
        if let Some(handle) = &self.session {
            let cards = RatedCards::of(frozen.deck.format, &frozen.rating_pool);
            handle.learn_deck_cards(frozen.version.0, frozen.version.1, cards);
        }
        self.frozen = Some((key, Arc::new(frozen)));
        Ok(())
    }

    /// The matches Central has assigned this account and not settled; nothing
    /// before it said how the queue stands.
    // PLATFORM(browser, mobile): as `name`.
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    pub(in crate::lobby) fn running(&self) -> Option<Vec<String>> {
        self.heard.then(|| match &self.queue {
            QueueState::Assigned { assignment, .. } => vec![name(assignment.match_id)],
            _ => Vec::new(),
        })
    }

    /// The match this client took its seat at.
    // PLATFORM(browser, mobile): as `name`.
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    pub(in crate::lobby) fn at_the_table(&self) -> Option<String> {
        match &self.queue {
            QueueState::Assigned { assignment, .. } if self.played == Some(assignment.match_id) => {
                Some(name(assignment.match_id))
            }
            _ => None,
        }
    }

    /// The running match, while it goes on with one of its two hosts.
    pub(crate) fn one_host(&self) -> Option<Uuid> {
        let alone = self.hosting.alone()?;
        matches!(&self.queue, QueueState::Assigned { assignment, .. }
            if assignment.match_id == alone)
        .then(|| Uuid::from_bytes(alone))
    }

    /// Puts this worker in the match `id`, on one of its hosts or on both.
    #[cfg(test)]
    pub(crate) fn in_a_match(&mut self, id: Uuid, alone: bool) {
        self.queue = tests::assigned_match(id);
        self.hosting = replication::Hosting::of_test(id.into_bytes(), alone);
    }

    fn observe(&mut self, queue: QueueState) {
        self.heard = true;
        // A switch ends where the new search stands; Idle is the way between
        // the two searches. A match that came first ends it too when the new
        // choice takes that opponent (a person always): the cancel still
        // waiting to go is dropped and the match is played. Against an AI
        // the person has just turned away the cancel goes on, voiding the
        // match, and the search joins again as they asked.
        if let Some(switch) = &self.switch {
            let done = match (&switch.shown, &queue) {
                (QueueState::Waiting { key: old, .. }, QueueState::Waiting { key, .. }) => {
                    old != key
                }
                (_, QueueState::Idle | QueueState::Finished { .. }) => false,
                // A move only ever starts from a waiting search.
                (_, QueueState::Waiting { .. }) => true,
                (_, QueueState::Assigned { assignment, .. }) => {
                    let taken = takes(self.ai, assignment.opponent_ai.as_ref());
                    if taken && matches!(self.intent, Some(Request::Cancel { .. })) {
                        self.intent = None;
                    }
                    taken
                }
            };
            if done {
                self.switch = None;
                self.changed();
            }
        }
        match &queue {
            QueueState::Waiting { queued_at, .. } => {
                self.since.get_or_insert(*queued_at);
            }
            _ if self.switch.is_some() => {}
            _ => self.since = None,
        }
        if self.consent.as_ref().is_some_and(|c| !c.matches(&queue)) {
            self.consent = None;
            self.accepting = false;
            self.auto_approved_single = false;
            self.host = None;
        }
        if self.queue != queue {
            self.play_paused = false;
        }
        if let QueueState::Waiting { key, .. } | QueueState::Assigned { key, .. } = &queue
            && self.frozen.as_ref().is_some_and(|(old, _)| old != key)
        {
            self.frozen = None;
        }
        let old_needs = self.needs_deck;
        if self.queue != queue {
            preview::settle(self, &queue);
        }
        self.needs_deck = match &queue {
            QueueState::Waiting { .. } => self.frozen.is_none(),
            QueueState::Assigned { assignment, .. } => {
                assignment.game.is_none()
                    && self
                        .frozen
                        .as_ref()
                        .is_none_or(|(_, f)| f.digest != assignment.deck)
            }
            QueueState::Idle | QueueState::Finished { .. } => {
                self.frozen = None;
                self.host = None;
                false
            }
        };
        if self.busy
            || (self.error.is_some() && !self.play_paused && !self.told_why())
            || self.queue != queue
            || self.needs_deck != old_needs
        {
            self.busy = false;
            if !self.play_paused && !self.told_why() {
                self.error = None;
            }
            // The match a host refused is on its way out: why stays.
            let leaving = self.refused_match.is_some_and(|refused| match &queue {
                QueueState::Idle => true,
                QueueState::Waiting { .. } => false,
                QueueState::Assigned { assignment, .. } => assignment.match_id == refused,
                QueueState::Finished { match_id, .. } => *match_id == refused,
            });
            if self.queue != queue && !leaving {
                self.deck_rejection = None;
                self.refused_match = None;
            }
            self.queue = queue;
            self.changed();
        }
    }

    /// Reject a receipt left in the ranked worker during an account switch.
    pub(in crate::lobby) fn belongs_to(&self, owner: &central::Handle) -> bool {
        self.session
            .as_ref()
            .is_some_and(|active| active.same_session(owner))
    }

    fn session(&mut self, handle: Option<central::Handle>) {
        let same = match (&self.session, &handle) {
            (Some(a), Some(b)) => a.same_session(b),
            (None, None) => true,
            _ => false,
        };
        if !same {
            // Drop the inbox as well as credentials; an old worker still
            // finishing a request can only publish to its own detached slot.
            self.session = handle;
            self.table.unavailable();
            self.table = Table::default();
            self.inbox = None;
            self.selecting = None;
            self.queue = QueueState::Idle;
            self.heard = false;
            self.intent = None;
            self.frozen = None;
            self.host = None;
            self.consent = None;
            self.accepting = false;
            self.play_paused = false;
            self.documents = None;
            self.displayed_documents = None;
            self.host_choice = None;
            self.pending_accepted_terms.clear();
            self.auto_approved_fence = None;
            self.auto_approved_single = false;
            self.recheck = false;
            self.needs_deck = false;
            self.busy = false;
            self.error = None;
            self.deck_rejection = None;
            self.barred = None;
            self.refused_match = None;
            self.played = None;
            self.renew_at = None;
            self.preview = None;
            self.preview_busy = false;
            self.preview_error = None;
            self.preview_jobs = preview::Jobs::default();
            self.room_ratings = room_rating::Session::default();
            self.ticket_ai = None;
            self.switch = None;
            self.skew = 0;
            self.since = None;
            self.opponent = None;
            self.asked_opponent = None;
            self.hosting = replication::Hosting::default();
            self.delay = POLL;
            self.next = self.session.is_some().then(Instant::now);
            self.changed();
        }
    }
}

pub(crate) fn board(state: &mut LobbyState, request: Request) {
    public::request(&mut state.ranked_net, request);
}

pub(crate) fn board_highest_populated(
    state: &mut LobbyState,
    season: Option<Id>,
    format: Format,
    track: baylee_account::ranked::Track,
    players: baylee_account::ranked::ai::BoardPlayers,
) {
    public::request_highest_populated(&mut state.ranked_net, season, format, track, players);
}

pub(super) fn board_find_self(state: &mut LobbyState, own: super::OwnTarget, explicit: bool) {
    let ui = &state.ranked;
    public::request_find_self(
        &mut state.ranked_net,
        ui.selected_season,
        ui.format,
        ui.track,
        ui.league,
        ui.division,
        ui.players,
        own.account,
        own.deck,
        explicit,
    );
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn board_jump_to_last(
    state: &mut LobbyState,
    season: Option<Id>,
    format: Format,
    track: baylee_account::ranked::Track,
    league: baylee_account::ranked::League,
    division: Option<u8>,
    players: baylee_account::ranked::ai::BoardPlayers,
    known: Vec<(baylee_account::ranked::Cursor, usize)>,
) {
    public::request_jump_to_last(
        &mut state.ranked_net,
        season,
        format,
        track,
        league,
        division,
        players,
        known,
    );
}

pub(crate) fn refresh(state: &mut LobbyState) {
    let handle = state.central_handle();
    let worker = &mut state.ranked_net;
    worker.session(handle);
    worker.play_paused = false;
    worker.deck_rejection = None;
    worker.refused_match = None;
    worker.next = Some(Instant::now());
}

/// The player explicitly returned to their already-running ranked table.
pub(crate) fn resume(state: &mut LobbyState) {
    if let QueueState::Assigned { assignment, .. } = &state.ranked_net.queue
        && state.ranked_net.played == Some(assignment.match_id)
    {
        state.ranked_net.played = None;
        refresh(state);
    }
}

/// Searches with the deck `id` in `format`, accepting the AI opponents `ai`
/// if the search mints a new ticket (a deck restored to a waiting one keeps
/// what that ticket accepts).
pub(crate) fn join(state: &mut LobbyState, format: Format, id: &str, ai: AiOpponents) {
    let handle = state.central_handle();
    state.ranked_net.session(handle);
    if state.ranked_net.busy || state.ranked_net.intent.is_some() || !ready(state) {
        return;
    }
    state.ranked_net.ai = ai;
    if state.ranked_net.switch.is_none() {
        state.ranked_net.since = None;
    }
    let source = match deck::Source::selected(state, id, format) {
        Ok(source) => source,
        Err(error) => {
            state.ranked_net.failed(error);
            return;
        }
    };
    let epoch = state.gateway_epoch;
    let worker = &mut state.ranked_net;
    worker.busy = true;
    worker.error = None;
    worker.deck_rejection = None;
    worker.barred = None;
    worker.refused_match = None;
    worker.changed();
    worker.selecting = Some((epoch, format, source));
    worker.next = Some(Instant::now());
}

pub(crate) fn cancel(state: &mut LobbyState) {
    let handle = state.central_handle();
    let worker = &mut state.ranked_net;
    worker.session(handle);
    // Leaving the queue while a search moves to another choice leaves it
    // altogether: the join that would follow is dropped.
    if worker.switch.take().is_some() {
        if matches!(worker.intent, Some(Request::Join { .. })) {
            worker.intent = None;
        }
        worker.selecting = None;
        worker.busy = false;
        worker.since = None;
        worker.changed();
    }
    if let QueueState::Waiting { key, .. } | QueueState::Assigned { key, .. } = worker.queue {
        worker.intent = Some(Request::Cancel { key });
        worker.consent = None;
        worker.accepting = false;
        worker.host = None;
        worker.next = Some(Instant::now());
        worker.busy = true;
        worker.changed();
    }
}

/// Moves a waiting search to accept `ai` instead. Central keeps a ticket's
/// choice for its key, so the ticket is cancelled and the same deck joins
/// again under a new key; the desk shows the search throughout. `false`
/// when there is no waiting search this worker can move now.
pub(crate) fn switch(state: &mut LobbyState, ai: AiOpponents, deck: &str) -> bool {
    let handle = state.central_handle();
    let worker = &mut state.ranked_net;
    worker.session(handle);
    if worker.switch.is_some() {
        // Already on its way: the join that follows takes the latest choice.
        worker.ai = ai;
        return true;
    }
    let QueueState::Waiting { key, format, .. } = worker.queue.clone() else {
        return false;
    };
    if worker.busy || worker.intent.is_some() || worker.needs_deck {
        return false;
    }
    if worker.ticket_choice() == Some(ai) {
        return true;
    }
    worker.ai = ai;
    worker.switch = Some(Switch {
        shown: worker.queue.clone(),
        snapshot: worker
            .frozen
            .as_ref()
            .filter(|(ticket, _)| *ticket == key)
            .map(|(_, f)| Arc::clone(f)),
        format,
        deck: deck.to_owned(),
    });
    worker.intent = Some(Request::Cancel { key });
    worker.next = Some(Instant::now());
    worker.changed();
    true
}

/// The join that finishes a switch, once its cancel has left the queue Idle.
fn rejoin(state: &mut LobbyState) {
    let worker = &state.ranked_net;
    let Some(switch) = worker.switch.as_ref() else {
        // A choice changed while the last move was already joining: the
        // search it found accepts the earlier one, so it moves once more.
        if !worker.busy
            && worker.intent.is_none()
            && !worker.needs_deck
            && matches!(worker.queue, QueueState::Waiting { .. })
            && worker.ticket_choice().is_some_and(|sent| sent != worker.ai)
            && let Some((deck, _)) = super::queue::selected(state)
        {
            let ai = worker.ai;
            switch(state, ai, &deck.to_string());
        }
        return;
    };
    if worker.busy
        || worker.inbox.is_some()
        || worker.intent.is_some()
        || worker.selecting.is_some()
        || !matches!(worker.queue, QueueState::Idle | QueueState::Finished { .. })
    {
        return;
    }
    let (format, deck, ai) = (switch.format, switch.deck.clone(), worker.ai);
    join(state, format, &deck, ai);
    // A join refused before it began (the lobby took a table meanwhile)
    // ends the switch, and the desk shows where the queue really stands.
    if !state.ranked_net.busy {
        state.ranked_net.switch = None;
        state.ranked_net.since = None;
        state.ranked_net.changed();
    }
}

fn ready(state: &LobbyState) -> bool {
    state.has_central_account()
        && !state.central_terms_pending()
        && !state.terms.up()
        && state.terms_subject != crate::lobby::front::terms::Subject::Central
        && matches!(state.lobby.screen(), Screen::Table)
        && state.lobby.awaiting().is_none()
}

/// The queue and the engine projection travel independently. Consuming the
/// receipt revokes the socket binding, so let an in-flight `GameOver` reach
/// the table first. Keep the reply in the account's own inbox. A lost
/// final frame falls back to the lobby receipt after one polling period.
#[derive(Default)]
pub(crate) struct FinalFrame(Option<(Id, Instant)>);

impl FinalFrame {
    fn pending(&mut self, live: Option<Id>, reply: &Reply, now: Instant) -> bool {
        let Some(QueueState::Finished { match_id, .. }) = replication::queue(reply) else {
            return false;
        };
        if live != Some(*match_id) {
            return false;
        }
        if self.0.is_none_or(|(id, _)| id != *match_id) {
            self.0 = Some((*match_id, now + POLL));
        }
        self.0.is_some_and(|(_, until)| now < until)
    }
}

#[allow(clippy::too_many_lines, clippy::too_many_arguments)]
pub(crate) fn poll(
    mut last_frame: Local<FinalFrame>,
    mut lobby: ResMut<LobbyState>,
    mut commands: Commands,
    (mut opening, mut formats): (
        MessageWriter<DuelCommand>,
        Option<MessageWriter<baylee_client_table::OpeningFormat>>,
    ),
    phase: Option<Res<State<DuelPhase>>>,
    mut scrolled: Option<ResMut<crate::lobby::Scrolled>>,
    mut settings: Option<ResMut<crate::settings::ClientSettings>>,
    socket: Option<Res<RankedSocket>>,
) {
    let handle = lobby
        .central_handle()
        .filter(|h| h.is_active() && lobby.has_central_account());
    lobby.bypass_change_detection().ranked_net.session(handle);
    if lobby.ranked_found.is_some()
        && !matches!(lobby.ranked_net.queue, QueueState::Assigned { .. })
    {
        lobby.ranked_found = None;
    }
    super::inline::sync_format(lobby.bypass_change_detection());
    let closed = phase
        .as_deref()
        .is_none_or(|p| *p.get() == DuelPhase::Closed);
    consent::sync(&mut lobby, scrolled.as_mut(), settings.as_deref(), closed);
    let state = lobby.bypass_change_detection();
    let desk_open = closed && state.hub == crate::lobby::Hub::Ranked;
    public::poll(&mut state.ranked_net, desk_open.then_some(&state.ranked));
    if !state.has_central_account() || state.central_terms_pending() {
        if socket.is_some() && !closed {
            opening.write(DuelCommand::Close);
        }
        return;
    }
    if desk_open {
        preview::follow(state);
    }
    preview::poll(&mut state.ranked_net, desk_open);
    let live = socket.as_deref().filter(|_| {
        !closed
            && phase
                .as_deref()
                .is_some_and(|phase| *phase.get() != DuelPhase::Finished)
    });
    let can_play = ready(state) && closed;
    let epoch = state.gateway_epoch;
    let reply = state.ranked_net.inbox.as_ref().and_then(|inbox| {
        let mut slot = inbox.try_lock().ok()?;
        if last_frame.pending(live.map(|s| s.match_id), slot.as_ref()?, Instant::now()) {
            return None;
        }
        slot.take()
    });
    if let Some(reply) = reply {
        let notify =
            !can_play && live.is_none() && replication::new_assignment(&state.ranked_net, &reply);
        let accepted_ok = matches!(&reply, Reply::Accepted(Ok(())));
        state.ranked_net.inbox = None;
        let play = finish(&mut state.ranked_net, epoch, reply);
        if accepted_ok
            && !state.ranked_net.pending_accepted_terms.is_empty()
            && let Some(settings) = settings.as_deref_mut()
            && let Some(account_key) = state
                .central_handle()
                .and_then(|h| h.public_id)
                .map(|id| Uuid::from_bytes(id).to_string())
        {
            let tokens = std::mem::take(&mut state.ranked_net.pending_accepted_terms);
            let entry = settings
                .ranked_gateway_terms
                .entry(account_key)
                .or_default();
            let mut dirty = false;
            for (origin, token) in tokens {
                if entry.get(&origin) != Some(&token) {
                    entry.insert(origin, token);
                    dirty = true;
                }
            }
            if dirty {
                settings.save();
            }
        }
        if let Some(play_ref) = &play
            && let Some(settings) = settings.as_deref_mut()
        {
            let key = state
                .central_handle()
                .and_then(|h| h.public_id)
                .map_or_else(|| "_".to_owned(), |id| Uuid::from_bytes(id).to_string());
            let fmt = play_ref.assignment.format.as_str().to_owned();
            if settings.ranked_last_format.get(&key) != Some(&fmt) {
                settings.ranked_last_format.insert(key, fmt);
                settings.save();
            }
        }
        super::inline::sync_format(state);
        let worker = &mut state.ranked_net;
        if let Some(play) = play {
            let taking_over = live.is_some_and(|live| live.match_id == play.assignment.match_id);
            if !can_play && !taking_over {
                worker.played = None;
                worker.recheck = true;
                return;
            }
            // Only the seat capability is installed in the duel. The separate
            // admission and all its rights are dropped here.
            // The gateway's own pairing of ranked format and engine format
            // (`ranked/deck.rs` `mode`): Standard plays Freeform. One mapping
            // for ranked and lobby tables.
            let format =
                baylee_client_table::OpeningFormat::of_key(Some(play.assignment.format.as_str())).0;
            if let Ok((host, mut marker)) =
                replication::connect(worker, play, live.map(|live| live.protected))
            {
                if let Some(previous) = live {
                    super::seat_decks::restore(&mut marker, previous);
                }
                commands.insert_resource(InstalledHost(Box::new(host)));
                commands.insert_resource(marker);
                if !taking_over {
                    if let Some(formats) = formats.as_mut() {
                        formats.write(baylee_client_table::OpeningFormat(format));
                    }
                    opening.write(DuelCommand::Open);
                }
            } else {
                worker.played = None;
                worker.failed(Error::Unavailable);
            }
            return;
        }
        if live.is_some() && (worker.consent.is_some() || worker.documents.is_some()) {
            worker.played = None;
            opening.write(DuelCommand::Close);
            let lang = lobby.lobby.lang();
            lobby
                .lobby
                .note_said(baylee_client_core::Phrase::RankedNewHostTerms.text(lang));
            return;
        }
        if live.is_some() && matches!(worker.queue, QueueState::Idle | QueueState::Finished { .. })
        {
            if matches!(worker.queue, QueueState::Idle) {
                let lang = lobby.lobby.lang();
                lobby
                    .lobby
                    .note_said(baylee_client_core::Phrase::RankedSeatReleased.text(lang));
            }
            opening.write(DuelCommand::Close);
            return;
        }
        if notify {
            if let QueueState::Assigned { assignment, .. } = &lobby.ranked_net.queue {
                let found = Uuid::from_bytes(assignment.match_id);
                lobby.ranked_found = Some(found);
            }
            return;
        }
    }
    if can_play {
        rejoin(state);
        super::inline::sync_format(state);
    }
    let worker = &mut state.ranked_net;
    if worker.session.is_none()
        || worker.inbox.is_some()
        || (worker.next.is_none_or(|at| at > Instant::now())
            && !worker.table.has_submission(Instant::now())
            && !worker.table.presence_due(Instant::now()))
    {
        return;
    }
    let builder = state.lobby.builder();
    if worker.selecting.is_some() && builder.pool_facts_pending() {
        return;
    }
    let home = builder.pool_facts().cloned();
    dispatch(worker, can_play, socket.is_some(), home);
}

fn ticket(mut play: RankedPlay) -> SeatTicket {
    SeatTicket {
        gateway: play.relay_origin,
        game_id: play.seat.game_id.to_string(),
        seat: PlayerId::new(play.assignment.seat),
        watch: false,
        seat_token: std::mem::take(&mut *play.seat.seat_token),
    }
}

#[allow(clippy::too_many_lines)]
fn dispatch(
    worker: &mut Worker,
    can_play: bool,
    playing: bool,
    home: Option<Arc<baylee_client_core::cardquery::PoolFacts>>,
) {
    let hosting = worker.hosting;
    if let Some(presence) = worker.table.take_presence(Instant::now()) {
        let documents = worker.documents.clone();
        worker.submit(async move |account| {
            Reply::Authority(
                Request::Status,
                replication::read(
                    account,
                    Request::Status,
                    AiOpponents::None,
                    Some(presence),
                    documents,
                    hosting,
                )
                .await,
            )
        });
        return;
    }
    if replication::send_pending(worker) {
        return;
    }
    if host_documents::answer(worker) {
        return;
    }
    if playing
        && worker.renew_at.is_some_and(|t| t <= Instant::now())
        && let QueueState::Assigned { key, assignment } = &worker.queue
        && worker.played == Some(assignment.match_id)
        && assignment.game.is_some()
        && let Some(authority) = worker.table.expected(assignment)
    {
        let key = *key;
        let assignment = assignment.clone();
        worker.submit(async move |account| {
            Reply::Renewed(
                authority.fence,
                account
                    .renew_ranked_replica(key, assignment, authority.fence)
                    .await,
            )
        });
        return;
    }
    if worker.accepting
        && let Some(consent) = worker.consent.clone()
    {
        let origin = host_documents::canonical_origin(consent.origin());
        let token = host_documents::version_token(&consent.document().version);
        if worker
            .submit(async move |account| Reply::Accepted(account.accept_consent(consent).await))
        {
            worker.accepting = false;
            worker.pending_accepted_terms = vec![(origin, token)];
        }
        return;
    }
    // Who the found or settled game is against, asked once per match before
    // the seat is taken: the desk names the opponent by its handle, and an
    // AI by its handle with its badge beside it.
    if let Some((match_id, seat)) = worker.unnamed_match() {
        if worker.submit(async move |account| {
            Reply::Opponent(
                match_id,
                replication::opponent(account, match_id, seat).await,
            )
        }) {
            worker.asked_opponent = Some(match_id);
        }
        return;
    }
    if let Some((epoch, format, source)) = worker.selecting {
        if worker.submit(async move |account| {
            Reply::Frozen(epoch, source.freeze(account, format, home).await)
        }) {
            worker.selecting = None;
        }
        return;
    }
    if let Some((key, authority)) = worker.seat_to_take(can_play, playing) {
        let frozen = worker.frozen.clone();
        let host = worker.host.take();
        worker.submit(async move |account| {
            let snapshot = frozen.as_ref().map(|(_, f)| (f.digest, f.deck.clone()));
            let (host, play) = account
                .play_ranked_replica(key, authority, snapshot, host)
                .await;
            let refused = match (&play, &frozen) {
                (Err(SeatRefusal::Deck), Some((_, frozen))) => {
                    Some(deck::after_the_host(account, &frozen.deck).await)
                }
                _ => None,
            };
            Reply::Seat(Box::new(SeatReply {
                host,
                play: play.map_err(Error::from),
                refused,
            }))
        });
        return;
    }
    let request = worker.intent.clone().unwrap_or(Request::Status);
    let documents = worker.documents.clone();
    // A join sends what its key was minted with, retry after retry.
    let ai = match &request {
        Request::Join { key, .. } => worker
            .ticket_ai
            .filter(|(minted, _)| minted == key)
            .map_or(AiOpponents::None, |(_, ai)| ai),
        _ => AiOpponents::None,
    };
    worker.submit(async move |account| {
        let result =
            replication::read(account, request.clone(), ai, None, documents, hosting).await;
        if let (Request::Join { .. }, Err(Error::Rejected)) = (&request, &result)
            && let Some(bar) = replication::barred(account).await
        {
            return Reply::Barred(request, bar);
        }
        Reply::Authority(request, result)
    });
}

#[allow(clippy::too_many_lines)]
fn finish(worker: &mut Worker, epoch: u64, reply: Reply) -> Option<RankedPlay> {
    let now = Instant::now();
    worker.next = Some(now + POLL);
    match reply {
        Reply::Submitted(id, result) => {
            replication::answered(&worker.table, id, result, now);
            worker.next = Some(now);
        }
        Reply::Authority(request, result) => {
            let queue = result.map(|route| replication::observe(worker, *route));
            if queue.is_err() {
                worker.table.unavailable();
                worker.hosting.doubt();
            }
            return finish(worker, epoch, Reply::Queue(request, queue));
        }
        Reply::Barred(request, bar) => {
            finish(worker, epoch, Reply::Queue(request, Err(Error::Rejected)));
            worker.barred = Some(bar);
            worker.changed();
        }
        Reply::Frozen(source_epoch, result) => {
            let frozen = match result {
                Ok(frozen) if epoch == source_epoch => frozen,
                Ok(_) => {
                    worker.switch = None;
                    worker.failed(Error::Conflict);
                    return None;
                }
                Err(deck::FreezeError::Account(error)) => {
                    worker.switch = None;
                    worker.failed(error);
                    return None;
                }
                Err(deck::FreezeError::InvalidDeck(reason)) => {
                    worker.switch = None;
                    worker.failed_deck(reason);
                    return None;
                }
            };
            if let Err(error) = worker.keep_deck(frozen) {
                worker.switch = None;
                worker.failed(error);
                return None;
            }
            worker.busy = worker.intent.is_some();
            worker.needs_deck = false;
            worker.play_paused = false;
            worker.next = Some(now);
            worker.changed();
        }
        Reply::Queue(request, result) => match result {
            Ok(queue) => {
                worker.recheck = false;
                if worker.intent.as_ref() == Some(&request) {
                    worker.intent = None;
                }
                let active = matches!(
                    queue,
                    QueueState::Waiting { .. } | QueueState::Assigned { .. }
                );
                worker.learn_clock(&request, &queue);
                worker.observe(queue);
                worker.delay = POLL;
                // Start resolving the assigned opponent immediately, so the profile
                // can load while the gameplay connection is being established.
                if worker.intent.is_some()
                    || worker.selecting.is_some()
                    || worker.unnamed_match().is_some()
                {
                    worker.next = Some(now);
                } else if !active {
                    // Idle; while a search moves, `rejoin` joins again from
                    // the next frame's poll, with no read in between.
                    worker.next = None;
                } else if let Some(at) = worker.fill_in_at() {
                    // Fill-in happens inside this account's own poll, so
                    // near the time it asks on the second (Central
                    // `central:docs/play/ai-matches.md` §3: every 2 to 3
                    // seconds).
                    let left = at.saturating_sub(worker.central_now());
                    let wait = if left > 0 { left.min(3) } else { 2 };
                    worker.next = Some(now + Duration::from_secs(wait.unsigned_abs()));
                }
            }
            Err(error) => {
                if !matches!(error, Error::Unavailable | Error::Busy)
                    && worker.intent.as_ref() == Some(&request)
                {
                    worker.intent = None;
                    // A refusal ends a move between choices: the desk shows
                    // where the queue really stands, with the refusal.
                    worker.switch = None;
                }
                worker.failed(error);
            }
        },
        Reply::Renewed(fence, result) => {
            if matches!(&worker.queue, QueueState::Assigned{assignment,..} if worker.table.expected(assignment).is_some_and(|s| s.fence == fence))
            {
                match result {
                    Ok(renew_at) => worker.renew_at = Some(renew_at),
                    Err(error) => {
                        worker.failed(error);
                        worker.renew_at = Some(now + worker.delay);
                    }
                }
            }
        }
        Reply::Accepted(result) => {
            worker.consent = None;
            worker.documents = None;
            worker.host = None;
            worker.recheck = true;
            match result {
                Ok(()) => worker.next = Some(now),
                Err(error) => {
                    worker.pending_accepted_terms.clear();
                    worker.failed(error);
                }
            }
        }
        Reply::Seat(seat) => return finish_seat(worker, now, *seat),
        Reply::Opponent(match_id, result) => heard_opponent(worker, now, match_id, result),
    }
    None
}

/// Central named the opponent of `match_id`, or could not.
fn heard_opponent(
    worker: &mut Worker,
    now: Instant,
    match_id: Id,
    result: Result<Opponent, Error>,
) {
    worker.next = Some(now);
    match result {
        Ok(opponent) => {
            if worker.opponent.as_ref() != Some(&opponent) {
                worker.opponent = Some(opponent);
                worker.changed();
            }
        }
        // Asked again on a later poll; a refusal is not asked again, and
        // the desk shows the badge without a name.
        Err(Error::Busy | Error::Unavailable) if worker.asked_opponent == Some(match_id) => {
            worker.asked_opponent = None;
            worker.next = Some(now + POLL);
        }
        Err(_) => {}
    }
}

fn finish_seat(worker: &mut Worker, now: Instant, seat: SeatReply) -> Option<RankedPlay> {
    worker.host = seat.host;
    if worker.intent.is_some() {
        worker.next = Some(now);
        return None;
    }
    match seat.play {
        Ok(Some(play)) => {
            worker.renew_at = Some(play.renew_at);
            worker.played = Some(play.assignment.match_id);
            worker.error = None;
            worker.changed();
            Some(play)
        }
        Ok(None) => {
            worker.delay = POLL;
            worker.consent = worker.host.as_ref().and_then(RankedHost::consent).cloned();
            None
        }
        Err(_)
            if let Some(reason) = seat.refused
                && worker.unopened() =>
        {
            // No game will come of this match. It is given back at once, so
            // the opponent searches on: before a seat is taken Central voids
            // it, and nothing is rated. Where both decks had been registered
            // it runs out there, just as unrated.
            worker.failed_deck(reason);
            if let QueueState::Assigned { key, assignment } = &worker.queue {
                worker.refused_match = Some(assignment.match_id);
                worker.intent = Some(Request::Cancel { key: *key });
            }
            worker.next = Some(now);
            None
        }
        Err(error) => {
            bevy::log::debug!(?error, "ranked seat acquisition failed");
            worker.recheck = true;
            worker.play_paused =
                !matches!(error, Error::Unavailable | Error::Busy | Error::Conflict);
            worker.failed(error);
            None
        }
    }
}

#[cfg(test)]
mod tests;
