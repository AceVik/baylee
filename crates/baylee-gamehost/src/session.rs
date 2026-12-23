//! One game session: an engine plus seats (humans and AI). Socket-free so
//! tests and both servers (engine-server dev harness, gateway) drive it
//! directly; transport lives with the callers.

use std::collections::BTreeMap;
use std::sync::Arc;

use baylee_ai::HeuristicAgent;
use baylee_ai::intelligence::DeckIntel;
use baylee_core::ids::{ObjectId, PlayerId, SeatSet};
use baylee_core::preset::{AiHandSharePolicy, GamePreset, HouseRules, PrintInfo};
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_engine::engine::Engine;
use baylee_protocol::v1::{self, Envelope};
use baylee_view::{
    ClockAnswer, HouseAnswer, LOG_TAIL_CAP, LogTail, PlayerView, PolicyAct, StaticSender,
    ViewSender,
};

use crate::log::GameLog;
use crate::record::{Mind, MindKind, Recorder, Source};

mod answers;
mod chairs;
mod challenge;
mod choice_context;
mod clocks;
mod construct;
#[cfg(any(test, feature = "foresight"))]
mod foresight;
mod frames;
mod mana;
pub mod project;
mod pump;
mod registry;
pub use registry::{RegistryLookup, SessionRegistry};
mod resume;
#[cfg(any(test, feature = "foresight"))]
mod simulation;
mod spectators;
mod table;
#[cfg(any(test, feature = "simulation"))]
mod teacher;
pub mod tower;

#[cfg(any(test, feature = "foresight"))]
pub use foresight::{
    ForesightStats, HostForesight, SearchCost, SearchPermit, SearchPermits, Searches, WallGuard,
};
#[cfg(any(test, feature = "simulation"))]
pub use foresight::{ProbedLeaf, SEARCH_SHARE, SearchedQuestion};
#[cfg(any(test, feature = "simulation"))]
pub use simulation::SimulationSession;
#[cfg(any(test, feature = "simulation"))]
pub use teacher::{Teacher, TeacherAnswer, TeacherHow, TeacherRefusal};

/// How many of its policies' answers a seat's view carries (#234): the
/// latest, so a seat yielding to a long loop is not sent the loop. Their
/// numbers tell a client what it missed.
const POLICY_WINDOW: usize = 16;

/// What sits in a seat.
#[derive(Clone, Debug)]
pub enum SeatKind {
    /// A human connection (any number of these per game).
    Human,
    /// An auto-driven AI seat.
    Ai(HeuristicAgent),
    /// An AI seat whose controls somebody has taken.
    ///
    /// It answers over a socket exactly as a human seat does — that *is* the
    /// feature: the dev harness can play the opponent by hand, so a client
    /// change can be exercised against a chosen line instead of against
    /// whatever the heuristic happened to pick. The agent is kept rather than
    /// dropped, so releasing hands the chair back to the house AI in the
    /// middle of a game.
    ///
    /// Reachable only from the loopback dev harness. Nothing in the gateway
    /// path constructs one, and it must stay that way: a seat someone else
    /// can take over is an opponent someone else can play.
    Driven(HeuristicAgent),
    /// A player's chair the house is holding, because nobody is on the other
    /// end of it.
    ///
    /// The mirror of [`SeatKind::Driven`], and the reason both exist: a chair
    /// and whoever is answering for it are two different things. A seat with
    /// no socket is sent nothing and is on no decision clock, which is right
    /// — and left the whole table waiting on a player who had closed their
    /// laptop. `HouseRules::reconnect_window_secs` says how long to wait
    /// before the house sits down instead; the player gets the chair back the
    /// moment their socket returns.
    StandIn(HeuristicAgent),
}

impl SeatKind {
    /// Whether this seat's answers arrive over a socket rather than from an
    /// agent inside the process.
    ///
    /// The distinction [`Session::pump`] turns on, and the reason it is a
    /// method: "is it a human" and "does it answer over the wire" were the
    /// same question until a seat could be taken over, and reading it as the
    /// former in even one place would leave a driven seat being played by the
    /// house AI it was taken from.
    #[must_use]
    pub const fn answers_over_socket(&self) -> bool {
        matches!(self, Self::Human | Self::Driven(_))
    }

