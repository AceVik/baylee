//! Read-only questions and optional bug reviews share the account worker.
//! The provider receives only a bounded window of the seat's rendered log.
mod cards;
mod conversation;
pub(crate) mod dialog;
mod excerpt;
use crate::{LogCitations, LogMarkKind};
use excerpt::Excerpt;

use crate::{
    Duel, DuelPhase,
    lobby::{LobbyState, assistant::Assist},
};
use baylee_client_core::{
    assistant::{Ask, LogAnswer, LogAsk, Task},
    bugreport::{self, SeatLog},
    gamelog::Wording,
    i18n::{Lang, Phrase},
};
use bevy::prelude::*;

/// Exclude the subtree from development UI dumps, including rich text children.
#[derive(Component)]
pub(crate) struct PrivateText;

pub(crate) fn install(app: &mut App) {
    app.init_resource::<Questions>()
        .init_resource::<Review>()
        .add_systems(Update, sync);
    dialog::install(app);
    cards::install(app);
}

#[derive(Debug, PartialEq, Eq)]
enum CitationAction {
    Clear,
    Jump(usize),
}

/// What a refused structured question is asked as next.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Fallback {
    /// Structured, with the printings it names.
    #[default]
    Linked,
    /// Structured, without links: one was not in Central's catalog.
    Unlinked,
    /// The plain game-log question.
    Plain,
}

#[derive(Resource, Default)]
pub(crate) struct Questions {
    open: bool,
    prompt: String,
    via: String,
    hold: Option<Phrase>,
    progress: Option<(u16, u16)>,
    answer: Option<String>,
    thread: conversation::Thread,
    error: Option<Phrase>,
    turn: Option<u32>,
    latest: u32,
    requested: bool,
    cancel: bool,
    turns: u32,
    more: Option<u32>,
    cards: Vec<cards::Card>,
    selected: Vec<usize>,
    answer_cards: Vec<usize>,
    evidence: Vec<(usize, usize, LogMarkKind)>,
    evidence_text: Vec<String>,
    excerpt: Option<Excerpt>,
    // How far Central's refusals have taken this sheet, until it closes
    // (`Questions::refused`).
    fallback: Fallback,
    // Keep the older task's preview identical to what is sent, even if a
    // new event arrives between the preview and the press.
    legacy: Option<(usize, u32, Vec<String>)>,
    preview: Option<usize>,
    // Visible totals for the chosen end turn. Never part of the wire request.
    impact: baylee_client_core::gamelog::Impact,
    copied: Option<Phrase>,
    citation: Option<CitationAction>,
}
impl Questions {
    fn send(&mut self) {
        if self.hold.is_none()
            && self.progress.is_none()
            && self.open
            && !self.sending().trim().is_empty()
        {
            self.requested = true;
            // An answer still belongs to this turn if play advances while we wait.
            self.turn.get_or_insert(self.latest);
            self.error = None;
            self.progress = Some((0, 0));
        }
    }
    fn close(&mut self) {
        *self = Self {
            cancel: true,
            ..Default::default()
        };
    }
}

#[derive(Resource, Default)]
pub(crate) struct Review {
    via: Option<String>,
    id: u64,
    request: Option<LogAsk>,
    waiting: bool,
    cancel: bool,
    outcome: Option<Result<LogAnswer, ()>>,
}
impl Review {
    pub(crate) fn available(&self) -> bool {
        self.via.is_some() && !self.waiting
    }
    pub(crate) fn via(&self) -> &str {
        self.via.as_deref().unwrap_or_default()
    }
    pub(crate) fn start(&mut self, text: String, log: Option<&SeatLog>) -> u64 {
        let ready = self.available();
        self.cancel |= self.waiting;
        self.id = self.id.wrapping_add(1);
        self.outcome = (!ready).then_some(Err(()));
        self.waiting = ready;
        self.request = ready.then(|| LogAsk {
            prompt: single(&text),
            lines: log.map_or_else(Vec::new, |l| {
                window(l.lines.iter().rev().map(|r| (r.turn, r.text.clone())))
            }),
        });
        self.id
    }
    pub(crate) fn result(&self, id: u64) -> Option<Result<(&str, bool), ()>> {
        if id != self.id {
            return Some(Err(()));
        }
        self.outcome.as_ref().map(|answer| match answer {
            Ok(a) => Ok((a.explanation.as_str(), a.misunderstanding)),
            Err(()) => Err(()),
        })
    }
    pub(crate) fn cancel(&mut self, id: u64) {
        if self.id == id {
            self.cancel |= self.waiting;
            self.waiting = false;
            self.outcome = None;
            self.request = None;
        }
    }
}

