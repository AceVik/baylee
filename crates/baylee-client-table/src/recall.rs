//! The memory and the runs at the table: `baylee_client_core::recall` holds
//! the rules, this holds the moment.
//!
//! One system, [`answer_what_is_known`], meets every question once
//! ([`Duel::meet_question`]): it gives the next answer of a run the player
//! has just sent, waits a beat over an answer the memory would give, and
//! opens the draft for a run of equal triggers. A target picked for a single
//! trigger is its yes, so the same system sends it.
//!
//! What an answer teaches is read where every answer leaves
//! ([`Duel::submit`] calls [`Duel::note_answer`]) and filed a frame later,
//! because the lasting part is the preferences'.

use crate::Duel;
use crate::cardtext::CardTexts;
use crate::prefs::Prefs;
use baylee_cards_dsl::Amount;
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::interaction::{Interaction, Pick, Series};
use baylee_client_core::recall::mays::MayRun;
use baylee_client_core::recall::responses::Responses;
use baylee_client_core::recall::run::{Order, Plan};
use baylee_client_core::recall::verdict::{
    Given, Kind, Question, Situation, Verdict, Why, question, verdict,
};
use baylee_client_core::recall::words::Names;
use baylee_client_core::recall::{Entry, Kept, Seen, Session, Span, Subject};
use baylee_client_core::targeting::Target;
use baylee_client_core::targeting::preview::{Hit, Impact, Tally};
use baylee_core::ids::{CardIndex, ObjectId, PlayerId};
use baylee_core::types::TargetSide;
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_view::PlayerView;
use bevy::prelude::*;

/// How long the client waits before it gives a remembered answer: long
/// enough to see it standing there and to stop it.
const BEAT: f32 = 0.6;
/// The same between two equal answers in a row: the player has seen the
/// first.
const BEAT_IN_A_ROW: f32 = 0.25;
/// A target picked sooner than this after its question came is the second
/// half of a double click on the one before: it stays picked, and the
/// confirm sends it. A press on a key or a button of an answer that soon
/// sends nothing ([`Duel::own_press`]).
const TOO_SOON: f32 = 0.35;
/// The most one frame counts for. A frame that took a second showed the
/// player nothing of that second.
const LONGEST_FRAME: f32 = 0.1;
/// How long the note about it stands.
const NOTE_SECS: f32 = 4.0;

/// The "remember" switch at one question.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Chip {
    /// The player has left it as it stood.
    Untouched,
    /// They set it to this long, or to not at all.
    Set(Option<Span>),
}

/// The question that stands, as the memory reads it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Asked {
    /// Which ability asks for what.
    pub question: Question,
    /// What the memory says to it.
    pub verdict: Verdict,
    /// What the player set "remember" to at this question.
    chip: Chip,
    /// How long until a remembered answer goes out.
    due: Option<f32>,
    /// How long it has stood.
    age: f32,
    /// A target was picked [`TOO_SOON`].
    hasty: bool,
}

/// The memory's part of what is drawn at a question, for the revisions that
/// say when to draw it again.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Face {
    question: Option<Question>,
    verdict: Option<Verdict>,
    answering: bool,
    remembering: Option<Span>,
    picked: usize,
    waiting: usize,
    suggested: bool,
}

impl Face {
    /// Whether the switch beside the answers is on.
    #[must_use]
    pub const fn remembers(&self) -> bool {
        self.remembering.is_some()
    }
}

/// The line over the shelf: what the memory did last.
#[derive(Clone, PartialEq, Debug)]
pub struct Note {
    /// What it is about.
    pub subject: Subject,
    /// The answer.
    pub given: Given,
    /// Whether the question asks for a target.
    pub targets: bool,
    /// How often in a row, or how long it is remembered from now on.
    pub said: Said,
    /// How long it still stands.
    left: f32,
}

/// What a [`Note`] tells.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Said {
    /// The memory answered, this often in a row.
    Answered(u32),
    /// The answer is remembered from now on.
    Learned(Span),
}

