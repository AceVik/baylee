//! The assistant in the client (`docs/client/assistant.md` §"The
//! assistant"): the player's words go to Baylee Central, which asks a model,
//! and the checked answer lands where the player reviews it, with one press
//! back to what was there before. Central does the work; the client sends
//! and shows (owner, 2.12.2026).
//!
//! Three places of the lobby ask: the deck builder's search ([`search`], a filter for
//! the box), the Create-table form ([`table`], its settings) and the import
//! dialog ([`deck`], a list or prose). They share one
//! [`Assistant`]: Central runs one job per account, so a second place waits
//! for the first. The calls run on the account worker ([`io`], native only).
//! Its controls are always drawn, and live only where Central offers the
//! assistant (owner, 3.12.2026): without a Central account, or at a Central
//! that does not offer it, they are drawn off and their tooltip says why
//! ([`Assist::off`]).

pub(crate) mod deck;
pub(crate) mod draw;
mod io;
pub(crate) mod public_file;
pub(crate) mod search;
pub(crate) mod table;

#[cfg(any(test, feature = "dev-control"))]
pub(crate) use io::finish;

use baylee_client_core::assistant::{Assistant, Task, Tier, TierOffer};
use baylee_client_core::deckbuilder::BuildField;
use bevy::prelude::{DetectChangesMut as _, IntoScheduleConfigs as _, ResMut, Update};

use super::LobbyState;
use super::press::Cx;
use crate::buildui::Nav;
use crate::softkeys::SoftKeyboard;
use baylee_client_core::i18n::{Lang, Phrase};

/// The assistant's state in the lobby.
#[derive(Default)]
pub(crate) struct Assist {
    /// Validated plain text for one open log question or report review.
    pub(crate) finding: Option<(Task, baylee_client_core::assistant::LogAnswer)>,
    /// Validated against the exact excerpt, never interpreted as an action.
    pub(crate) explanation: Option<baylee_client_core::assistant::Explanation>,
    /// The task whose last ask Central refused before running it
    /// (`Declined::NotOffered`), for a place that can ask another way.
    pub(crate) refused: Option<Task>,
    /// The zone dialog's ask at the table.
    pub(crate) zone: crate::zone_assistant::Slot,
    /// What Central offers, the one job and the sentence it left.
    pub(crate) core: Assistant,
    /// The deck builder's search.
    pub(crate) search: search::Surface,
    /// The Create-table form.
    pub(crate) table: table::Surface,
    /// The import dialog.
    pub(crate) deck: deck::Surface,
    /// The provider the privacy sentence was said for on this device
    /// (`ClientSettings::assistant_told`), mirrored by [`io`].
    pub(crate) told: String,
    /// Jobs called off whose cancel has not gone to Central yet.
    pub(crate) dropping: Vec<[u8; 16]>,
    /// Seconds on the app's clock when the running job was started, for the
    /// progress line between Central's answers.
    pub(crate) since: Option<f64>,
    /// The app's clock as the last frame read it.
    pub(crate) now: f64,
    /// A question just left, and its answer comes where a phone's keyboard is.
    pub(crate) asks: bool,
    io: io::Io,
}

impl Assist {
    /// Why `task`'s controls are drawn off, the sentence their tooltip
    /// shows; `None` while Central offers it. Without a Central session the
    /// player is asked to sign in; with one, Central does not offer it now
    /// (not set up, switched off, or its answer has not come yet).
    pub(crate) fn off(&self, task: Task) -> Option<Phrase> {
        if self.core.offered(task) {
            return None;
        }
        Some(if !crate::lobby::central::here() {
            Phrase::WebDesktopOnly
        } else if self.signed_in() {
            Phrase::AssistNotOffered
        } else {
            Phrase::AssistNeedsCentral
        })
    }

    /// Whether a Central session stands behind the offer.
    fn signed_in(&self) -> bool {
        self.io.signed_in()
    }

    /// The tiers offered, quickest first.
    pub(crate) fn tiers(&self) -> &[TierOffer] {
        self.core.offer.as_ref().map_or(&[], |offer| &offer.tiers)
    }

    /// "via `DeepSeek` · 27 of 30 today".
    pub(crate) fn via(&self, lang: Lang) -> Option<String> {
        let offer = self.core.offer.as_ref()?;
        let (left, daily) = self.core.left()?;
        Some(Phrase::AssistVia.fill(
            lang,
            &[&offer.provider, &left.to_string(), &daily.to_string()],
        ))
    }