    /// Whether the chair is an AI chair, however it is being played.
    ///
    /// What the roster shows, so a seat does not change its name in the
    /// lobby the moment a developer takes the controls.
    #[must_use]
    pub const fn is_ai_chair(&self) -> bool {
        matches!(self, Self::Ai(_) | Self::Driven(_))
    }

    /// Whether this is a player's chair the house is currently holding.
    ///
    /// A third answer rather than a second reading of `is_ai_chair`, because
    /// the chair has not changed hands — only who is answering for it has.
    #[must_use]
    pub const fn is_away(&self) -> bool {
        matches!(self, Self::StandIn(_))
    }
}

/// A live game: engine plus the seat roster.
pub struct Session<
    D: baylee_engine::engine::LoopDetection = baylee_engine::engine::DetectLoops,
    R: SessionRegistry = RegistryLookup,
> {
    engine: Engine<R, D>,
    seats: Vec<SeatKind>,
    /// Every seat's submitted deck as the house may scout it, shared with
    /// the simulations forked from this session.
    scouting_decks: Arc<[DeckIntel]>,
    seq: u64,
    /// How many times the *question* has changed — see
    /// [`Session::decision_seq`].
    decisions: u64,
    /// Accepted frozen-opponent answers only: human auto-passes cannot reroll its policy.
    challenge_decisions: u64,
    /// Kept for the decision clock; the engine has its own copy for rules.
    house_rules: HouseRules,
    /// Public card indices from the registered list, before the shuffle.
    shared_list: Option<baylee_protocol::v1::SharedList>,
    /// Per seat, the [`Session::decision_seq`] at which it was asked the
    /// question it owes now: the anchor its decision clock runs against
    /// ([`Session::asked_at`]).
    asked_at: Vec<u64>,
    /// The serving transport can check a seat's decision anchor at application time.
    guarded_questions: bool,
    /// Per seat, the last decision-clock reading the caller took, and the
    /// question it was taken for.
    ///
    /// A reading rather than a clock: this crate may not own one, so the
    /// number arrives from outside and is stored with the `decision_seq` it
    /// was true of. That anchor is what makes a stale value harmless —
    /// [`Session::decision_remaining_ms`] discards it once the question has
    /// moved on, rather than letting the previous question's leftovers run
    /// against this one.
    ///
    /// Two nested `Option`s, and they are not the same question. The outer
    /// one is *whether anybody has said anything about this question yet*;
    /// the inner one is the caller saying **no clock is running** — an
    /// untimed table, an AI chair, or a seat waiting out its reconnect
    /// window. One `Option` conflated them, and the cost was exact: nothing
    /// has been read when a game starts, so the opening question of every
    /// game came out as "no clock" and was the one decision nobody was shown
    /// a countdown for.
    clock: Vec<Option<(u64, Option<u32>)>>,
    /// The print table the game was built from.
    ///
    /// The rules kernel has no use for it; a client has nothing without it.
    /// It is the only thing that turns a `PrintRef` into a card face, and a
    /// networked client never sees the preset it came from.
    prints: Vec<PrintInfo>,
    /// Which print table entries each seat has been shown.
    ///
    /// The table is shared by the whole game and deduplicated per card, so a
    /// seat handed all of it would be handed the union of every deck at the
    /// table — the one piece of hidden information with no game object to hide
    /// behind. A seat starts entitled to its own deck's printings, which it
    /// already knows, and earns the rest by seeing the cards.
    ///
    /// Not game state: it never enters the engine, the journal, or a snapshot
    /// hash. It is what a seat has been *told*, which is a property of the
    /// connection, not of the game.
    revealed: Vec<Vec<bool>>,
    /// Team per seat, for the seat roster.
    teams: Vec<Option<u8>>,
    /// Per seat, who answered its most recent decision in its place — the
    /// decision clock or a stand-in — and `None` when the seat answered it
    /// itself. What [`SeatView::house_answered`](baylee_view::SeatView::house_answered)
    /// reports.
    ///
    /// Not game state: the engine takes an action without asking who produced
    /// it, and should — a rules kernel with two doors would have two sets of
    /// rules. Only the host knows, so the host records it: set by
    /// [`Session::answer_by_clock`] and by [`Session::pump`] for a stand-in,
    /// cleared by the seat's own decision through [`Session::act`]. Never
    /// set for an AI chair, driven or not: the roster already says the house
    /// plays it.
    house_answered: Vec<Option<HouseAnswer>>,
    /// Per seat, what its own per-ability policies answered for it since it
    /// last answered by hand, oldest first, the latest [`POLICY_WINDOW`]
    /// (#234). What [`PlayerView::policy_acts`] reports.
    ///
    /// Not game state, for `house_answered`'s reason: the engine journals
    /// each answer its policy gave, but only the host knows which answers the
    /// seat gave by hand. Read off the journal after every applied answer,
    /// cleared by the seat's own decision through [`Session::act`].
    policy_acts: Vec<Vec<PolicyAct>>,
    /// How many settings each seat has made this game, which are recorded
    /// and move nothing: see [`answers::MOST_SETTINGS`].
    settings_made: Vec<u64>,
    /// Per seat, how many answers its policies have given, which numbers the
    /// next one.
    policy_counted: Vec<u32>,
    /// How much of the journal the policy windows have read.
    policy_read: usize,
    /// The wall time as the caller last told it ([`Session::tell_time`]),
    /// in milliseconds since the Unix epoch.
    now_ms: u64,
    /// Players whose connection is lost and whose chair is still theirs,
    /// with when the table stops waiting (Unix ms), or `None` while the game
    /// is paused for them. What [`PlayerView::lost`] reports.
    lost: Vec<(PlayerId, Option<u64>)>,
    /// Which seats have yet to be told that a chair changed hands.
    ///
    /// Not game state, for the same reason `revealed` is not: it is what a
    /// seat has been *told*, which is a property of the connection. See
    /// [`Session::roster_changed`].
    roster_dirty: Vec<bool>,
    /// What clients call this game (see [`Session::describe`]).
    game_id: String,
    /// Shared cosmetic tabletop seed derived from a truncated one-way digest of
    /// the preset and initial state, identical for every seat, spectator, and replay.
    table_seed: u64,
    /// What clients call each seat (see [`Session::describe`]).
    names: Vec<String>,
    /// Which seats are guests' ([`Self::mark_guests`]).
    guests: Vec<bool>,
    /// The game log, kept once for the whole table and told to each seat as
    /// it may know it (#262).
    log: GameLog,
    /// Per seat, how many of the log's lines it has been sent.
    ///
    /// Not game state, for the reason `revealed` is not: it is what a seat
    /// has been *told*. It starts again at 0 when a socket attaches
    /// ([`Session::retell`]).
    told: Vec<usize>,
    /// Per seat, the view it was last told, which its next frame is a patch on.
    /// Never shared: what a view shows depends on the seat. Not game state, for
    /// the reason `told` is not.
    sent: Vec<ViewSender>,
    /// Per seat, the payload it was last told, which its next printings are added to.
    /// Never shared, for the reason `sent` is not.
    statics_sent: Vec<StaticSender>,
    /// Per seat, the teammates it shows its hand to (#265).
    ///
    /// Not game state: showing a hand moves nothing in the game, so it never
    /// enters the engine, the journal or the snapshot hash. It is what a
    /// seat *wants*, and who is actually shown the hand is read afresh for
    /// every view ([`Session::shows_hand`]), so a seat that left the game is
    /// shown nothing more without this having to be told.
    showing: Vec<SeatSet>,
    /// `(owner, viewer)` → sorted `ObjectId`s of the one-time hand snapshot
    /// `owner` shared with `viewer` via [`baylee_view::SeatSetting::ShareHandOnce`].
    /// Only cards from this snapshot that are still in `owner`'s hand are shown.
    shown_once: BTreeMap<(u8, u8), Vec<ObjectId>>,
    /// Per seat, the teammates asking to see its hand, not yet answered.
    asking: Vec<SeatSet>,
    /// `(owner, asker)` → the turn the owner turned the asker down in. The
    /// asker may ask again from the next turn on.
    declined: BTreeMap<(u8, u8), u32>,
    /// How AI chairs answer hand-sharing requests when the table's
    /// [`HandSharingRule`] permits sharing.
    ai_hand_share_policy: AiHandSharePolicy,
    /// The game's record (#315), when the host asked for one
    /// ([`Session::new_recorded`]); `None` in the client's own table, which
    /// has nowhere to keep it.
    record: Option<Recorder>,
    /// Per seat, the record lines its inputs became since it was last sent a
    /// view, oldest first ([`v1::SeatInputs`]): how a client names
    /// the line an action of its became (#574). At most [`MAX_APPLIED`]; a
    /// seat that is sent no view for longer loses the oldest.
    ///
    /// Not game state: what a seat has been *told*, as `told` is.
    applied: Vec<Vec<v1::AppliedInput>>,
    /// Per seat, what its client last declared answers it, as the record
    /// has it ([`Session::declare_mind`]); `None` while nothing was.
    ///
    /// Not game state: it is what a client *said*, for the record's reader,
    /// and no seat is ever shown it.
    minds: Vec<Option<Mind>>,
    /// Per seat, whether a socket opened since its client last declared
    /// ([`Session::socket_opened`]).
    unsaid: Vec<bool>,
    /// Per seat, how many declarations the record holds; past
    /// [`MAX_DECLARATIONS`] the rest are refused.
    declarations: Vec<u32>,
    /// The `seq` each seat last asked for the whole table at, and how many
    /// times it has ([`Session::may_retell`]).
    retold: Vec<(u64, u8)>,
    /// What the spectators have been told, together (`spectators.rs`).
    gallery: spectators::Gallery,
    /// What the watchers nobody is told of were sent while no spectator is
    /// there (`spectators.rs`).
    unseen: spectators::Unseen,
    /// When true, even a level that peeks (`seer`) is told only its own
    /// decklist, never an opponent's decklist or hand or any library order,
    /// so a whole table is fair whatever its chairs play at. Every other level
    /// is fair anyway (`scouting::request`); evaluation and self-play set it.
    fair_scouting: bool,
    /// Rejected house proposals on this table, before the host's recovery.
    #[cfg(feature = "simulation")]
    direct_house_refusals: u32,
    /// Whether the house's chairs try their options in forks before they
    /// answer, what the host lets a search spend, and what the searches have
    /// done (`session/foresight/`).
    #[cfg(any(test, feature = "foresight"))]
    foresight: foresight::Desk,
    /// The Mana-AI the house's chairs share, where the host seated one
    /// ([`Session::set_mana_payment`], `session/mana.rs`).
    mana: Option<baylee_ai::mana::ManaSeat>,
    /// The action currently being applied by the engine, kept across the
    /// `engine.apply` call so a panic handler can record the exact triggering
    /// `(seat, source, action)` in a fault bundle.
    last_attempt: Option<(PlayerId, Source, PlayerAction)>,
    house_refusals: u64,
    /// Whether anybody reads this session's frames ([`Session::discard_frames`]).
    frames_read: bool,
    /// A local player who can stay and watch the house after losing.
    /// Only changes when the host publishes its next progress view.
    watch_after_loss: Option<PlayerId>,
}

