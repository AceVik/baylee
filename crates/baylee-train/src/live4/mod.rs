//! Transport-free neural seat: every authorized observation, every offered choice.
//! A transport break must terminate this adapter; a latest view cannot repair H.
mod audit;
mod brain;
mod draw;
mod member;
#[cfg(feature = "live-seat")]
mod paging;
pub use audit::LiveDecision4;
pub use brain::{Brain4, LiveAnswer4};
pub use draw::DrawDecision4;
pub use member::{MEMBER_GRAPH_SHA256, MemberHead4};
#[cfg(feature = "live-seat")]
pub use paging::LivePaging4;

use crate::features4::{SourceKind4, board_observation_hash, board_observation_sha256};
use crate::netplay4::NetPlayer4;
use anyhow::{Context as _, bail, ensure};
use baylee_core::ids::PlayerId;
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_engine::win::GameResult;
use baylee_protocol::v1::{self, Envelope};
use baylee_seat::{DeckList, TableMemory, memory::Heard};
use baylee_view::PlayerView;
use serde::Serialize;
use sha2::{Digest as _, Sha256};
use std::borrow::Cow;

/// Match the current offline observation/candidate contract without changing
/// `TableMemory`'s authorized wire snapshot. Archived Encoder 6 models strip
/// `casting` and `targeting`, while Encoder 7 models retain them natively.
fn policy_view(view: &PlayerView, retain_context: bool) -> Cow<'_, PlayerView> {
    if retain_context || (view.casting.is_none() && view.targeting.is_none()) {
        return Cow::Borrowed(view);
    }
    let mut compatible = view.clone();
    compatible.casting = None;
    compatible.targeting = None;
    Cow::Owned(compatible)
}

/// Honest local metadata; the existing wire `SeatMind` enum has no neural kind.
#[derive(Clone, Debug, Default, Serialize)]
pub struct LiveReport4 {
    /// Always a local neural player, never mislabeled as an LLM or script.
    pub kind: &'static str,
    /// Complete initialization count (one for a live game).
    pub initializations: u64,
    /// Distinct authorized observations consumed at K=0.
    pub observations: u64,
    /// Identical authorized observations ignored.
    pub duplicate_observations: u64,
    /// Distinct questions answered after the curtain.
    pub answers: u64,
    /// Answers actually selected by the neural policy.
    pub neural_answers: u64,
    /// Forced answers returned by the runtime.
    pub forced_answers: u64,
    /// Answers of House provenance: in tactical mode every answer the
    /// policy chose under the tactical layer (a tactical record, never a
    /// neural one), the live draw rule's, and the runtime's own fallbacks;
    /// the next two fields tell the first and the last apart.
    pub fallback_answers: u64,
    /// Of those, answers the net's policy chose under the tactical layer:
    /// no runtime fallback and no draw rule.
    pub tactical_answers: u64,
    /// Of those, the runtime's own fallbacks, by reason (an unsupported
    /// choice, a forced answer that would not decode, a view seen too often,
    /// an inference that failed).
    pub runtime_fallbacks: std::collections::BTreeMap<String, u64>,
    /// Search-selected answers (distinct from neural and house fallbacks).
    pub search_answers: u64,
    /// Draw offers answered by the explicit live rule over the neural critic.
    pub draw_offer_answers: u64,
    /// Last rule evaluation; no player identity or hidden information included.
    pub last_draw_decision: Option<DrawDecision4>,
    /// Repeated/stale questions ignored without another policy call.
    pub duplicate_questions: u64,
    /// Server clock-probe echoes heard (never echoed back).
    pub clock_probes: u64,
    /// Fail-closed reason, with no transport credentials.
    pub failure: Option<String>,
    /// Whether this seat won, once the table says the game is over.
    pub won: Option<bool>,
    /// Whether the game ended in a draw, once the table says it is over.
    pub drawn: Option<bool>,
    /// Answers each rule group of the tactical layer changed.
    pub tactic_rules_fired: std::collections::BTreeMap<String, u64>,
}