/// What the player's answer says about the memory, until it is filed.
#[derive(Clone, PartialEq, Debug)]
enum Lesson {
    /// Keep this.
    Learn(Entry, Given, bool),
    /// Forget what is known about this ability.
    Forget(Subject),
    /// The same answer in a new situation ([`Entry::confirmed`]).
    Widen(Subject, Seen),
}

/// Where the list of everything remembered is open
/// (`hud::ledge::menu::remembered`).
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct ListAt {
    /// Which page of it.
    pub page: usize,
    /// "Forget all" was pressed once.
    pub sure: bool,
}

/// The memory's part of a [`Duel`].
#[derive(Default)]
pub struct Recall {
    /// What this game remembers, and the pause.
    pub session: Session,
    /// Finite identical may decisions answered together.
    pub mays: MayRun,
    /// The question that stands, where the memory knows how to file it.
    pub asked: Option<Asked>,
    /// What it did last.
    pub note: Option<Note>,
    /// The list, while the game menu shows it.
    pub list: Option<ListAt>,
    /// Whether an opponent has answered what the player did.
    pub responses: Responses,
    order: Order,
    plan: Option<Plan>,
    lesson: Option<Lesson>,
    /// The answer going out is the memory's or a run's, not the player's.
    by_itself: bool,
    /// The game refused the last answer: the next question is the player's,
    /// or the same refused answer would go out again and again.
    distrust: bool,
}

impl Recall {
    /// Forgets the question and everything on its way, and keeps what is
    /// remembered.
    pub fn let_go(&mut self) {
        let session = std::mem::take(&mut self.session);
        *self = Self {
            session,
            ..Self::default()
        };
    }

    /// The game refused what was sent last.
    pub fn refused(&mut self) {
        self.plan = None;
        self.distrust = true;
        if let Some(asked) = self.asked.as_mut() {
            asked.due = None;
        }
    }

    /// Whether the question has only just come, so that a press may still be
    /// the second half of one on the question before.
    #[must_use]
    pub fn is_new(&self) -> bool {
        self.asked.is_some_and(|asked| asked.age < TOO_SOON)
    }

    /// Whether a remembered answer is about to go out.
    #[must_use]
    pub fn is_answering(&self) -> bool {
        self.asked.is_some_and(|asked| asked.due.is_some())
    }
}

/// Reads amounts off the table for the preview and the memory.
fn counting(view: &PlayerView) -> impl Fn(&Amount) -> Option<i64> {
    move |amount| crate::targeting::count_now(view, amount)
}

/// What a hovered or listed target would suffer from the question that
/// stands.
#[must_use]
pub fn impact(duel: &Duel, target: Target) -> Option<Impact> {
    let view = duel.view.as_ref()?;
    Impact::read(view, duel.interaction.as_ref()?, target, &counting(view))
}

/// What the draft takes from each player, together with this player's
/// triggers already on the stack; empty while nothing is picked.
#[must_use]
pub fn sum(duel: &Duel, picks: &[Pick]) -> Vec<Hit> {
    let Some((view, i)) = duel.view.as_ref().zip(duel.interaction.as_ref()) else {
        return Vec::new();
    };
    if picks.is_empty() {
        return Vec::new();
    }
    let count = counting(view);
    Tally::on_the_stack(view, view.seat, &count)
        .with(view, i, picks, &count)
        .hits()
        .to_vec()
}

/// What the player loses whom this target costs life, with everything aimed
/// so far and this player's triggers on the stack: in a run beside the other
/// targets, for a single trigger instead of the one picked.
#[must_use]
pub fn total(duel: &Duel, target: Target) -> Option<Hit> {
    let i = duel.interaction.as_ref()?;
    let who = match (target, impact(duel, target)?) {
        (Target::Player(player), _) => player,
        (_, Impact::DestroyAndHit(hit)) => hit.who,
        _ => return None,
    };
    let pick = Pick::from(target);
    let picked = i.times_picked(pick) > 0;
    let mut all = if picked || i.series().is_some() {
        i.picks().to_vec()
    } else {
        Vec::new()
    };
    if !picked {
        all.push(pick);
    }
    sum(duel, &all).into_iter().find(|hit| hit.who == who)
}