/// The most declared minds one seat's record holds: a client that changes
/// its answer back and forth cannot grow the record without bound.
pub const MAX_DECLARATIONS: u32 = 256;

/// The most record lines a seat is told its inputs became before it is sent
/// a view ([`v1::SeatInputs`]). A seat is sent a view after every
/// action of its own; only a seat away while the clock or a stand-in
/// answers for it gathers more, and what it missed there it did not cause.
pub const MAX_APPLIED: usize = 64;

/// A record line's `by`, as the wire spells it.
const fn input_by(by: Source) -> v1::InputBy {
    match by {
        Source::Seat => v1::InputBy::Seat,
        Source::Clock => v1::InputBy::Clock,
        Source::House => v1::InputBy::House,
        Source::StandIn => v1::InputBy::StandIn,
    }
}

/// Adds `input` to a seat's waiting lines, dropping the oldest past
/// [`MAX_APPLIED`].
fn note_applied(applied: &mut Vec<v1::AppliedInput>, input: v1::AppliedInput) {
    if applied.len() >= MAX_APPLIED {
        applied.remove(0);
    }
    applied.push(input);
}

/// Puts `applied` in front of the first of a seat's state frames, as one
/// [`v1::SeatInputs`]: the lines its inputs became, told just before the
/// view they led to. Nothing when there is no state frame, and the lines
/// wait for the next.
fn tell_applied(frames: &mut Vec<Envelope>, applied: &mut Vec<v1::AppliedInput>) {
    if applied.is_empty() {
        return;
    }
    let first = frames
        .iter()
        .position(|frame| matches!(frame.msg, Some(v1::envelope::Msg::StateDelta(_))));
    if let Some(at) = first {
        let inputs = Envelope {
            msg: Some(v1::envelope::Msg::SeatInputs(v1::SeatInputs {
                applied: std::mem::take(applied),
            })),
        };
        frames.insert(at, inputs);
    }
}