/// A question this seat answered, as a seat's transcript tells it
/// (`baylee_seat::transcript::Event::Asked`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Asked4 {
    /// The seat's questions answered so far, this one included.
    pub question: u64,
    /// The table's sequence number of the question.
    pub seq: u64,
    /// The turn it was asked in.
    pub turn: u32,
    /// Its kind (`baylee_seat::scripted::kind`).
    pub kind: &'static str,
    /// The step it was asked in.
    pub step: baylee_view::Step,
    /// Whether it was asked on another seat's turn.
    pub their_turn: bool,
    /// The player it was decided for, when that is a player whose turn the
    /// seat controls (Mindslaver, CR 724.5) and not the seat.
    pub controlled: Option<PlayerId>,
}

impl Asked4 {
    fn of(question: u64, asked: &Question, view: &PlayerView, seat: PlayerId) -> Self {
        Self {
            question,
            seq: asked.seq,
            turn: view.turn,
            kind: baylee_seat::scripted::kind(&asked.pending),
            step: view.step,
            their_turn: !view.is_active(seat),
            controlled: asked.pending.asked().filter(|player| *player != seat),
        }
    }
}

/// Who made a live answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum By4 {
    /// The net's policy, raw or under its tactical layer (a search's
    /// answer among them).
    Policy,
    /// The question left one answer.
    Forced,
    /// The runtime's own fallback, or the live draw rule.
    Runtime,
}

impl By4 {
    /// As a transcript names it: the bridge's `mind`, `forced` or `house`.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Policy => "mind",
            Self::Forced => "forced",
            Self::Runtime => "house",
        }
    }
}

struct Question {
    seq: u64,
    raw: Vec<u8>,
    pending: Box<Pending>,
}

/// One live game and one seat. No socket, wake filter, wall clock or secret.
#[allow(
    clippy::struct_excessive_bools,
    reason = "Independent states of one seat: ready, curtain, done, held to the opening, paced"
)]
pub struct LiveSeat4<B = NetPlayer4> {
    brain: B,
    deck: DeckList,
    seat: PlayerId,
    memory: TableMemory,
    game_id: Option<String>,
    teams: Vec<Option<u8>>,
    last_observation: Option<u64>,
    history: Sha256,
    last_decision: Option<LiveDecision4>,
    last_answered: Option<(u64, Vec<u8>)>,
    journal: Option<Vec<serde_json::Value>>,
    waiting: Option<Question>,
    ready: bool,
    curtain: bool,
    done: bool,
    /// [`Self::require_opening`].
    opening: bool,
    /// [`Self::paced`].
    paced: bool,
    strict_raw: bool,
    member_head: Option<MemberHead4>,
    /// [`Self::last_by`].
    last_by: By4,
    /// [`Self::last_asked`].
    last_asked: Option<Asked4>,
    result: Option<GameResult>,
    report: LiveReport4,
}

fn validate_strict_raw(
    pending: &Pending,
    answer: &LiveAnswer4,
    casting: Option<baylee_core::ids::ObjectId>,
    triggers: &[baylee_view::OrderedTrigger],
) -> anyhow::Result<()> {
    ensure!(
        answer.draw.is_none(),
        "strict raw rejects the live draw heuristic"
    );
    crate::netplay4::strict::validate_strict_answer(
        pending,
        &answer.action,
        answer.provenance.source,
        casting,
        triggers,
    )
}

impl LiveSeat4<NetPlayer4> {
    /// Binds the audited member graph before the opening of a strict E10 seat.
    ///
    /// # Errors
    /// Rejects a running seat, incompatible catalog, model, or graph.
    pub fn enable_strict_member_head(&mut self, directory: &std::path::Path) -> anyhow::Result<()> {
        ensure!(
            self.game_id.is_none() && !self.done,
            "member head must start at the opening"
        );
        let binding = self
            .brain
            .catalog_binding()
            .context("missing bound catalog")?;
        ensure!(
            self.brain.model_identity().encoder_version == 10
                && self.brain.policy_mode() == crate::netplay4::PolicyMode4::Raw
                && binding.policy == crate::netplay4::CatalogPolicy4::Exact
                && binding.identical,
            "member head requires an exact raw E10 model"
        );
        self.member_head = Some(MemberHead4::load(directory, &binding.catalog_sha256)?);
        self.require_opening();
        self.require_strict_raw();
        Ok(())
    }
}