/// How many triggers the confirm sends at the one player aimed at so far,
/// and what they leave of them.
#[must_use]
pub fn filled(duel: &Duel) -> Option<(usize, Hit)> {
    let i = duel.interaction.as_ref().filter(|_| duel.fills_the_run())?;
    let waiting = i.series()?.waiting;
    let pick = i.only_pick()?;
    let hits = sum(duel, &vec![pick; waiting]);
    let hit = hits.into_iter().find(|hit| Pick::Seat(hit.who) == pick)?;
    Some((waiting, hit))
}

/// What the preview says of a target: its effect, with the life the whole
/// answer leaves, so it and the target's tile name one number.
#[must_use]
pub fn foretold(duel: &Duel, target: Target) -> Option<Impact> {
    let impact = impact(duel, target)?;
    Some(match (impact, total(duel, target)) {
        (Impact::DestroyAndHit(_), Some(all)) => Impact::DestroyAndHit(all),
        (Impact::LifeLoss { amount, .. }, Some(all)) => Impact::LifeLoss {
            amount,
            before: all.before,
            after: all.after(),
        },
        (impact, _) => impact,
    })
}

/// Whether `pick` is one the click alone does not send, and why.
#[must_use]
pub fn second_thought(duel: &Duel, pick: Pick) -> Option<Phrase> {
    let (view, i) = duel.view.as_ref().zip(duel.interaction.as_ref())?;
    let count = counting(view);
    let now = Situation::new(view, duel.statics.as_ref(), &count);
    if now.falls_to_picks(i, &[pick]).contains(&view.seat) {
        return Some(Phrase::RecallCostsYou);
    }
    let side = view.targeting.as_ref().and_then(|t| t.side);
    // Where every target is the player's own, their own side is the point.
    let elsewhere = match i.pending() {
        Pending::ChooseTargets {
            options,
            player_options,
            ..
        } => {
            options.iter().any(|id| !now.is_own(Pick::Object(*id)))
                || player_options.iter().any(|p| !now.is_own(Pick::Seat(*p)))
        }
        _ => false,
    };
    (now.is_own(pick) && elsewhere && side != Some(TargetSide::Helpful))
        .then_some(Phrase::RunOwnSide)
}

/// An answer as the engine takes it.
fn action_of(given: Given, i: &Interaction) -> Option<PlayerAction> {
    match given {
        Given::Yes => i.answer_yes_no(true),
        Given::No if matches!(i.pending(), Pending::YesNo { .. }) => i.answer_yes_no(false),
        Given::No => Some(PlayerAction::ChooseObjects {
            objects: Vec::new(),
        }),
        Given::Target(Pick::Object(id)) => Some(PlayerAction::ChooseObjects { objects: vec![id] }),
        Given::Target(Pick::Seat(player)) => Some(PlayerAction::ChooseTargets {
            objects: Vec::new(),
            players: vec![player],
        }),
    }
}

/// Everything held down: while anything is, no remembered answer goes out.
#[derive(bevy::ecs::system::SystemParam)]
pub struct Held<'w> {
    keys: Option<Res<'w, ButtonInput<KeyCode>>>,
    buttons: Option<Res<'w, ButtonInput<MouseButton>>>,
    touches: Option<Res<'w, Touches>>,
}

impl Held<'_> {
    fn anything(&self) -> bool {
        self.keys
            .as_ref()
            .is_some_and(|k| k.get_pressed().next().is_some())
            || self
                .buttons
                .as_ref()
                .is_some_and(|b| b.get_pressed().next().is_some())
            || self
                .touches
                .as_ref()
                .is_some_and(|t| t.iter().next().is_some())
    }
}

