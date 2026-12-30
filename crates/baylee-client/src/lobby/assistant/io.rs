//! The assistant's calls on the account worker: the offer, the ask, a poll
//! at most once a second and a cancel, each one short exchange submitted on
//! its own, so chat and saves on the same worker never wait behind a job.
//! The lobby paces them from here; nothing waits inside the worker.
//!
//! An answer for a job the player called off, or for another account, is
//! dropped. A Central without the assistant answers the offer with a
//! refusal, which reads as nothing offered: the controls are drawn off.
//!
//! The lobby is drawn again only when something it shows moved
//! ([`super::Seen`]): a frame that only waits for Central writes nothing.

use super::super::{LobbyState, Screen, central::Handle};
use super::{Seen, deck, search, table};
use crate::DuelPhase;
use crate::lobby::room::presets;
use crate::settings::ClientSettings;
use crate::zone_assistant::Slot;
use crate::zonehelp::Outcome;
use baylee_account::Error;
use baylee_account::{Polled, Started};
use baylee_client_core::assistant::{self as core, Answer, Offer, Stage};
use baylee_client_core::i18n::Phrase;
use bevy::prelude::*;
use std::sync::{Mutex, PoisonError, mpsc};

/// Where an answer from the account worker arrives.
type Inbox<T> = Mutex<mpsc::Receiver<T>>;
/// A poll's answer, with the job it asked about.
type Polling = Inbox<([u8; 16], Result<Polled, Error>)>;

/// How long an offer stands before it is asked again while a place that
/// asks is open: the day's count and an operator's switch move slowly.
const OFFER_STANDS: f64 = 300.0;
/// How often a running job is asked about: Central's own pace.
const POLL_EVERY: f64 = 1.0;

/// The calls on their way.
#[derive(Default)]
pub(super) struct Io {
    /// The Central session the offer and the job belong to.
    session: Option<u64>,
    /// When the offer was last asked for.
    offered_at: Option<f64>,
    offering: Option<Inbox<Result<Offer, Error>>>,
    asking: Option<Inbox<Result<Started, Error>>>,
    discard: bool,
    polling: Option<Polling>,
    polled_at: f64,
}

impl Io {
    /// An old start reply must never become the handle of a newer question.
    pub(super) fn discard_start(&mut self) {
        self.discard = self.asking.is_some();
    }

    /// Whether the offer belongs to a Central session: without one the
    /// controls ask the player to sign in.
    pub(super) const fn signed_in(&self) -> bool {
        self.session.is_some()
    }

    /// The calls of Central session `session`, none out yet.
    #[cfg(test)]
    pub(super) fn for_session(session: u64) -> Self {
        Self {
            session: Some(session),
            ..Self::default()
        }
    }
}

pub(super) fn install(app: &mut App) {
    app.add_systems(
        Update,
        tick.after(super::super::poll)
            .before(super::super::ui)
            .before(crate::log_assistant::sync),
    );
}

/// What a worker behind `inbox` sent: `None` while it works, `Some(None)`
/// when it stopped without an answer (a sign-out).
#[allow(clippy::option_option)] // working, stopped, or answered: an inbox's three states
fn taken<T>(inbox: &Inbox<T>) -> Option<Option<T>> {
    match inbox
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .try_recv()
    {
        Ok(answer) => Some(Some(answer)),
        Err(mpsc::TryRecvError::Empty) => None,
        Err(mpsc::TryRecvError::Disconnected) => Some(None),
    }
}

/// Whether a place that asks is open: the deck builder, or the form for a
/// new table.
fn wanted(state: &LobbyState) -> bool {
    matches!(state.lobby.screen(), Screen::Build) || table::here(state) || presets::here(state)
}

/// Whether the offer wants asking for again.
fn offer_due(io: &Io, now: f64) -> bool {
    io.offered_at.is_none_or(|at| now - at >= OFFER_STANDS)
}