impl<B: Brain4> LiveSeat4<B> {
    /// Member decisions and maximum-score ties since this seat opened.
    pub fn member_counts(&self) -> Option<(u64, u64)> {
        self.member_head
            .as_ref()
            .map(|head| (head.choices, head.ties))
    }
    /// Binds the brain to a known chair and that chair's own deck.
    #[must_use]
    pub fn new(brain: B, deck: DeckList, seat: PlayerId) -> Self {
        Self {
            brain,
            deck,
            seat,
            memory: TableMemory::default(),
            game_id: None,
            teams: Vec::new(),
            last_observation: None,
            history: Sha256::new(),
            last_decision: None,
            last_answered: None,
            journal: None,
            waiting: None,
            ready: false,
            curtain: false,
            done: false,
            opening: false,
            paced: false,
            strict_raw: false,
            member_head: None,
            last_by: By4::Policy,
            last_asked: None,
            result: None,
            report: LiveReport4 {
                kind: "local_neural_v4",
                ..LiveReport4::default()
            },
        }
    }

    /// Fail closed unless the raw net answered or the engine offer proves a unique action.
    pub fn require_strict_raw(&mut self) {
        self.strict_raw = true;
    }

    /// Consumes one protobuf frame and returns authorized outgoing envelopes.
    /// Any observation/protocol/answer error permanently closes this adapter.
    ///
    /// # Errors
    /// Returns an error for incompatible or malformed frames, failed observation
    /// inference, invalid offered answers, or an explicit table refusal.
    pub fn hear(&mut self, bytes: &[u8]) -> anyhow::Result<Vec<Envelope>> {
        if self.done {
            return Ok(Vec::new());
        }
        let result = self.hear_inner(bytes);
        if let Err(error) = &result {
            self.done = true;
            self.report.failure = Some(error.to_string());
        }
        result
    }

    /// True after game over, a transport gap or any fail-closed error.
    #[must_use]
    pub const fn finished(&self) -> bool {
        self.done
    }

    /// Counters suitable for local diagnostics; no socket credentials included.
    #[must_use]
    pub const fn report(&self) -> &LiveReport4 {
        &self.report
    }

    /// Latest generated action audit; present only until the next incoming frame.
    /// Generation does not establish socket delivery or engine acceptance.
    #[must_use]
    pub const fn decision_audit(&self) -> Option<&LiveDecision4> {
        self.last_decision.as_ref()
    }

    /// Keeps a row of each answer for [`Self::take_journal_row`]: this seat's own
    /// view, the question and the answer, for a reader of the game.
    pub fn keep_journal(&mut self) {
        self.brain.keep_menu();
        self.journal = Some(Vec::new());
    }

    /// The row of the answer last generated, once.
    pub fn take_journal_row(&mut self) -> Option<serde_json::Value> {
        self.journal.as_mut()?.pop()
    }

    /// Refuses a game this seat did not see from its opening: its first
    /// answer must be to the game's first question, whether it keeps its
    /// opening hand before any mulligan (`Pending::Mulligan` with none
    /// taken). A socket that first opens mid-game (a ranked runner that
    /// restarted and resumes a match) shows the latest view, and recurrent
    /// memory started there would be play on a history the net never saw.
    pub const fn require_opening(&mut self) {
        self.opening = true;
    }

    /// Whether the answer last generated is one a person across the table
    /// should see the seat take its time over: not a pass, not a step of
    /// paying mana, not an answer forced by the question.
    #[must_use]
    pub const fn paced(&self) -> bool {
        self.paced
    }

    /// Who made the answer last generated.
    #[must_use]
    pub const fn last_by(&self) -> By4 {
        self.last_by
    }

    /// The question the answer last generated was made for.
    #[must_use]
    pub const fn last_asked(&self) -> Option<&Asked4> {
        self.last_asked.as_ref()
    }

    /// The brain, for what it counts of the game.
    #[must_use]
    pub const fn brain(&self) -> &B {
        &self.brain
    }

    /// How the game ended, once the table said so.
    #[must_use]
    pub const fn game_result(&self) -> Option<&GameResult> {
        self.result.as_ref()
    }

    /// The turn of the latest view this seat was shown; zero before one.
    #[must_use]
    pub fn turn(&self) -> u32 {
        self.memory.view().map_or(0, |view| view.turn)
    }