/// A seat's number as the policy-seed derivation takes it.
///
/// A preset carries at most eight seats and [`PlayerId`] is a `u8`, so this
/// cannot lose anything; it is written as a saturating conversion rather
/// than a cast so that nothing silently wraps if that ever stops being true.
fn seat_byte(index: usize) -> u8 {
    u8::try_from(index).unwrap_or(u8::MAX)
}

impl<D: baylee_engine::engine::LoopDetection, R: crate::session::SessionRegistry> Session<D, R> {
    /// Makes the whole table fair, or lets a level that peeks peek.
    ///
    /// Every level but `seer` is fair at any table: it is told its own
    /// decklist and nothing hidden (owner, 10.11.2026), so a hosted game,
    /// which never calls this, is fair unless a player chose `seer`. With
    /// `fair` set even `seer` is told only its own decklist, so a measurement
    /// never depends on hidden information whatever it seats.
    pub fn set_fair_scouting(&mut self, fair: bool) {
        self.fair_scouting = fair || self.is_challenge();
    }

    /// Whether fair-scouting mode is active on this session.
    #[must_use]
    pub const fn fair_scouting(&self) -> bool {
        self.fair_scouting
    }

    /// House proposals refused by the engine since this session began.
    /// Excludes stand-ins, agent-side corrections and disposable search forks.
    /// Save this count during play. A normal record holds accepted actions
    /// only, so resuming it cannot recover earlier refusals.
    #[cfg(feature = "simulation")]
    #[must_use]
    pub const fn direct_house_refusals(&self) -> u32 {
        self.direct_house_refusals
    }