    /// The privacy sentence, while this device has not been told it for
    /// the provider Central names now.
    pub(crate) fn privacy(&self, lang: Lang) -> Option<String> {
        let provider = &self.core.offer.as_ref()?.provider;
        (!provider.is_empty() && *provider != self.told)
            .then(|| Phrase::AssistPrivacy.fill(lang, &[provider]))
    }

    /// The privacy sentence as a tooltip, once it has been said.
    pub(crate) fn privacy_tip(&self, lang: Lang) -> Option<String> {
        let provider = &self.core.offer.as_ref()?.provider;
        (!provider.is_empty()).then(|| Phrase::AssistPrivacy.fill(lang, &[provider]))
    }

    /// The running job's progress: seconds so far and the tier's limit.
    pub(crate) fn progress(&self, task: Task) -> Option<(u16, u16)> {
        use baylee_client_core::assistant::Stage;
        let job = self.core.job.as_ref().filter(|job| job.task == task)?;
        let local = self.since.map_or(0.0, |since| (self.now - since).max(0.0));
        let local = u16::try_from(local as u64).unwrap_or(u16::MAX);
        match job.stage {
            Stage::Asking => Some((0, self.limit())),
            Stage::Running {
                within_secs, secs, ..
            } => Some((secs.max(local).min(within_secs), within_secs)),
        }
    }

    /// The chosen tier's time limit, before Central has said it.
    fn limit(&self) -> u16 {
        let tier = self.core.tier();
        self.tiers()
            .iter()
            .find(|offered| Some(offered.tier) == tier)
            .map_or(0, |offered| offered.within_secs)
    }

    /// Sends `ask` for `task` at the chosen tier: the worker takes it on the
    /// next frame. `false`, and nothing sent, when it cannot go now; the
    /// reason is then said in the place that asked.
    pub(crate) fn send(&mut self, task: Task, ask: baylee_client_core::assistant::Ask) -> bool {
        // Enter again while its own job runs: nothing to say, nothing sent.
        if self.core.running(task) {
            return false;
        }
        if let Some(hold) = self.core.hold(task) {
            self.core.said = Some((task, hold));
            return false;
        }
        if !self.core.ask(task, ask) {
            return false;
        }
        self.refused = None;
        if let Some(provider) = self.core.offer.as_ref().map(|offer| offer.provider.clone()) {
            self.told = provider;
        }
        self.since = Some(self.now);
        self.asks = true;
        true
    }

    /// Calls the running job off, if `task` has one: no sentence, the words
    /// stay where they were, and Central is told on the next frame.
    pub(crate) fn call_off(&mut self, task: Task) {
        if self.core.running(task) {
            self.io.discard_start();
            if let Some(job) = self.core.cancel() {
                self.dropping.push(job);
            }
            self.since = None;
        }
    }

    /// Everything goes: a sign-out, another account.
    fn forget(&mut self) {
        if let Some(job) = self.core.cancel() {
            self.dropping.push(job);
        }
        let dropping = std::mem::take(&mut self.dropping);
        let told = std::mem::take(&mut self.told);
        *self = Self {
            told,
            dropping,
            ..Self::default()
        };
    }
}

/// What of the assistant the lobby draws, short of what is offered: when it
/// moves between two frames, the lobby is drawn again.
#[derive(PartialEq)]
struct Seen {
    file: public_file::Status,
    job: Option<(Task, bool)>,
    progress: [Option<(u16, u16)>; 5],
    said: Option<(Task, Phrase)>,
    search: (bool, Option<f64>),
    table: (baylee_client_core::assistant::FilledSet, Option<f64>),
}

impl Seen {
    fn of(assist: &Assist) -> Self {
        Self {
            file: assist.deck.file.status(),
            job: assist.core.job.as_ref().map(|job| {
                (
                    job.task,
                    matches!(job.stage, baylee_client_core::assistant::Stage::Asking),
                )
            }),
            progress: [
                assist.progress(Task::Search),
                assist.progress(Task::Table),
                assist.progress(Task::Deck),
                assist.progress(Task::Room),
                assist.progress(Task::RoomSteps),
            ],
            said: assist.core.said,
            search: (
                assist.search.open,
                assist.search.landed.as_ref().and(assist.search.landed_at),
            ),
            table: (
                assist.table.marks,
                assist.table.landed.as_ref().and(assist.table.landed_at),
            ),
        }
    }
}