/// Meets each question once, and sends what is already decided: the next
/// answer of a run, a remembered answer after its beat, a single trigger's
/// target as soon as it is picked.
///
/// Every write is asked for first: this runs each frame, and a `&mut duel`
/// through the `ResMut` marks the whole duel changed.
pub fn answer_what_is_known(
    mut duel: ResMut<Duel>,
    mut prefs: ResMut<Prefs>,
    time: Res<Time<Real>>,
    held: Held,
) {
    if duel.recall.lesson.is_some() {
        duel.file_the_lesson(&mut prefs);
    }
    if let Some(left) = duel.recall.note.as_ref().map(|note| note.left) {
        let left = left - time.delta_secs();
        if left <= 0.0 {
            duel.recall.note = None;
        } else if let Some(note) = duel.bypass_change_detection().recall.note.as_mut() {
            note.left = left;
        }
    }
    if duel.link_note.is_some() || !duel.outbox.is_empty() {
        return;
    }
    let Some(i) = duel.interaction.as_ref() else {
        return;
    };
    if !i.is_mine() {
        if duel.recall.asked.is_some() {
            duel.recall.asked = None;
        }
        return;
    }
    if !i.is_prepared() {
        // A run of mays answers its own next question (`run_autopilot`).
        if !duel.recall.mays.is_idle() && matches!(i.pending(), Pending::YesNo { .. }) {
            return;
        }
        if let Some(action) = duel.meet_question(&prefs.all().recall) {
            duel.submit_unasked(action);
        }
        return;
    }
    let picked = i.pick_count() > 0 && !i.is_suggested();
    let passed = time.delta_secs().min(LONGEST_FRAME);
    if let Some(asked) = duel.bypass_change_detection().recall.asked.as_mut() {
        asked.hasty |= picked && asked.age < TOO_SOON;
        asked.age += passed;
    }
    let Some((asked, i)) = duel.recall.asked.zip(duel.interaction.as_ref()) else {
        return;
    };
    if let (Some(due), Verdict::Give(given)) = (asked.due, asked.verdict) {
        // The player has touched the answer, or has asked to stop at this
        // point of the stack: it is theirs now. A target clicked while the
        // memory would say "don't" is as much an answer as another target.
        if picked
            || matches!(given, Given::Target(_)) && !i.is_suggested()
            || duel.stack_stop_requested
            || duel.at_marked_stack_top()
            || duel.question_is_aside()
        {
            duel.take_over();
            return;
        }
        if held.anything() {
            return;
        }
        let due = due - passed;
        if due > 0.0 {
            if let Some(asked) = duel.bypass_change_detection().recall.asked.as_mut() {
                asked.due = Some(due);
            }
            return;
        }
        if let Some(action) = action_of(given, i) {
            duel.note_use(asked.question.subject, &mut prefs);
            duel.tell(asked.question, given);
            duel.submit_unasked(action);
        }
        return;
    }
    // The pick is the yes.
    if matches!(asked.question.kind, Kind::Target { .. })
        && !asked.hasty
        && i.series().is_none()
        && !i.is_suggested()
        && let Some(pick) = i.only_pick()
        && second_thought(&duel, pick).is_none()
        && let Some(action) = i.confirm()
    {
        duel.submit(action);
    }
}

impl Duel {
    /// Sends an answer the player did not give at this question.
    fn submit_unasked(&mut self, action: PlayerAction) {
        self.recall.by_itself = true;
        self.submit_quietly(action);
        self.recall.by_itself = false;
    }