    /// Makes no frames from here on: [`Session::pump_at_most`],
    /// [`Session::act`] and their kin answer with an empty list.
    ///
    /// For a host that plays in-process and drops what they return, as a
    /// training run does: it reads a seat's question and view with
    /// [`Session::view_for`] and [`Session::observe_view`], and every driven
    /// chair counts as a socket, so each answer otherwise builds and
    /// serializes a whole view for every one of them to nobody. A socket
    /// seat must never be on a table this is called for: what it is told is
    /// what the frames carry. The game, the views and the record are the
    /// same with it as without; only what a frame tells a seat stops moving
    /// (which printings it has been shown, how much of the log it has read).
    pub const fn discard_frames(&mut self) {
        self.frames_read = false;
    }

    /// What `seat` is told its question is about, beside the question
    /// (`ChoiceRequest::context`, `view::decision_note`): `None` where the
    /// question explains itself or is not `seat`'s. For a harness that
    /// answers a chair as a seat over a socket would (`eval4 --house-as-seat`).
    #[must_use]
    pub fn question_note(&self, seat: PlayerId) -> Option<baylee_engine::engine::DecisionNote> {
        crate::view::decision_note(&self.engine, seat)
    }

    /// `pending`, as the question `seat` is asked: with what it is about
    /// (`view::decision_note`), which only the seat it asks is told.
    fn question(&self, seat: PlayerId, pending: &Pending) -> Envelope {
        let note = crate::view::decision_note(&self.engine, seat);
        let decision_id = if self.guarded_questions {
            self.asked_at(seat)
        } else {
            None
        };
        question_envelope(self.seq, decision_id, pending, note.as_ref())
    }

    /// Advertise decision anchors to seats on a transport that accepts guarded answers.
    pub const fn enable_guarded_questions(&mut self) {
        self.guarded_questions = true;
    }