/// One line as Central's `one_line` accepts it: whitespace runs folded to a
/// space, and any other control character (a pasted bell or escape) dropped
/// rather than letting the whole ask be refused.
fn single(text: &str) -> String {
    text.split_whitespace()
        .map(|word| word.chars().filter(|c| !c.is_control()).collect::<String>())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn bounded_text(mut line: String) -> String {
    if let Some((at, _)) = line.char_indices().nth(399)
        && line[at..].chars().nth(1).is_some()
    {
        line.truncate(at);
        line.push('…');
    }
    line
}

const MAX_LOG_LINES: usize = 100;
const MAX_LOG_CHARS: usize = 12_000;

/// Newest first in, chronological out. Bound work before formatting a long game.
fn window(rows: impl Iterator<Item = (u32, String)>) -> Vec<String> {
    let mut budget = MAX_LOG_CHARS;
    let mut lines = Vec::new();
    for (turn, row) in rows.take(MAX_LOG_LINES) {
        let line = bounded_text(format!("T{turn} · {}", single(&row)));
        let size = line.chars().count();
        if size > budget {
            break;
        }
        budget -= size;
        lines.push(line);
    }
    lines.reverse();
    lines
}

fn anonymous(duel: &Duel) -> Wording<'static> {
    Wording {
        lang: Lang::En,
        seat: duel.reader(),
        // No roster. The log writer uses seat numbers and "you".
        statics: None,
        texts: &crate::hud::logpanel::LogTexts(None),
    }
}

fn context(duel: &Duel, turn: Option<u32>) -> Vec<String> {
    let wording = anonymous(duel);
    window(
        duel.log
            .entries()
            .iter()
            .enumerate()
            .rev()
            .filter(|(_, e)| turn.is_none_or(|t| e.turn <= t))
            .filter_map(|(i, _)| {
                duel.log
                    .line(i, &wording)
                    .map(|l| (l.turn, l.plain(Lang::En)))
            }),
    )
}

/// Sends `ask`, unless it cannot go or holds a secret of this device.
pub(crate) fn transmit(
    assist: &mut Assist,
    ask: Ask,
    keys: &bugreport::Keyring,
) -> Result<(), Phrase> {
    let task = ask.task();
    if let Some(reason) = assist.core.hold(task) {
        return Err(reason);
    }
    if ask.check().is_err() || bugreport::seal(&ask, &keys.secrets()).is_err() {
        return Err(Phrase::AssistFailed);
    }
    assist.finding = None;
    assist.explanation = None;
    assist
        .send(task, ask)
        .then_some(())
        .ok_or(Phrase::AssistUnavailable)
}

fn receive(assist: &mut Assist, task: Task) -> Result<LogAnswer, Phrase> {
    if assist.finding.as_ref().is_some_and(|(t, _)| *t == task)
        && let Some((_, answer)) = assist.finding.take()
    {
        return Ok(answer);
    }
    Err(assist.core.said(task).unwrap_or(Phrase::AssistFailed))
}

#[derive(Default)]
pub(crate) struct Scope {
    session: Option<u64>,
    table: bool,
    book: Option<(String, Option<baylee_core::ids::PlayerId>, u32, usize)>,
}

#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct Sources<'w> {
    marks: Option<ResMut<'w, LogCitations>>,
    report: Option<Res<'w, crate::report::ReportDesk>>,
    settings: Option<Res<'w, crate::settings::ClientSettings>>,
    host: Option<Res<'w, crate::InstalledHost>>,
    prefs: Option<Res<'w, crate::prefs::Prefs>>,
    text: Option<Res<'w, crate::cardtext::TextGateway>>,
}
impl Sources<'_> {
    pub(crate) fn keys(&self, state: &LobbyState) -> Option<bugreport::Keyring> {
        Some(crate::report::keyring(
            Some(state),
            self.host.as_deref(),
            self.prefs.as_deref(),
            self.text.as_deref(),
            self.settings.as_deref()?,
        ))
    }
}

fn sync_review(review: &mut Review, state: &mut LobbyState, sources: &Sources, via: &str) {
    if review.waiting {
        if let Some(input) = review.request.take() {
            let valid = review.via() == via
                && sources.keys(state).is_some_and(|keys| {
                    transmit(&mut state.assist, Ask::BugReview(input), &keys).is_ok()
                });
            if !valid {
                review.outcome = Some(Err(()));
                review.waiting = false;
            }
        } else if !state.assist.core.running(Task::BugReview) {
            review.outcome = Some(receive(&mut state.assist, Task::BugReview).map_err(|_| ()));
            review.waiting = false;
        }
    }
    let available = state.assist.core.hold(Task::BugReview).is_none();
    if review.via.as_deref() != available.then_some(via) {
        review.via = available.then(|| via.to_owned());
    }
}