    /// Reads the question that has just come: the next answer of a run, or
    /// `None` with everything laid out for the player and the memory.
    fn meet_question(&mut self, kept: &Kept) -> Option<PlayerAction> {
        self.recall.asked = None;
        let i = self.interaction.as_mut()?;
        i.set_prepared();
        let view = self.view.as_ref()?;
        let asked = question(view, i);
        let waiting = match asked {
            Some(Question {
                subject,
                kind: Kind::Target { .. },
            }) => {
                let batch = view.targeting.as_ref().map_or(1, |t| t.batch_count);
                self.recall
                    .order
                    .arrive(subject, view.turn)
                    .max(usize::try_from(batch).unwrap_or(1))
            }
            _ => 1,
        };
        if let Some(plan) = self.recall.plan.as_mut() {
            let given = plan.give(asked, i, view.turn);
            if plan.is_over() {
                self.recall.plan = None;
            }
            if let Some(action) = given.and_then(|given| action_of(given, i)) {
                return Some(action);
            }
        }
        let question = asked?;
        let count = counting(view);
        let now = Situation::new(view, self.statics.as_ref(), &count)
            .answered(self.recall.responses.heard());
        let session = &self.recall.session;
        let says = verdict(
            &now,
            i,
            question,
            session.current(kept, view.turn, question.subject),
            session.is_paused(view.turn),
        );
        let says = if std::mem::take(&mut self.recall.distrust) {
            Verdict::Ask
        } else {
            says
        };
        let due = match says {
            Verdict::Give(given) => {
                if let Given::Target(pick) = given {
                    i.suggest(pick);
                }
                let again = self.recall.note.as_ref().is_some_and(|note| {
                    note.subject == question.subject
                        && note.given == given
                        && matches!(note.said, Said::Answered(_))
                });
                Some(if again { BEAT_IN_A_ROW } else { BEAT })
            }
            Verdict::Ask | Verdict::Suggest { .. } => {
                if waiting > 1 {
                    let repeat = first_target(i).is_none_or(|target| {
                        Impact::read(view, i, target, &count).is_none_or(Impact::adds_up)
                    });
                    i.open_series(Series { waiting, repeat });
                }
                if let Verdict::Suggest {
                    given: Some(Given::Target(pick)),
                    ..
                } = says
                {
                    i.suggest(pick);
                }
                None
            }
        };
        self.recall.asked = Some(Asked {
            question,
            verdict: says,
            chip: Chip::Untouched,
            due,
            age: 0.0,
            hasty: false,
        });
        None
    }

    /// The player answers this one: the memory's answer stays picked and is
    /// not sent.
    pub(crate) fn take_over(&mut self) {
        if let Some(asked) = self.recall.asked.as_mut() {
            asked.due = None;
        }
    }

    /// The player pressed a key or a button of an answer, whichever it was:
    /// from here on the question is theirs, and nothing remembered goes out
    /// at it. `false` where the question has only just come, because the
    /// press is then the second half of one on the question before.
    pub fn own_press(&mut self) -> bool {
        self.take_over();
        !self.recall.is_new()
    }

    /// The account's line this answer came from was used, so it is not the
    /// next to make room.
    fn note_use(&self, subject: Subject, prefs: &mut Prefs) {
        let Some(turn) = self.view.as_ref().map(|view| view.turn) else {
            return;
        };
        let kept = &prefs.all().recall;
        let Some(line) = self
            .recall
            .session
            .current(kept, turn, subject)
            .filter(|line| line.span.lasts())
            .cloned()
        else {
            return;
        };
        let mut kept = kept.clone();
        if kept.used(&line) {
            prefs.edit().recall = kept;
        }
    }

    /// Stops every remembered answer until this turn ends, or lets them
    /// speak again; the question that stands is the player's either way.
    pub fn stop_remembered(&mut self, stop: bool) {
        let Some(turn) = self.view.as_ref().map(|view| view.turn) else {
            return;
        };
        self.recall.session.pause(turn, stop);
        self.recall.plan = None;
        self.take_over();
    }

    /// Whether the player stopped the memory in this turn.
    #[must_use]
    pub fn remembered_is_stopped(&self) -> bool {
        self.view
            .as_ref()
            .is_some_and(|view| self.recall.session.is_paused(view.turn))
    }

    /// Says what the memory has just answered.
    fn tell(&mut self, question: Question, given: Given) {
        let times = match &self.recall.note {
            Some(Note {
                subject,
                given: last,
                said: Said::Answered(times),
                ..
            }) if *subject == question.subject && *last == given => times + 1,
            _ => 1,
        };
        self.recall.note = Some(Note {
            subject: question.subject,
            given,
            targets: matches!(question.kind, Kind::Target { .. }),
            said: Said::Answered(times),
            left: NOTE_SECS,
        });
    }

    /// The answer standing in the draft of a question the memory files:
    /// `None` while targets differ, because "the same again" is then none of
    /// them.
    #[must_use]
    pub fn drafted(&self) -> Option<Given> {
        let i = self.interaction.as_ref()?;
        i.only_pick().map(Given::Target)
    }