    /// A live socket gap cannot silently reuse incomplete recurrent memory.
    pub fn disconnected(&mut self) {
        self.done = true;
        self.report.failure =
            Some("seat transport interrupted; recurrent history is incomplete".into());
    }

    #[allow(clippy::too_many_lines)] // one frame's path, in the order the seat hears it
    fn hear_inner(&mut self, bytes: &[u8]) -> anyhow::Result<Vec<Envelope>> {
        self.last_decision = None;
        self.brain.validate_live_contract()?;
        let heard = self.memory.hear(bytes);
        let outgoing = Vec::new();
        match heard {
            Heard::Statics => {
                let statics = self.memory.statics().context("missing game setup")?;
                ensure!(
                    statics.your_seat == self.seat,
                    "game setup names another seat"
                );
                let teams: Vec<_> = statics.seats.iter().map(|seat| seat.team).collect();
                if let Some(game) = &self.game_id {
                    ensure!(
                        *game == statics.game_id && self.teams == teams,
                        "live game identity changed"
                    );
                } else {
                    ensure!(
                        !teams.is_empty()
                            && teams.len() <= 8
                            && usize::from(self.seat.get()) < teams.len(),
                        "invalid live roster"
                    );
                    self.brain.initialize(self.seat, &self.deck, &teams)?;
                    if let Some(head) = &mut self.member_head {
                        head.initialize(self.seat, &self.deck, teams.len());
                    }
                    let initial = crate::features4::SeatKnowledge4::from_deck_list(
                        self.seat,
                        teams.len(),
                        &self.deck,
                    );
                    audit::extend(
                        &mut self.history,
                        b"live_authorized_history_v1/init",
                        &serde_json::to_vec(&(
                            self.seat,
                            &initial.own_deck_cards,
                            &initial.inventory,
                            &teams,
                        ))?,
                    );
                    self.report.initializations += 1;
                    self.game_id = Some(statics.game_id.clone());
                    self.teams = teams;
                }
                self.observe_latest()?;
            }
            Heard::View => {
                self.observe_latest()?;
            }
            Heard::Question {
                seq, pending, raw, ..
            } => {
                if let Pending::GameOver(result) = &*pending {
                    self.report.won = Some(
                        result
                            .winner
                            .is_some_and(|winner| winner.includes(self.seat, None)),
                    );
                    self.report.drawn = Some(result.winner.is_none());
                    self.result = Some(*result);
                    self.done = true;
                    return Ok(outgoing);
                }
                // A decision for a player whose turn this seat controls
                // (Mindslaver, CR 724.5) names that player; the view names
                // this seat as the one awaited, and the table sends it its view
                // first.
                if pending.asked() != Some(self.seat) && !self.awaited() {
                    return Ok(outgoing);
                }
                if let Some((last, old_raw)) = &self.last_answered {
                    // Other seats' simultaneous opening answers advance the
                    // global seq while our already-sent opening answer waits.
                    // A new mulligan changes its count; bottoming happens once.
                    let opening_repeat = raw == *old_raw
                        && matches!(
                            *pending,
                            Pending::Mulligan { .. } | Pending::MulliganBottom { .. }
                        );
                    if seq < *last || (seq == *last && raw == *old_raw) || opening_repeat {
                        self.report.duplicate_questions += 1;
                        return Ok(outgoing);
                    }
                    ensure!(seq != *last, "same question sequence changed its content");
                }
                if self.member_head.is_some()
                    && let Some(waiting) = &self.waiting
                {
                    ensure!(
                        waiting.seq == seq && waiting.raw == raw,
                        "member history lost a waiting question"
                    );
                }
                self.waiting = Some(Question { seq, raw, pending });
            }
            Heard::Curtain => {
                self.curtain = true;
            }
            Heard::ClockProbe { .. } => {
                self.report.clock_probes += 1;
            }
            Heard::Refused(message) => {
                let class = match message.as_str() {
                    "not a human seat" => "not a human seat",
                    "illegal action for your seat" => "illegal action for your seat",
                    _ => "unclassified server refusal (text omitted)",
                };
                bail!("table refused neural seat action: {class}; refusing silent fallback")
            }
            Heard::Incompatible(_) => bail!("incompatible live protocol or view version"),
            // As a gap in the socket: a view skipped is recurrent history the
            // net never saw, and a snapshot does not give it back.
            Heard::Lost(_) => bail!("lost a live seat view; recurrent history is incomplete"),
            Heard::Unreadable(_) => bail!("unreadable live seat frame"),
            Heard::Other => {}
        }
        self.settle()
    }