pub(crate) fn sync(
    mut state: ResMut<LobbyState>,
    phase: Res<State<DuelPhase>>,
    duel: Option<Res<Duel>>,
    mut q: ResMut<Questions>,
    mut review: ResMut<Review>,
    mut scope: Local<Scope>,
    mut sources: Sources,
) {
    let table = matches!(phase.get(), DuelPhase::Playing | DuelPhase::Finished);
    #[cfg(not(target_arch = "wasm32"))]
    let session = state
        .central_handle()
        .filter(crate::lobby::central::Handle::is_active)
        .map(|_| state.lobby.session_serial());
    // A browser has no Central session to ask (`lobby::central`).
    #[cfg(target_arch = "wasm32")]
    let session: Option<u64> = None;
    let state = state.bypass_change_detection();
    if scope.session != session || scope.table != table || scope.changed(duel.as_deref()) {
        scope.session = session;
        scope.table = table;
        scope.remember(duel.as_deref());
        if let Some(marks) = sources.marks.as_deref_mut() {
            marks.clear();
        }
        q.close();
        let id = review.id;
        review.cancel(id);
        review.id = review.id.wrapping_add(1);
        state.assist.finding = None;
        state.assist.explanation = None;
    }
    if q.citation.is_some()
        && let Some(marks) = sources.marks.as_deref_mut()
        && let Some(action) = q.citation.take()
    {
        match action {
            CitationAction::Clear => marks.clear(),
            CitationAction::Jump(index) => marks.jump(index),
        }
    }
    if q.cancel || (!table && q.open) {
        state.assist.call_off(Task::GameLog);
        state.assist.call_off(Task::LogExplanation);
        state.assist.explanation = None;
        *q = Questions::default();
    }
    if review.cancel {
        state.assist.call_off(Task::BugReview);
        review.cancel = false;
    }
    if !q.open && !review.waiting {
        state.assist.finding = None;
        if !sources
            .report
            .as_deref()
            .is_some_and(crate::report::ReportDesk::holds_keyboard)
        {
            if review.via.is_some() {
                review.via = None;
            }
            return;
        }
    }
    let lang = state.lobby.lang();
    let via = state.assist.via(lang).unwrap_or_default();
    sync_review(&mut review, state, &sources, &via);
    if !q.open {
        return;
    }
    let Some(duel) = duel.as_deref() else {
        q.close();
        return;
    };
    sync_question(q, state, &mut sources, duel, via);
}

fn sync_question(
    mut q: ResMut<Questions>,
    state: &mut LobbyState,
    sources: &mut Sources,
    duel: &Duel,
    via: String,
) {
    let latest = duel.log.entries().last().map_or(0, |e| e.turn);
    // A provider can temporarily withdraw its offer. Keep the last checked
    // reply and the draft visible, and let the task hold disable sending.
    let rich = if q.progress.is_some() || q.answer.is_some() {
        q.excerpt.is_some()
    } else {
        state.assist.core.offered(Task::LogExplanation) && q.fallback != Fallback::Plain
    };
    if q.excerpt.is_some() != rich {
        q.reset_context();
    }
    if rich && q.needs_excerpt(duel, latest) {
        q.refresh(duel, latest);
    } else if !rich
        && q.progress.is_none()
        && q.answer.is_none()
        && !q.requested
        && q.needs_legacy(duel, latest)
    {
        q.refresh_legacy(duel, latest);
    }
    let task = if rich {
        Task::LogExplanation
    } else {
        Task::GameLog
    };
    if q.requested {
        q.requested = false;
        let result = if q.via != via {
            Err(Phrase::AssistUnavailable)
        } else if let Some(keys) = sources.keys(state) {
            q.ask(duel)
                .and_then(|ask| transmit(&mut state.assist, ask, &keys))
        } else {
            Err(Phrase::AssistUnavailable)
        };
        if let Err(reason) = result {
            q.failed(reason);
            q.progress = None;
        }
    }
    let progress = state.assist.progress(task);
    if q.progress.is_some() && progress.is_none() {
        let refused = task == Task::LogExplanation
            && state
                .assist
                .refused
                .take_if(|refused| *refused == Task::LogExplanation)
                .is_some();
        // Asked again on the next pass, without links or as the plain question.
        if !(refused && q.refused())
            && let Err(reason) = q.land(&mut state.assist, sources.marks.as_deref_mut(), duel)
        {
            q.failed(reason);
        }
    }
    let hold = state
        .assist
        .off(task)
        .or_else(|| state.assist.core.hold(task))
        .or_else(|| duel.log.is_empty().then_some(Phrase::GameLogEmpty));
    if q.latest != latest
        || q.progress.is_some() != progress.is_some()
        || q.hold != hold
        || q.via != via
    {
        q.latest = latest;
        q.progress = progress;
        q.hold = hold;
        q.via = via;
    } else if q.progress != progress {
        // The waiting caption has its own update. Preserve the modal, its
        // scroll position and the Cancel button during a running request.
        q.bypass_change_detection().progress = progress;
    }
}

#[cfg(test)]
mod tests;