    /// The spans the "remember" switch offers at the question that stands.
    #[must_use]
    pub fn spans_offered(&self) -> Vec<Span> {
        let Some((view, asked)) = self.view.as_ref().zip(self.recall.asked) else {
            return Vec::new();
        };
        let deck = self.recall.session.deck.is_some();
        let count = counting(view);
        let now = Situation::new(view, self.statics.as_ref(), &count);
        let given = match asked.question.kind {
            Kind::May => Given::Yes,
            Kind::Target { .. } => self.drafted().unwrap_or(Given::No),
        };
        now.spans(given, deck)
    }

    /// What the switch shows: how long the answer to this question is
    /// remembered, `None` for not at all.
    #[must_use]
    pub fn remembering(&self, kept: &Kept) -> Option<Span> {
        let asked = self.recall.asked?;
        if let Chip::Set(span) = asked.chip {
            return span;
        }
        let turn = self.view.as_ref()?.turn;
        self.recall
            .session
            .current(kept, turn, asked.question.subject)
            .filter(|entry| entry.answer.is_some())
            .map(|entry| entry.span)
    }

    /// A press on the switch: the next span, and off after the last.
    pub fn press_remember(&mut self, kept: &Kept) {
        let next = Span::after(self.remembering(kept), &self.spans_offered());
        if let Some(asked) = self.recall.asked.as_mut() {
            asked.chip = Chip::Set(next);
            asked.due = None;
        }
    }

    /// Reads what the player's answer teaches, and what of a run it leaves
    /// for the questions that follow. Called where every answer leaves,
    /// before the draft is let go.
    pub(crate) fn note_answer(&mut self, action: &PlayerAction) {
        if action.is_automation_setting() {
            return;
        }
        if let (PlayerAction::Arrange { piles }, Some(view)) = (action, self.view.as_ref())
            && let Some(top_first) = piles.first()
            && !view.trigger_order.is_empty()
        {
            self.recall.order = Order::answered(&view.trigger_order, top_first, view.turn);
        }
        let Some((asked, i)) = self.recall.asked.take().zip(self.interaction.as_ref()) else {
            return;
        };
        let Some(view) = self.view.as_ref() else {
            return;
        };
        let targets = matches!(asked.question.kind, Kind::Target { .. });
        if let Some(series) = i.series() {
            let (rest, batch) = match action {
                PlayerAction::ChooseTargetBatch { count, .. } => (
                    i.picks().get(1..).unwrap_or_default(),
                    usize::try_from(*count).unwrap_or(1),
                ),
                _ => (i.rest_of_series(), 1),
            };
            debug_assert!(series.waiting >= batch);
            self.recall.plan = Plan::new(
                asked.question.subject,
                view.turn,
                rest.iter().skip(batch - 1).map(|pick| Given::Target(*pick)),
            );
        }
        if self.recall.by_itself {
            return;
        }
        let given = match action {
            PlayerAction::YesNo(true) => Given::Yes,
            PlayerAction::YesNo(false) => Given::No,
            _ if i.picks().is_empty() => Given::No,
            _ => match i.only_pick() {
                Some(pick) => Given::Target(pick),
                None => return,
            },
        };
        let count = counting(view);
        let now = Situation::new(view, self.statics.as_ref(), &count)
            .answered(self.recall.responses.heard());
        let seen = now.seen(i, asked.question, given);
        self.recall.lesson = match (asked.chip, asked.verdict) {
            (Chip::Set(Some(span)), _) => {
                // A seat means nothing in another game: kept for this one.
                let span = if now.keep(given, span).is_some() {
                    span
                } else {
                    Span::Game
                };
                now.keep(given, span).map(|answer| {
                    Lesson::Learn(
                        Entry {
                            answer: Some(answer),
                            seen,
                            ..Entry::empty(asked.question.subject, span)
                        },
                        given,
                        targets,
                    )
                })
            }
            (Chip::Set(None), _) => Some(Lesson::Forget(asked.question.subject)),
            (Chip::Untouched, Verdict::Suggest { given: was, why })
                if was == Some(given) && why.teaches() =>
            {
                Some(Lesson::Widen(asked.question.subject, seen))
            }
            // Another answer than the remembered one is an exception.
            _ => None,
        };
    }