    /// Whether the latest view waits for this seat.
    fn awaited(&self) -> bool {
        self.memory
            .view()
            .is_some_and(|view| view.awaiting == Some(self.seat))
    }

    #[allow(clippy::too_many_lines)] // one settling pass, in the order its answers go out
    fn settle(&mut self) -> anyhow::Result<Vec<Envelope>> {
        let mut outgoing = Vec::new();
        if self.game_id.is_some() && self.memory.view().is_some() && !self.ready {
            self.ready = true;
            outgoing.push(Envelope {
                msg: Some(v1::envelope::Msg::SeatReady(v1::SeatReady {})),
            });
        }
        if self.curtain
            && self.ready
            && let Some(question) = self.waiting.take()
        {
            let view = self
                .memory
                .view()
                .context("question arrived without an authorized view")?;
            if view.seq < question.seq {
                self.waiting = Some(question);
                return Ok(outgoing);
            }
            if view.seq > question.seq {
                ensure!(
                    self.member_head.is_none(),
                    "member question missed its own view"
                );
                self.report.duplicate_questions += 1;
                return Ok(outgoing);
            }
            if question.pending.asked() != Some(self.seat) && view.awaiting != Some(self.seat) {
                return Ok(outgoing);
            }
            ensure!(
                !self.opening
                    || self.report.answers > 0
                    || matches!(*question.pending, Pending::Mulligan { taken: 0, .. }),
                "the seat's first question was not the game's opening; recurrent memory cannot start mid-game"
            );
            let view = policy_view(view, self.brain.retains_live_context());
            // Neither the neural policy nor the live draw override knows
            // Star's neutral seats or a hidden role. This includes choices
            // the normal policy would consider forced.
            let answer = if view.table.is_some() {
                LiveAnswer4 {
                    action: baylee_ai::HeuristicAgent::new(baylee_ai::AIProfile::STEADY)
                        .act(view.as_ref(), &question.pending),
                    provenance: crate::features4::StepProvenance4 {
                        source: SourceKind4::House,
                        ..Default::default()
                    },
                    draw: None,
                }
            } else if self.strict_raw {
                if let Some(head) = &mut self.member_head {
                    head.observe_question(view.as_ref())?;
                }
                self.brain.answer_with_member(
                    view.as_ref(),
                    &question.pending,
                    &self.teams,
                    self.member_head.as_mut(),
                )?
            } else {
                self.brain
                    .answer(view.as_ref(), &question.pending, &self.teams)?
            };
            // The view the brain answered: a take-back is offered only where
            // it names the cast (`answer_fault_in_view`).
            ensure!(
                crate::netplay4::strict::answer_fault_in_view(
                    &question.pending,
                    view.casting,
                    &answer.action,
                )
                .is_none(),
                "brain returned an invalid offered answer"
            );
            if self.strict_raw
                && view.table.is_none()
                && (answer.draw.is_some()
                    || !crate::planar::verified(
                        view.as_ref(),
                        &question.pending,
                        &self.teams,
                        &answer.action,
                        answer.provenance.source,
                    ))
            {
                validate_strict_raw(
                    &question.pending,
                    &answer,
                    view.casting,
                    &view.trigger_order,
                )?;
            }
            ensure!(
                answer.provenance.source != SourceKind4::External,
                "external actions cannot be attributed to a live neural brain"
            );
            audit::validate(answer.provenance)?;
            let action_json = serde_json::to_vec(&answer.action)?;
            let pending_json = serde_json::to_vec(&question.pending)?;
            let decision = LiveDecision4 {
                schema: "live_decision_audit_v1",
                decision: self.report.answers + 1,
                seq: question.seq,
                observation: self.report.observations,
                view_sha256: audit::digest(&serde_json::to_vec(view.as_ref())?),
                observation_sha256: audit::hex(&board_observation_sha256(view.as_ref())),
                pending_sha256: audit::digest(&pending_json),
                action_sha256: audit::digest(&action_json),
                history_sha256: audit::hex(&self.history.clone().finalize()),
                provenance: answer.provenance,
            };
            let menu = self.brain.menu();
            if let Some(rows) = &mut self.journal
                && view
                    .table
                    .is_none_or(|t| t.roles.is_none() && t.division.is_none())
            {
                rows.push(serde_json::json!({
                    "decision": decision.decision,
                    "source": answer.provenance.source,
                    "view": view.as_ref(),
                    "pending": &*question.pending,
                    "action": &answer.action,
                    "menu": menu,
                }));
            }
            audit::extend(&mut self.history, b"question", &pending_json);
            audit::extend(&mut self.history, b"action", &action_json);
            let asked = Asked4::of(decision.decision, &question, view.as_ref(), self.seat);
            self.last_decision = Some(decision);
            self.tally(&answer)?;
            self.last_asked = Some(asked);
            outgoing.push(Envelope {
                msg: Some(v1::envelope::Msg::PlayerAction(v1::PlayerActionMsg {
                    game_id: self.game_id.clone().unwrap_or_default(),
                    seat_token: String::new(),
                    action: baylee_core::wire::encode(&answer.action),
                })),
            });
            self.last_answered = Some((question.seq, question.raw));
        }
        Ok(outgoing)
    }