/// One frame of the assistant: the session, the device's setting, the
/// calls out and the answers in, and what the places that ask let go.
fn tick(
    mut state: ResMut<LobbyState>,
    time: Res<Time>,
    mut settings: Option<ResMut<ClientSettings>>,
    phase: Res<State<DuelPhase>>,
    report: Option<Res<crate::report::ReportDesk>>,
) {
    let now = time.elapsed_secs_f64();
    let session = state
        .central_handle()
        .filter(Handle::is_active)
        .map(|_| state.lobby.session_serial());
    let at_table = *phase.get() != DuelPhase::Closed;
    let wanted = at_table || wanted(&state) || report.is_some_and(|desk| desk.holds_keyboard());
    let assist = &state.assist;
    let busy = assist.core.job.is_some()
        || !assist.dropping.is_empty()
        || assist.io.offering.is_some()
        || assist.io.asking.is_some()
        || assist.io.session != session
        || (wanted && offer_due(&assist.io, now))
        || assist.core.said.is_some()
        || assist.search.open
        || assist.search.landed.is_some()
        || assist.table.busy()
        || state.starts.open()
        || deck::busy(&assist.deck)
        || settings
            .as_ref()
            .is_some_and(|settings| settings.assistant_told != assist.told);
    if !busy {
        return;
    }
    let before = Seen::of(&state.assist);
    let lobby = state.bypass_change_detection();
    lobby.assist.now = now;
    let mut moved = false;
    if lobby.assist.io.session != session {
        lobby.assist.forget();
        lobby.assist.io = Io {
            session,
            ..Io::default()
        };
        moved = true;
    }
    moved |= mirror_told(lobby, settings.as_mut());
    if let Some(handle) = lobby.central_handle().filter(Handle::is_active) {
        for job in std::mem::take(&mut lobby.assist.dropping) {
            let _ = handle.submit(async move |account| {
                let _ = account.assistant_cancel(job).await;
            });
        }
        moved |= offer(lobby, &handle, wanted, now);
        ask(lobby, &handle);
        poll(lobby, &handle, now);
    } else {
        lobby.assist.dropping.clear();
    }
    if at_table {
        return;
    }
    let in_builder = matches!(lobby.lobby.screen(), Screen::Build);
    presets::settle(lobby);
    if !presets::pending(lobby) {
        search::settle(lobby, in_builder);
        table::settle(lobby);
        deck::settle(lobby);
    }
    if moved || Seen::of(&lobby.assist) != before {
        state.set_changed();
    }
}

/// The device's setting and the lobby's copy agree: read at the start,
/// written once a request went out under a provider not named before.
/// Whether the lobby's copy moved. The settings are written through only
/// when they move: other systems read their change.
fn mirror_told(state: &mut LobbyState, settings: Option<&mut ResMut<ClientSettings>>) -> bool {
    let Some(settings) = settings else {
        return false;
    };
    if state.assist.told.is_empty() {
        if settings.assistant_told.is_empty() {
            return false;
        }
        state.assist.told.clone_from(&settings.assistant_told);
        return true;
    }
    if settings.assistant_told != state.assist.told {
        settings.assistant_told.clone_from(&state.assist.told);
        settings.save();
    }
    false
}

/// The offer: asked while a place that asks is open and it is due, read
/// when it comes. A refusal or a failure reads as nothing offered.
/// Whether what is offered moved.
fn offer(state: &mut LobbyState, handle: &Handle, wanted: bool, now: f64) -> bool {
    let io = &mut state.assist.io;
    if let Some(inbox) = &io.offering
        && let Some(answer) = taken(inbox)
    {
        io.offering = None;
        let offer = answer.and_then(Result::ok);
        let moved = offer != state.assist.core.offer;
        state.assist.core.offer = offer;
        return moved;
    }
    if io.offering.is_some() || !wanted || !offer_due(io, now) {
        return false;
    }
    let (send, receive) = mpsc::sync_channel(1);
    if handle.submit(async move |account| {
        let _ = send.send(account.assistant_offer().await);
    }) {
        io.offering = Some(Mutex::new(receive));
        io.offered_at = Some(now);
    }
    false
}

/// The ask: sent once, answered with a job or a reason.
fn ask(state: &mut LobbyState, handle: &Handle) {
    if let Some(inbox) = &state.assist.io.asking
        && let Some(answer) = taken(inbox)
    {
        state.assist.io.asking = None;
        let asking = !std::mem::take(&mut state.assist.io.discard)
            && state
                .assist
                .core
                .job
                .as_ref()
                .is_some_and(|job| job.stage == Stage::Asking);
        match answer {
            Some(Ok(Started::Job { job, within_secs })) if asking => {
                state.assist.core.started(job, within_secs);
            }
            // Called off before Central answered: drop the job it started.
            Some(Ok(Started::Job { job, .. })) => state.assist.dropping.push(job),
            Some(Ok(Started::Declined(reason))) if asking => {
                if reason == core::Declined::NotOffered {
                    state.assist.io.offered_at = None;
                    state.assist.refused = state.assist.core.job.as_ref().map(|job| job.task);
                }
                end(state, core::declined(reason));
            }
            // Nothing runs and nothing was charged: the zone dialog, which
            // named the cards, asks again without these.
            Some(Ok(Started::Unlisted(places))) if asking && state.assist.zone.waits() => {
                state.assist.core.cancel();
                state.assist.since = None;
                state.assist.zone = Slot::Came(Outcome::Lacks(places));
            }
            Some(Ok(Started::Unlisted(_))) if asking => end(state, Phrase::AssistFailed),
            Some(Ok(Started::Declined(_) | Started::Unlisted(_))) => {}
            Some(Err(_)) | None => {
                if asking {
                    end(state, Phrase::AssistUnavailable);
                }
            }
        }
        return;
    }
    let Some(job) = state.assist.core.job.as_ref() else {
        return;
    };
    if job.stage != Stage::Asking || state.assist.io.asking.is_some() {
        return;
    }
    let Some(tier) = state.assist.core.tier() else {
        end(state, Phrase::AssistUnavailable);
        return;
    };
    let language = core::language(state.lobby.lang());
    let ask = job.ask.clone();
    let (send, receive) = mpsc::sync_channel(1);
    if handle.submit(async move |account| {
        let _ = send.send(account.assistant_ask(tier, language, ask).await);
    }) {
        state.assist.io.asking = Some(Mutex::new(receive));
    } else {
        end(state, Phrase::AssistBusy);
    }
}