    /// Puts what the last answer taught where it belongs.
    fn file_the_lesson(&mut self, prefs: &mut Prefs) {
        let Some((lesson, turn)) = self
            .recall
            .lesson
            .take()
            .zip(self.view.as_ref().map(|view| view.turn))
        else {
            return;
        };
        let session = &mut self.recall.session;
        let mut kept = prefs.all().recall.clone();
        let changed = match lesson {
            Lesson::Learn(mut entry, given, targets) => {
                // The pass beside it is another word about the ability.
                entry.pass = session.shown(&kept, turn, entry.subject).pass;
                let (subject, span) = (entry.subject, entry.span);
                let changed = session.learn(&mut kept, turn, entry);
                self.recall.note = Some(Note {
                    subject,
                    given,
                    targets,
                    said: Said::Learned(span),
                    left: NOTE_SECS,
                });
                changed
            }
            Lesson::Forget(subject) => session.forget(&mut kept, subject),
            Lesson::Widen(subject, seen) => {
                let Some(entry) = session
                    .current(&kept, turn, subject)
                    .and_then(|entry| entry.confirmed(seen))
                else {
                    return;
                };
                session.learn(&mut kept, turn, entry)
            }
        };
        if changed {
            prefs.edit().recall = kept;
        }
    }

    /// Yes, or no, to every equal "may" that waits on the stack. `false`
    /// where fewer than two do.
    pub fn answer_all_mays(&mut self, yes: bool) -> bool {
        let run = self
            .view
            .as_ref()
            .zip(self.interaction.as_ref())
            .and_then(|(view, i)| MayRun::begin(view, i.pending(), yes));
        let Some(run) = run else {
            return false;
        };
        self.recall.mays = run;
        true
    }

    /// "Don't": no target for the trigger that asks, and for every one of
    /// its run that has none yet. `None` where no target is not an answer.
    pub fn decline_target(&mut self) -> bool {
        let Some(Asked {
            question:
                Question {
                    subject,
                    kind: Kind::Target { optional: true },
                },
            ..
        }) = self.recall.asked
        else {
            return false;
        };
        if self.link_note.is_some() {
            return true;
        }
        let turn = self.view.as_ref().map_or(0, |view| view.turn);
        let Some(i) = self.interaction.as_mut() else {
            return false;
        };
        if i.is_suggested() || i.series().is_none() {
            i.cancel();
        }
        let picked = i.pick_count();
        let left = i.series().map_or(1, |s| s.waiting) - picked;
        let after: Vec<Given> = i
            .rest_of_series()
            .iter()
            .map(|pick| Given::Target(*pick))
            .chain(std::iter::repeat_n(
                Given::No,
                if picked == 0 { left - 1 } else { left },
            ))
            .collect();
        let Some(action) = i.confirm() else {
            return false;
        };
        self.submit(action);
        self.recall.plan = Plan::new(subject, turn, after);
        true
    }

    /// Whether the confirm sends the whole run at the one target named so
    /// far: only where hits on one target add up. Destroying an artifact four
    /// times is nothing, so there the confirm sends what is picked and the
    /// others are asked again.
    #[must_use]
    pub fn fills_the_run(&self) -> bool {
        self.interaction.as_ref().is_some_and(|i| {
            i.series()
                .is_some_and(|series| series.repeat && i.pick_count() < series.waiting)
                && i.only_pick().is_some()
                && !i.is_suggested()
        })
    }