    /// The table as the house and its agents read it ([`table::Table`]).
    fn table(&self) -> table::Table<'_, D, R> {
        table::Table {
            engine: &self.engine,
            seats: &self.seats,
            teams: &self.teams,
            scouting_decks: &self.scouting_decks,
            fair_scouting: self.fair_scouting,
            seq: self.seq,
            challenge_seq: self.is_challenge().then_some(self.challenge_decisions),
            house_answered: &self.house_answered,
            showing: &self.showing,
            shown_once: &self.shown_once,
            hand_sharing: self.house_rules.hand_sharing,
            ai_hand_share_policy: self.ai_hand_share_policy,
        }
    }

    /// The `(seat, source, action)` that was in flight if [`Engine::apply`]
    /// panicked before returning.
    #[must_use]
    pub const fn last_attempt(&self) -> Option<&(PlayerId, Source, PlayerAction)> {
        self.last_attempt.as_ref()
    }

    /// Rejected house proposals since this session started. A successful
    /// fallback hides the rejection from the record, which keeps only the
    /// accepted answer. This diagnostic is outside the engine and its hash.
    #[must_use]
    pub const fn house_refusals(&self) -> u64 {
        self.house_refusals
    }

    /// [`Session::new`], keeping the game's record (#315) as it goes: every
    /// input the engine takes, in order, which [`Session::take_record`]
    /// hands out. `build` names the build playing it.
    #[must_use]
    pub fn recorded_with_detection(preset: &GamePreset, build: &str) -> Option<Self> {
        let mut session = Self::with_detection(preset)?;
        session.record = Some(Recorder::new(preset, build, &session.engine, None));
        Some(session)
    }

    /// Records a hosted game with the artifact selected by its gateway.
    /// A malformed identity or an incompatible loop variant cannot create a session.
    #[must_use]
    pub fn recorded_for_execution(
        preset: &GamePreset,
        identity: &baylee_protocol::execution::Identity,
    ) -> Option<Self> {
        use baylee_protocol::execution::Variant;
        if !identity.valid()
            || !R::supports_execution(identity.variant)
            || (identity.variant == Variant::StandardLoops)
                != (preset.house_rules.loop_policy != baylee_core::preset::LoopPolicy::Off)
        {
            return None;
        }
        let mut session = Self::with_detection(preset)?;
        session.record = Some(Recorder::new(
            preset,
            &identity.build,
            &session.engine,
            Some(identity.clone()),
        ));
        Some(session)
    }

    /// The record written since the last take, whole lines only; empty when
    /// nothing was written or the session keeps no record.
    pub fn take_record(&mut self) -> Vec<u8> {
        self.record.as_mut().map_or_default(Recorder::take)
    }

    /// How many bytes of record are waiting to be taken.
    #[must_use]
    pub fn record_pending(&self) -> usize {
        self.record.as_ref().map_or(0, Recorder::pending)
    }

    /// Writes down an action the engine has just applied, and the end of the
    /// game the first time the engine says it is over.
    fn recorded(&mut self, seat: PlayerId, by: Source, action: PlayerAction) {
        let Some(record) = self.record.as_mut() else {
            return;
        };
        // A socket that answers before it said what it is: what an earlier
        // socket declared does not hold for it.
        let at = seat.get() as usize;
        if by == Source::Seat && self.unsaid.get(at).copied().unwrap_or(false) {
            self.unsaid[at] = false;
            if self.minds[at]
                .as_ref()
                .is_some_and(|m| m.kind != MindKind::Undeclared)
            {
                record.mind(seat, Mind::undeclared());
                self.minds[at] = Some(Mind::undeclared());
            }
        }
        let n = record.input(seat, by, action, &self.engine, self.log.sealed());
        if let Some(applied) = self.applied.get_mut(at) {
            note_applied(
                applied,
                v1::AppliedInput {
                    n,
                    by: input_by(by).into(),
                },
            );
        }
        if !record.ended()
            && let Pending::GameOver(result) = self.engine.pending()
        {
            let winners = self
                .winning_seats(*result)
                .iter()
                .map(|p| p.get())
                .collect();
            let reason = format!("{:?}", result.reason);
            let turn = self.engine.state().turn.number;
            let acts = self.log.acts();
            if let Some(record) = self.record.as_mut() {
                record.end(winners, reason, turn, acts);
            }
        }
    }
}

/// The printings a seat already knows because they are its own.
///
/// A player has seen their own decklist; nothing is revealed by handing it
/// back. Everything outside this set has to be earned by seeing a card.
/// What the decision clock does with a question: tries the answer that does
/// nothing ([`baylee_engine::choice::timeout_answer`]), and asks the house
/// only where there is none or the engine refused it.
///
/// The refusal is not reachable with today's pool: the answers that do
/// nothing carry what the question says must be done — the creatures that
/// attack if able (CR 508.1d), the question's `obeying` blocks (CR 509.1c)
/// — and the engine accepts them. A requirement a question does not state
/// would make one refusable again, and a clock that stopped at the refusal
/// would ask the same seat the same question forever. So the order lives
/// here, apart from the session, where a refusing engine can be written as
/// a closure.
fn by_clock<S, T>(
    session: &mut S,
    pending: &Pending,
    answer: impl Fn(&mut S, PlayerAction) -> Result<T, String>,
    house: impl FnOnce(&S) -> Option<PlayerAction>,
) -> Option<Result<T, String>> {
    if let Some(nothing) = baylee_engine::choice::timeout_answer(pending)
        && let Ok(out) = answer(session, nothing)
    {
        return Some(Ok(out));
    }
    let action = house(session)?;
    Some(answer(session, action))
}