/// The running job's handle.
fn running(state: &LobbyState) -> Option<[u8; 16]> {
    match state.assist.core.job.as_ref()?.stage {
        Stage::Running { job, .. } => Some(job),
        Stage::Asking => None,
    }
}

/// The running job: asked about once a second, its answer handed to the
/// place that asked.
fn poll(state: &mut LobbyState, handle: &Handle, now: f64) {
    if let Some(inbox) = &state.assist.io.polling
        && let Some(answer) = taken(inbox)
    {
        state.assist.io.polling = None;
        let Some((polled, answer)) = answer else {
            if running(state).is_some() {
                end(state, Phrase::AssistUnavailable);
            }
            return;
        };
        // An answer for a job called off since is nobody's.
        if running(state) != Some(polled) {
            return;
        }
        match answer {
            Ok(Polled::Pending { secs }) => state.assist.core.pending(secs),
            Ok(Polled::Done { answer, left }) => finish(state, polled, answer, left),
            Ok(Polled::Failed(cause)) => end(state, core::failed(cause)),
            Ok(Polled::Gone) => end(state, Phrase::AssistFailed),
            // An answer outside the SDK's bounds is not usable.
            Err(Error::Rejected) => end(state, Phrase::AssistUnreadable),
            Err(_) => end(state, Phrase::AssistUnavailable),
        }
        return;
    }
    let Some(job) = running(state) else {
        return;
    };
    if state.assist.io.polling.is_some() || now - state.assist.io.polled_at < POLL_EVERY {
        return;
    }
    let Some(ask) = state.assist.core.job.as_ref().map(|out| out.ask.clone()) else {
        return;
    };
    let (send, receive) = mpsc::sync_channel(1);
    if handle.submit(async move |account| {
        let _ = send.send((job, account.assistant_poll(job, ask).await));
    }) {
        state.assist.io.polling = Some(Mutex::new(receive));
        state.assist.io.polled_at = now;
    }
}

/// A checked suggestion is still untrusted UI text. Refuse invisible
/// directional controls that can disguise a card name or reverse a note.
fn readable(answer: &Answer) -> bool {
    let clean = |s: &str| {
        !s.chars().any(|c| matches!(c, '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'))
    };
    match answer {
        Answer::LogExplanation(plan) => clean(&plan.explanation),
        Answer::GameLog(plan) | Answer::BugReview(plan) => clean(&plan.explanation),
        Answer::ZoneHelp(help) => {
            clean(&help.say) && help.marks.iter().all(|mark| clean(&mark.why))
        }
        Answer::Room(plan) => {
            use baylee_client_core::assistant::RoomPlan;
            match plan {
                RoomPlan::Seat { choice, .. } => choice.as_deref().is_none_or(clean),
                RoomPlan::Rules { name, .. } => name.as_deref().is_none_or(clean),
                RoomPlan::List { name } => clean(name),
                RoomPlan::Position { cards, .. } => cards.iter().all(|c| clean(c)),
                _ => true,
            }
        }
        Answer::RoomSteps(plan) => {
            use baylee_client_core::assistant::steps::Step;
            plan.steps.iter().all(|step| match step {
                Step::Name { name } => clean(name),
                Step::TeamName { name, .. } => name.as_deref().is_none_or(clean),
                Step::Start { cards, .. } => cards.iter().all(|card| clean(card)),
                _ => true,
            })
        }
        Answer::Search(p) => clean(&p.query) && p.note.as_deref().is_none_or(clean),
        Answer::Table(p) => {
            p.name.as_deref().is_none_or(clean) && p.note.as_deref().is_none_or(clean)
        }
        Answer::Deck(p) => {
            p.name.as_deref().is_none_or(clean) && p.rows.iter().all(|r| clean(&r.name))
        }
    }
}