    /// Counts the answer just generated, by who made it, and says whether
    /// it is paced ([`Self::paced`]).
    fn tally(&mut self, answer: &LiveAnswer4) -> anyhow::Result<()> {
        self.report.answers += 1;
        for (group, fired) in self.brain.take_rules_fired() {
            *self
                .report
                .tactic_rules_fired
                .entry(group.to_owned())
                .or_default() += fired;
        }
        self.paced = answer.provenance.source != SourceKind4::Forced
            && !matches!(
                answer.action,
                PlayerAction::PassPriority
                    | PlayerAction::ChooseManaAbility { .. }
                    | PlayerAction::ActivateManaAbility { .. }
                    | PlayerAction::PayWindow { .. }
            );
        if let Some(draw) = &answer.draw {
            self.report.draw_offer_answers += 1;
            self.report.last_draw_decision = Some(draw.clone());
        }
        self.last_by = match answer.provenance.source {
            SourceKind4::Net => {
                self.report.neural_answers += 1;
                By4::Policy
            }
            SourceKind4::Forced => {
                self.report.forced_answers += 1;
                By4::Forced
            }
            SourceKind4::House => {
                self.report.fallback_answers += 1;
                let reason = if self.memory.view().is_some_and(|view| view.table.is_some()) {
                    Some("game_type")
                } else {
                    self.brain.fallback_reason()
                };
                match reason {
                    Some(reason) => {
                        *self
                            .report
                            .runtime_fallbacks
                            .entry(reason.to_owned())
                            .or_default() += 1;
                        By4::Runtime
                    }
                    None if answer.draw.is_none() => {
                        self.report.tactical_answers += 1;
                        By4::Policy
                    }
                    None => By4::Runtime,
                }
            }
            SourceKind4::Search => {
                self.report.search_answers += 1;
                By4::Policy
            }
            SourceKind4::External => {
                anyhow::bail!("external actions cannot be attributed to a live neural brain")
            }
        };
        Ok(())
    }

    fn observe_latest(&mut self) -> anyhow::Result<()> {
        if self.game_id.is_none() {
            return Ok(());
        }
        let Some(view) = self.memory.view() else {
            return Ok(());
        };
        ensure!(
            view.seat == self.seat && view.seats.len() == self.teams.len(),
            "view is not authorized for this seat/roster"
        );
        if view.table.is_some() {
            // These decisions belong entirely to the house. No neural
            // observation or recurrent state is needed, even on reconnect.
            return Ok(());
        }
        let view = policy_view(view, self.brain.retains_live_context());
        let digest = board_observation_hash(view.as_ref());
        if self.last_observation == Some(digest) {
            self.report.duplicate_observations += 1;
            return Ok(());
        }
        self.brain
            .observe(view.as_ref())
            .context("neural observation failed; recurrent trajectory stopped")?;
        audit::extend(
            &mut self.history,
            b"observation",
            &board_observation_sha256(view.as_ref()),
        );
        self.last_observation = Some(digest);
        self.report.observations += 1;
        Ok(())
    }
}

#[cfg(test)]
pub(crate) mod tests;