pub(super) fn install(app: &mut bevy::prelude::App) {
    crate::log_assistant::install(app);
    crate::zone_assistant::install(app);
    io::install(app);
    app.add_systems(Update, uncover.after(super::clicks));
}

/// Puts a phone's keyboard away when a question leaves, so that its answer can be
/// read. The chat, where one writes on, keeps it.
fn uncover(mut state: ResMut<LobbyState>, soft: Option<ResMut<SoftKeyboard>>) {
    if std::mem::take(&mut state.bypass_change_detection().assist.asks)
        && let Some(mut soft) = soft
    {
        soft.uncover();
    }
}

/// A control of the assistant's, over the builder's search or in the
/// Create-table form.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Action {
    /// Fetch only the public text export, never start a model request.
    // PLATFORM(browser): the page's policy lets it ask no deck site.
    #[cfg_attr(target_arch = "wasm32", expect(dead_code))]
    LoadFile,
    /// The wand beside the search (and `Ctrl/Cmd+J`): the popover up, or
    /// away.
    Toggle,
    /// Prepare a role search for review. Only Send starts a job.
    Advise(baylee_client_core::deckbuilder::advisor::Goal),
    /// The popover's close mark and a tap beside it: away, unless a job
    /// runs.
    Close,
    /// The caret into the search popover's prompt.
    FocusPrompt,
    /// "Create filter", or the form's send mark.
    Send(Task),
    /// "Cancel": the running job is called off; the words stay.
    Cancel(Task),
    /// "Undo": what was there before the answer.
    Undo(Task),
    /// Ask at this tier from now on.
    Tier(Tier),
    /// Nothing: carried by the popover's panel, so a tap inside it is not
    /// also a tap on the veil behind it.
    Nothing,
}

/// What a press on one of the assistant's controls does.
pub(super) fn press(action: Action, cx: Cx<'_, '_, '_, '_, '_>) {
    let state = cx.state;
    match action {
        Action::LoadFile => public_file::start(state),
        Action::Toggle => {
            search::toggle(state);
            if state.assist.search.open {
                crate::buildui::move_nav(state, Nav::Field);
            }
        }
        Action::Advise(goal) => {
            if search::prepare(state, goal) {
                crate::buildui::move_nav(state, Nav::Field);
            }
        }
        Action::Close => search::close(state),
        Action::FocusPrompt => {
            state.lobby.builder_mut().focus_on(BuildField::Assist);
            crate::buildui::move_nav(state, Nav::Field);
        }
        Action::Send(Task::Search) => search::send(state),
        Action::Send(Task::Table) => table::send(state),
        Action::Send(Task::Deck) => deck::send(state),
        Action::Cancel(Task::Search) => search::cancel(state),
        Action::Cancel(Task::Table) => table::cancel(state),
        Action::Cancel(Task::Deck) => deck::cancel(state),
        Action::Undo(Task::Search) => search::undo(state),
        Action::Undo(Task::Table) => table::undo(state),
        Action::Tier(tier) => state.assist.core.tier = Some(tier),
        Action::Undo(Task::Deck) => state.lobby.builder_mut().import_undo_assistant(),
        Action::Send(_) | Action::Cancel(_) | Action::Undo(_) | Action::Nothing => {}
    }
}

/// `Esc`, before anything under it: a running job is called off first;
/// then the search's popover closes. Whether it took the key.
pub(super) fn escape(state: &mut LobbyState) -> bool {
    if super::room::presets::here(state) && state.chair_sheet.is_none() && !state.lists_sheet {
        if super::room::presets::pending(state) {
            super::room::presets::interrupt(state);
        } else if state.room_steps.running() {
            super::room::assist::stop(state);
        } else {
            super::room::presets::close(state);
        }
        return true;
    }
    let building = matches!(state.lobby.screen(), super::Screen::Build);
    if building && state.assist.search.open {
        if state.assist.core.running(Task::Search) {
            search::cancel(state);
        } else {
            search::close(state);
        }
        return true;
    }
    if table::here(state) && state.assist.core.running(Task::Table) {
        table::cancel(state);
        return true;
    }
    false
}

#[cfg(test)]
mod tests;