/// Bind every result to the original job and its exact choices before
/// dispatching to any editor. No answer represents a button press.
pub(in crate::lobby) fn finish(state: &mut LobbyState, id: [u8; 16], answer: Answer, left: u16) {
    if running(state) != Some(id) {
        return;
    }
    state.assist.since = None;
    let Some(job) = state.assist.core.done(left) else {
        return;
    };
    if job.ask.task() != job.task || answer.check(&job.ask).is_err() || !readable(&answer) {
        state.assist.core.said = Some((job.task, Phrase::AssistUnreadable));
        return;
    }
    let Some(answer) = state.assist.zone.take(answer) else {
        return;
    };
    if let Answer::LogExplanation(plan) = answer {
        state.assist.explanation = Some(plan);
        return;
    }
    if let Answer::GameLog(plan) | Answer::BugReview(plan) = answer {
        state.assist.finding = Some((job.task, plan));
        return;
    }
    if presets::pending(state) {
        presets::land(state, &answer);
        return;
    }
    match answer {
        Answer::Room(_)
        | Answer::RoomSteps(_)
        | Answer::GameLog(_)
        | Answer::BugReview(_)
        | Answer::LogExplanation(_)
        | Answer::ZoneHelp(_) => {}
        Answer::Search(plan) => search::land(state, &plan),
        Answer::Table(plan) => table::land(state, &plan),
        Answer::Deck(plan) => deck::land(state, &plan),
    }
}

/// The job is over with `sentence`.
fn end(state: &mut LobbyState, sentence: Phrase) {
    state.assist.core.ended(sentence);
    state.assist.since = None;
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::assistant::{Ask, LogAnswer, LogAsk, Task, Tier, TierOffer};

    fn pending() -> LobbyState {
        let mut state = LobbyState::new();
        state.assist.core.offer = Some(Offer {
            tasks: vec![Task::GameLog, Task::BugReview],
            provider: "Test".into(),
            tiers: vec![TierOffer {
                tier: Tier::Low,
                within_secs: 20,
            }],
            left: 10,
            daily: 10,
        });
        assert!(state.assist.send(Task::GameLog, Ask::GameLog(input())));
        state
    }

    fn input() -> LogAsk {
        LogAsk {
            prompt: "Why?".into(),
            lines: vec!["T1 · You passed.".into()],
        }
    }

    #[test]
    fn late_start_cannot_claim_a_new_draft() {
        let mut state = pending();
        let (send, recv) = mpsc::sync_channel(1);
        state.assist.io.asking = Some(Mutex::new(recv));
        state.assist.call_off(Task::GameLog);
        assert!(state.assist.send(Task::BugReview, Ask::BugReview(input())));
        assert!(
            send.send(Ok(Started::Job {
                job: [5; 16],
                within_secs: 20
            }))
            .is_ok()
        );
        ask(&mut state, &Handle::unavailable_for_test());
        assert_eq!(state.assist.dropping, [[5; 16]]);
        assert_eq!(state.assist.core.job.as_ref().unwrap().stage, Stage::Asking);
        assert!(state.assist.core.running(Task::BugReview));
    }

    #[test]
    fn only_a_refusal_before_the_run_is_kept_for_its_task() {
        for (reason, refused) in [
            (core::Declined::NotOffered, Some(Task::GameLog)),
            (core::Declined::Busy, None),
        ] {
            let mut state = pending();
            let (send, recv) = mpsc::sync_channel(1);
            state.assist.io.asking = Some(Mutex::new(recv));
            assert!(send.send(Ok(Started::Declined(reason))).is_ok());
            ask(&mut state, &Handle::unavailable_for_test());
            assert!(state.assist.core.job.is_none());
            assert_eq!(state.assist.refused, refused);
            assert!(state.assist.send(Task::BugReview, Ask::BugReview(input())));
            assert_eq!(state.assist.refused, None, "a new ask starts clean");
        }
    }

    #[test]
    fn a_review_cannot_answer_a_question_or_deliver_active_content() {
        let answer = |text: &str| LogAnswer {
            explanation: text.to_owned(),
            misunderstanding: false,
        };
        for reply in [
            Answer::BugReview(answer("not for this question")),
            Answer::GameLog(answer("https://example.invalid")),
            Answer::GameLog(answer("reverse\u{202e}text")),
        ] {
            let mut s = pending();
            s.assist.core.started([1; 16], 20);
            finish(&mut s, [1; 16], reply, 9);
            assert!(s.assist.finding.is_none());
            assert_eq!(
                s.assist.core.said(Task::GameLog),
                Some(Phrase::AssistUnreadable)
            );
        }
        let mut s = pending();
        s.assist.core.started([1; 16], 20);
        finish(&mut s, [2; 16], Answer::GameLog(answer("other")), 9);
        assert!(s.assist.finding.is_none());
        finish(&mut s, [1; 16], Answer::GameLog(answer("observed")), 9);
        let (task, checked) = s.assist.finding.unwrap();
        assert_eq!(task, Task::GameLog);
        assert_eq!(checked.explanation, "observed");
    }
}