fn own_prints(preset: &GamePreset, seat: usize, spec: &baylee_core::preset::SeatSpec) -> Vec<bool> {
    let mut shown = vec![false; preset.prints.len()];
    let entries = spec
        .deck
        .iter()
        .chain(&spec.sideboard)
        .chain(spec.starting_hand.iter().flatten())
        .chain(&spec.starting_battlefield)
        .chain(
            preset
                .house_rules
                .scenario
                .iter()
                .flat_map(|s| &s.starting_graveyards)
                .filter(|g| g.seat == seat)
                .flat_map(|g| &g.cards),
        );
    for entry in entries {
        if let Some(slot) = shown.get_mut(entry.print.get() as usize) {
            *slot = true;
        }
    }
    shown
}

/// What the log needs to know of an answer before it is spent.
struct Asked {
    /// The answering seat's hand.
    hand: usize,
    /// Whether it is a mulligan.
    took: bool,
    /// How many cards it puts on the bottom, as a mulligan's keep does.
    bottomed: usize,
}

/// What a decision clock answered, for the log: the answer that does
/// nothing, by name, or a choice the house made because there was none.
fn clock_answer(pending: Option<&Pending>, action: &PlayerAction) -> ClockAnswer {
    let quiet = pending.and_then(baylee_engine::choice::timeout_answer);
    if quiet.as_ref() != Some(action) {
        return ClockAnswer::ChosenForThem;
    }
    match action {
        PlayerAction::PassPriority => ClockAnswer::Passed,
        PlayerAction::MulliganKeep => ClockAnswer::Kept,
        PlayerAction::DeclareAttackers { .. } => ClockAnswer::NoAttackers,
        PlayerAction::DeclareBlockers { .. } => ClockAnswer::NoBlockers,
        PlayerAction::YesNo(false) => ClockAnswer::Declined,
        _ => ClockAnswer::ChosenForThem,
    }
}

/// A view frame and its log tail, as the frames that carry them.
///
/// A tail longer than [`LOG_TAIL_CAP`] lines is split over several frames. Only
/// the first carries the view: a patch applies once. The others carry the next
/// lines under the same `seq`. No lines is one frame with an empty `log`.
fn frames_of(seq: u64, view_frame: Vec<u8>, tail: LogTail) -> Vec<Envelope> {
    let LogTail {
        mut from,
        mut entries,
    } = tail;
    if entries.is_empty() {
        return vec![state_delta(seq, view_frame, Vec::new())];
    }
    let mut view_frame = Some(view_frame);
    let mut out = Vec::with_capacity(entries.len().div_ceil(LOG_TAIL_CAP));
    while !entries.is_empty() {
        let rest = entries.split_off(entries.len().min(LOG_TAIL_CAP));
        let part = LogTail { from, entries };
        from = from.saturating_add(u32::try_from(part.entries.len()).unwrap_or(u32::MAX));
        let log = baylee_core::wire::encode(&part);
        out.push(state_delta(seq, view_frame.take().unwrap_or_default(), log));
        entries = rest;
    }
    out
}

fn state_delta(seq: u64, view_frame: Vec<u8>, log: Vec<u8>) -> Envelope {
    Envelope {
        msg: Some(v1::envelope::Msg::StateDelta(v1::StateDelta {
            game_id: String::new(),
            seq,
            view_frame,
            log,
        })),
    }
}

fn choice_envelope(seq: u64, pending: &Pending) -> Envelope {
    question_envelope(seq, None, pending, None)
}

/// A question and what it is about (`view::decision_note`), for the seat it
/// asks.
fn question_envelope(
    seq: u64,
    decision_id: Option<u64>,
    pending: &Pending,
    note: Option<&baylee_engine::engine::DecisionNote>,
) -> Envelope {
    Envelope {
        msg: Some(v1::envelope::Msg::ChoiceRequest(v1::ChoiceRequest {
            game_id: String::new(),
            seq,
            decision_id,
            pending: baylee_core::wire::encode(pending),
            context: note.map_or_default(baylee_core::wire::encode),
        })),
    }
}

#[cfg(test)]
pub(crate) mod tests;