    /// "All of them at this one": the rest of the run gets the target picked,
    /// and the run goes out. As many as the engine calls identical go in one
    /// message.
    pub fn send_all_at_one(&mut self) -> bool {
        if !self.fills_the_run() {
            return false;
        }
        let batch = self
            .view
            .as_ref()
            .and_then(|view| view.targeting.as_ref())
            .map_or(1, |targeting| targeting.batch_count);
        let Some(i) = self.interaction.as_mut() else {
            return false;
        };
        let Some(pick) = i.only_pick() else {
            return false;
        };
        i.fill_series(pick);
        let (objects, players) = match pick {
            Pick::Object(id) => (vec![id], Vec::new()),
            Pick::Seat(player) => (Vec::new(), vec![player]),
        };
        let action = if batch > 1 {
            PlayerAction::ChooseTargetBatch {
                objects,
                players,
                count: batch,
            }
        } else {
            let Some(action) = i.confirm() else {
                return false;
            };
            action
        };
        self.submit(action);
        true
    }

    /// "Send the run" (`⇧Enter`, and the button that says so): all of it at
    /// the one target named, or every trigger at the target it was given. The
    /// ones without a target are asked again.
    pub fn send_the_run(&mut self) -> bool {
        if self.send_all_at_one() {
            return true;
        }
        let action = self
            .interaction
            .as_ref()
            .zip(self.view.as_ref())
            .and_then(|(i, view)| {
                baylee_client_core::targeting::batch_answer(i, view).or_else(|| {
                    i.confirm()
                        .filter(|_| i.series().is_some() && i.pick_count() > 0)
                })
            });
        let Some(action) = action else {
            return false;
        };
        self.submit(action);
        true
    }

    /// The remembered answer that is about to go out.
    #[must_use]
    pub fn answering(&self) -> Option<Given> {
        let asked = self.recall.asked.filter(|asked| asked.due.is_some())?;
        match asked.verdict {
            Verdict::Give(given) => Some(given),
            Verdict::Ask | Verdict::Suggest { .. } => None,
        }
    }

    /// What of all this the shelf and the sheet draw.
    #[must_use]
    pub fn recall_face(&self, kept: &Kept) -> Face {
        let i = self.interaction.as_ref();
        Face {
            question: self.recall.asked.map(|asked| asked.question),
            verdict: self.recall.asked.map(|asked| asked.verdict),
            answering: self.recall.is_answering(),
            remembering: self.remembering(kept),
            picked: i.map_or(0, Interaction::pick_count),
            waiting: i.and_then(Interaction::series).map_or(1, |s| s.waiting),
            suggested: i.is_some_and(Interaction::is_suggested),
        }
    }

    /// Why the client asks although it knows an answer.
    #[must_use]
    pub fn why_asked(&self) -> Option<Why> {
        match self.recall.asked?.verdict {
            Verdict::Suggest { why, .. } => Some(why),
            Verdict::Ask | Verdict::Give(_) => None,
        }
    }
}

/// The first target the question offers.
fn first_target(i: &Interaction) -> Option<Target> {
    match i.pending() {
        Pending::ChooseTargets {
            options,
            player_options,
            ..
        } => options
            .first()
            .map(|id| Target::Object(*id))
            .or_else(|| player_options.first().map(|p| Target::Player(*p))),
        _ => None,
    }
}

/// The table's names for [`baylee_client_core::recall::words`].
pub struct TableNames<'a> {
    /// The table.
    pub duel: &'a Duel,
    /// The interface's language.
    pub lang: Lang,
    /// Card names in it.
    pub texts: Option<&'a CardTexts>,
}

impl Names for TableNames<'_> {
    fn seat(&self, player: PlayerId) -> String {
        crate::hud::seat_called(self.duel, self.lang, player)
    }

    fn object(&self, id: ObjectId) -> Option<String> {
        let view = self.duel.view.as_ref()?;
        let object = view.object(id)?;
        Some(self.texts.map_or_else(
            || object.name.to_string(),
            |texts| crate::face::name_in(object, view, texts, self.lang),
        ))
    }

    fn card(&self, card: CardIndex) -> String {
        self.texts
            .and_then(|texts| texts.face(card, 0))
            .map(|face| face.name)
            .or_else(|| Some(baylee_cards::by_index(card)?.faces.first()?.name.to_owned()))
            .unwrap_or_default()
    }
}

#[cfg(test)]
pub(crate) mod tests;
