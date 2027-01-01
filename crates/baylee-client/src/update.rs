//! The updater's face (#326): the notice, the table menu's line, and the
//! two per-device switches on the settings screen.
//!
//! What it shows is [`UpdateNotice`], and only [`native`] fills it: a
//! desktop build checks GitHub on a thread of its own
//! (`baylee_update::service`) and installs a staged update after the window
//! has closed. An Android build ([`phone`]) checks the same way and links to
//! the download page. A browser or an iOS build compiles no updater at all,
//! never gets the resource, and so draws none of this
//! (`docs/client/update.md` §"Updating").
//!
//! The notice is quiet on purpose: one small card in the lobby's corner,
//! which the player can hide for the session, and one line in the table's
//! menu. The card names the version and the step it is at (download,
//! verify, unpack, ready), fills a slim bar while the update downloads (so
//! many of so many MB, the rate, the time left, a small graph of the last
//! seconds' speed), lets the player pause, resume or cancel it, says when it
//! verifies and unpacks it, and offers the restart once it is ready
//! ([`card`]). What's new and the technical details fold out under it, and
//! a failure can be copied as a few lines for a report. Nothing interrupts
//! a game, and nothing is installed while one is open: the swap happens when
//! the program has ended.

// A browser or phone build adds no updater, and so none of the systems here.
#![cfg_attr(
    any(target_arch = "wasm32", target_os = "android", target_os = "ios"),
    allow(dead_code)
)]

mod card;
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
pub mod native;
#[cfg(any(
    target_os = "android",
    all(test, not(target_arch = "wasm32"), not(target_os = "ios"))
))]
pub mod phone;
mod settings;
mod words;

pub(crate) use card::UpdateToast;
#[cfg(test)]
pub(crate) use card::menu_line;
pub(crate) use card::metrics as overlay_metrics;
pub(crate) use settings::controls;

use baylee_client_core::i18n::{Lang, Phrase};
use bevy::picking::events::{PointerClick, PointerScroll};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// What this device lets the updater do. Kept in `update.json` beside the
/// settings, per device like the music, because it has to hold before
/// anybody signs in. All on unless the player said otherwise.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct UpdatePrefs {
    /// Ask GitHub at start, every hour, and whenever a gateway names a newer
    /// version. Off: no request at all.
    pub check: bool,
    /// Download, verify and install a newer release by itself.
    pub install: bool,
    /// Share a large download between several connections where the
    /// server allows it. Off: one connection.
    pub parallel: bool,
}

impl Default for UpdatePrefs {
    fn default() -> Self {
        Self {
            check: true,
            install: true,
            parallel: true,
        }
    }
}

const PREFS_FILE: &str = "update.json";

impl UpdatePrefs {
    /// This device's choice, or both on. Reads nothing in a process that
    /// never opened the settings store (every test).
    #[must_use]
    pub fn load() -> Self {
        crate::settings::store::read_named(PREFS_FILE)
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    /// Writes it back. Best effort, as every setting is.
    pub fn save(&self) {
        if let Ok(text) = serde_json::to_string_pretty(self) {
            crate::settings::store::write_named(PREFS_FILE, &text);
        }
    }
}

/// Why an update is a link and not an install, as the notice words it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// The player switched installing off.
    Off,
    /// A development build.
    DevBuild,
    /// The folder cannot be written.
    Folder,
    /// macOS runs the app from a read-only copy.
    MoveApp,
    /// The signature or checksum did not verify.
    NotVerified,
    /// The player cancelled its download.
    Cancelled,
    /// Android: the player installs it, from the download page.
    Phone,
    /// Anything else.
    Other,
}

impl Why {
    fn phrase(self) -> Phrase {
        match self {
            Self::Off => Phrase::UpdateWhyOff,
            Self::DevBuild => Phrase::UpdateWhyDev,
            Self::Folder => Phrase::UpdateWhyFolder,
            Self::MoveApp => Phrase::UpdateWhyMoveApp,
            Self::NotVerified => Phrase::UpdateWhyNotVerified,
            Self::Cancelled => Phrase::UpdateWhyCancelled,
            Self::Phone => Phrase::UpdateWhyPhone,
            Self::Other => Phrase::UpdateWhyOther,
        }
    }
}

/// What kind of trouble stopped a download, for the hint under it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Fault {
    /// The line: offline, timed out, stalled, a dropped connection.
    Network,
    /// The server answered with an error (a 5xx, a refusal).
    Server,
    /// The volume is full: bytes needed and free.
    Disk {
        /// Bytes needed free.
        need: u64,
        /// Bytes free.
        free: u64,
    },
    /// Anything else.
    #[default]
    Other,
}

impl Fault {
    /// The kind of trouble a download's reason (a few words from the
    /// updater: `timed out`, `HTTP 503 (tried 6 times)`) names.
    #[must_use]
    pub fn of_reason(reason: &str) -> Self {
        let lower = reason.to_ascii_lowercase();
        let any = |words: &[&str]| words.iter().any(|w| lower.contains(w));
        if any(&["http 5", "http 429", "http 408", "http 425", "server"]) {
            Self::Server
        } else if any(&[
            "timed out",
            "stalled",
            "connection",
            "host not found",
            "network",
            "tls",
            "reset",
            "closed early",
            "unreachable",
        ]) {
            Self::Network
        } else {
            Self::Other
        }
    }
}

/// Where a move can copy the app to (macOS).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveTo {
    /// `~/Applications`: always this user's, no password asked.
    Home,
    /// `/Applications`, offered only where this user may write it.
    System,
}

impl MoveTo {
    fn phrase(self) -> Phrase {
        match self {
            Self::Home => Phrase::UpdateMoveHome,
            Self::System => Phrase::UpdateMoveSystem,
        }
    }
}

/// Where the app runs, as far as updating cares, and what moving it can
/// do. Only `native` fills it, and only on macOS offers a move; elsewhere
/// it stays empty and draws nothing.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct UpdatePlace {
    /// Installing is off because this user may not write the installation's
    /// folder: the folder, and what the system answered.
    pub read_only: Option<(String, String)>,
    /// macOS runs the app from a read-only copy (App Translocation).
    pub translocated: bool,
    /// Where a move can go, in the order offered; empty, no move.
    pub moves: Vec<MoveTo>,
    /// A move or a trashing that failed, worded for the player.
    pub failed: Option<String>,
    /// The first start after a move: where it runs now, and the old copy,
    /// offered to the Trash until the player decides.
    pub moved: Option<(String, String)>,
}

impl UpdatePlace {
    /// Whether the settings screen has anything to say about the place.
    fn worth_saying(&self) -> bool {
        self.read_only.is_some()
            || self.translocated
            || !self.moves.is_empty()
            || self.failed.is_some()
    }
}

/// What the notice says, if anything.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shown {
    /// Newer, and being downloaded, verified or unpacked: it installs
    /// itself once it is ready. How far the download is lives beside it, in
    /// [`UpdateNotice::progress`].
    Fetching {
        /// Its version.
        version: String,
        /// Its release page.
        page: String,
        /// Which part of the work.
        stage: Fetch,
    },
    /// Staged and verified; it installs on quit.
    Ready {
        /// Its version.
        version: String,
        /// Its release page.
        page: String,
    },
    /// The download (or the unpacking) failed; the next check tries again.
    Failed {
        /// Its version.
        version: String,
        /// Its release page.
        page: String,
        /// What went wrong, as the system said it.
        reason: String,
        /// What kind of trouble it was, for the hint.
        fault: Fault,
    },
    /// Newer, and only a link.
    Available {
        /// Its version.
        version: String,
        /// Its release page.
        page: String,
        /// Why.
        why: Why,
    },
    /// This start is the first after an update.
    Updated {
        /// The version now running.
        version: String,
        /// Its release page, when known.
        page: Option<String>,
    },
}

/// Which part of fetching an update is under way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fetch {
    /// The archive is arriving.
    Downloading,
    /// The player paused the download; what arrived is kept.
    Paused,
    /// Its checksum and signature are being checked.
    Verifying,
    /// It is being unpacked beside the installation.
    Unpacking,
}

impl Fetch {
    /// Its place in the step indicator: download, verify, unpack, ready.
    #[must_use]
    pub fn step(self) -> Step {
        match self {
            Self::Downloading | Self::Paused => Step::Download,
            Self::Verifying => Step::Verify,
            Self::Unpacking => Step::Unpack,
        }
    }
}

/// The steps an update goes through, as the card's indicator shows them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Step {
    /// The archive arrives.
    Download,
    /// Its signature and checksum are checked.
    Verify,
    /// It is unpacked beside the installation.
    Unpack,
    /// It installs when the client quits.
    Ready,
}

impl Step {
    /// Every step, in order.
    pub const ALL: [Self; 4] = [Self::Download, Self::Verify, Self::Unpack, Self::Ready];

    fn phrase(self) -> Phrase {
        match self {
            Self::Download => Phrase::UpdateStepDownload,
            Self::Verify => Phrase::UpdateStepVerify,
            Self::Unpack => Phrase::UpdateStepUnpack,
            Self::Ready => Phrase::UpdateStepReady,
        }
    }
}

/// How far a download is: the face's copy of the updater's reading (a
/// browser or phone build has no updater crate to take it from). Whole
/// numbers, so a reading that changes nothing drawn compares equal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    /// Bytes received.
    pub received: u64,
    /// Bytes in all.
    pub total: u64,
    /// Bytes a second, smoothed; `None` until the updater can say.
    pub rate: Option<u64>,
    /// Seconds left at that rate.
    pub left: Option<u64>,
    /// Bytes a second over the whole attempt, once settled.
    pub average: Option<u64>,
    /// The highest smoothed rate so far, once settled.
    pub peak: Option<u64>,
    /// Milliseconds since this attempt began.
    pub elapsed_ms: u64,
    /// Connections sharing the download now.
    pub streams: u8,
    /// Bytes that were on disk from an earlier attempt.
    pub reused: u64,
    /// Connections tried again in this attempt.
    pub retries: u32,
}

/// The last few seconds of a download's speed, one sample every
/// [`Speeds::SAMPLE`] at most, for the card's small graph: the face's copy
/// of the updater's `progress::History`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Speeds {
    samples: std::collections::VecDeque<u64>,
    /// The reading time of the last sample, in milliseconds.
    sampled: Option<u64>,
}

impl Speeds {
    /// How many samples it keeps: about sixteen seconds.
    pub const LEN: usize = 32;
    /// The least time between two samples, in milliseconds.
    pub const SAMPLE: u64 = 500;

    /// Takes `reading`'s rate when a sample is due. A reading from a new
    /// attempt (earlier than the last sample) starts it again.
    pub fn record(&mut self, reading: &Progress) {
        if self.sampled.is_some_and(|at| reading.elapsed_ms < at) {
            *self = Self::default();
        }
        let Some(rate) = reading.rate else {
            return;
        };
        if self
            .sampled
            .is_some_and(|at| reading.elapsed_ms.saturating_sub(at) < Self::SAMPLE)
        {
            return;
        }
        self.sampled = Some(reading.elapsed_ms);
        if self.samples.len() == Self::LEN {
            self.samples.pop_front();
        }
        self.samples.push_back(rate);
    }

    /// The samples, oldest first.
    pub fn iter(&self) -> impl Iterator<Item = u64> + '_ {
        self.samples.iter().copied()
    }

    /// How many there are.
    #[must_use]
    pub fn len(&self) -> usize {
        self.samples.len()
    }

    /// Whether there are none.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }

    /// The bars of the graph, oldest first, each 0 to 1000 of the tallest
    /// (at least one, so a still line draws a floor), padded at the front
    /// to [`Self::LEN`].
    #[must_use]
    pub fn bars(&self) -> Vec<u16> {
        let top = self.iter().max().unwrap_or(0).max(1);
        let mut bars = vec![0u16; Self::LEN - self.samples.len()];
        bars.extend(self.iter().map(|rate| {
            let share = rate.saturating_mul(1000) / top;
            u16::try_from(share.clamp(1, 1000)).unwrap_or(1000)
        }));
        bars
    }
}

/// What a check found about a newer release before downloading it: the
/// face's copy of the updater's `release::Details`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Offered {
    /// Its version.
    pub version: String,
    /// Its release notes (Markdown), trimmed by the updater.
    pub notes: Option<String>,
    /// When it was published (RFC 3339).
    pub published: Option<String>,
    /// The archive's size, when there is one for this build.
    pub size: Option<u64>,
    /// The archive's name.
    pub asset: Option<String>,
    /// This build's target triple.
    pub target: String,
}

/// A connection the updater is about to try again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Retrying {
    /// The attempt that comes next, from 2.
    pub attempt: u32,
    /// Attempts in all.
    pub of: u32,
    /// Whole seconds until then.
    pub wait_secs: u64,
    /// What went wrong, in a few words.
    pub why: String,
    /// Bytes that had arrived when it was said: a reading past them means
    /// the line is back.
    pub at: u64,
}

/// Which parts of the card are folded out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Folds {
    /// The release notes.
    pub notes: bool,
    /// The technical details.
    pub details: bool,
}

impl Shown {
    /// The notice in one line, a waiting game apart
    /// ([`UpdateNotice::headline`]).
    #[must_use]
    fn headline(&self, lang: Lang) -> String {
        match self {
            Self::Fetching { version, stage, .. } => match stage {
                Fetch::Downloading => Phrase::UpdateDownloadingLine,
                Fetch::Paused => Phrase::UpdatePausedLine,
                Fetch::Verifying => Phrase::UpdateVerifyingLine,
                Fetch::Unpacking => Phrase::UpdateUnpackingLine,
            }
            .fill(lang, &[version]),
            Self::Ready { version, .. } => Phrase::UpdateReady.fill(lang, &[version]),
            Self::Failed { version, .. } => Phrase::UpdateFailedLine.fill(lang, &[version]),
            Self::Available { version, .. } => Phrase::UpdateAvailable.fill(lang, &[version]),
            Self::Updated { version, .. } => Phrase::UpdatedTo.fill(lang, &[version]),
        }
    }

    /// The line under it, when there is a reason to give.
    #[must_use]
    pub fn reason(&self, lang: Lang) -> Option<&'static str> {
        match self {
            Self::Available { why, .. } => Some(why.phrase().text(lang)),
            _ => None,
        }
    }

    /// The release page, where the notice links to.
    #[must_use]
    pub fn page(&self) -> Option<&str> {
        match self {
            Self::Fetching { page, .. }
            | Self::Ready { page, .. }
            | Self::Failed { page, .. }
            | Self::Available { page, .. } => Some(page),
            Self::Updated { page, .. } => page.as_deref(),
        }
    }

    /// The version it is about.
    #[must_use]
    pub fn version(&self) -> &str {
        match self {
            Self::Fetching { version, .. }
            | Self::Ready { version, .. }
            | Self::Failed { version, .. }
            | Self::Available { version, .. }
            | Self::Updated { version, .. } => version,
        }
    }
}

/// The result of a check the player asked for, for the settings screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asked {
    /// Still running.
    Checking,
    /// Nothing newer.
    UpToDate,
    /// It found an update (the notice says which).
    Found,
    /// It could not ask.
    Failed,
}

/// Everything the updater's face shows. Inserted only on a desktop build.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)] // independent facts the face shows
pub struct UpdateNotice {
    /// The last verified staging index is over 30 days old or undated.
    pub old_staging_index: bool,
    /// The notice, if there is one.
    pub shown: Option<Shown>,
    /// Hidden by the player for this session.
    pub hidden: bool,
    /// The last check the player asked for.
    pub asked: Option<Asked>,
    /// The download's last reading while [`Shown::Fetching`] stands: kept
    /// apart from [`Self::shown`], so a reading redraws the bar and the line
    /// under it and never the card or the table's menu.
    pub progress: Option<Progress>,
    /// The speed's last seconds, for the card's graph.
    pub speeds: Speeds,
    /// A connection about to be tried again, until the bytes move on.
    pub retry: Option<Retrying>,
    /// The download's last reading once it is over: what the details say
    /// about how it went.
    pub last: Option<Progress>,
    /// What the last check said about the newer release.
    pub offered: Option<Offered>,
    /// The release that is awaited: a gateway named it, or it is published
    /// without this platform's package.
    pub expecting: Option<String>,
    /// Whether an update installs itself here: the player lets it, and this
    /// installation can be replaced. Only then is one promised.
    pub installs: bool,
    /// The ready update waits: this player still has a seat at a networked
    /// game that the new version might not be let into.
    pub waits: bool,
    /// When the last check ended.
    pub checked: Option<web_time::SystemTime>,
    /// The version running now.
    pub current: String,
    /// The card's folded-out parts.
    pub folds: Folds,
    /// The failure's details were put on the clipboard.
    pub copied: bool,
}

impl UpdateNotice {
    /// Whether bytes of an update are arriving, or would if nothing held them
    /// back.
    #[must_use]
    pub fn downloads(&self) -> bool {
        matches!(
            &self.shown,
            Some(Shown::Fetching {
                stage: Fetch::Downloading,
                ..
            })
        )
    }

    fn clear_transfer(&mut self) {
        self.progress = None;
        self.last = None;
        self.retry = None;
        self.speeds = Speeds::default();
        self.folds = Folds::default();
        self.copied = false;
    }

    fn displayed_progress(&self) -> Option<Progress> {
        let mut reading = self.progress.filter(|p| p.total > 0)?;
        if self.retry.is_some() {
            reading.rate = None;
            reading.left = None;
        }
        Some(reading)
    }

    /// The worker checks the release again on Resume or Check now.
    /// Keep a paused offset, but never show an old speed while waiting.
    fn begin_check(&mut self) -> bool {
        if matches!(
            self.shown,
            Some(Shown::Fetching { .. } | Shown::Failed { .. } | Shown::Available { .. })
        ) {
            self.hidden = false;
        }
        if self.asked == Some(Asked::Checking)
            || matches!(
                self.shown,
                Some(Shown::Fetching {
                    stage: Fetch::Downloading | Fetch::Verifying | Fetch::Unpacking,
                    ..
                })
            )
        {
            return false;
        }
        self.asked = Some(Asked::Checking);
        self.copied = false;
        if let Some(
            Shown::Fetching {
                stage: Fetch::Paused,
                version,
                page,
            }
            | Shown::Available {
                why: Why::Cancelled,
                version,
                page,
            },
        ) = self.shown.clone()
        {
            self.retry = None;
            self.speeds = Speeds::default();
            self.last = None;
            self.show(Shown::Fetching {
                version,
                page,
                stage: Fetch::Downloading,
            });
        }
        true
    }

    /// Shows `next`. The card comes back after the player hid it only for
    /// news: another version, or one that has become ready to install. A
    /// download moving on to its next stage, or the six-hourly check saying
    /// the same thing again, is not news.
    pub fn show(&mut self, next: Shown) {
        let changed_release = self
            .shown
            .as_ref()
            .is_some_and(|now| now.version() != next.version());
        if changed_release {
            // Readings, expanded notes and copied diagnostics belong to a
            // particular archive. A new offer can precede its first byte.
            self.clear_transfer();
        }
        if self
            .offered
            .as_ref()
            .is_some_and(|o| o.version != next.version())
        {
            self.offered = None;
        }
        let news = self.shown.as_ref().is_none_or(|now| {
            now.version() != next.version()
                || (matches!(next, Shown::Ready { .. }) && !matches!(now, Shown::Ready { .. }))
        });
        if !matches!(next, Shown::Fetching { .. }) {
            if let Some(progress) = self.progress.take() {
                self.last = Some(progress);
            }
            self.retry = None;
        }
        if self.shown.as_ref() != Some(&next) {
            self.copied = false;
            self.shown = Some(next);
        }
        if news {
            self.hidden = false;
        }
    }

    /// The notice in one line: the table menu's, the settings' and the bell's.
    #[must_use]
    pub fn headline(&self, lang: Lang) -> Option<String> {
        self.shown.as_ref().map(|shown| match shown {
            Shown::Ready { version, .. } if self.waits => {
                Phrase::UpdateReadyAfterGame.fill(lang, &[version])
            }
            shown => shown.headline(lang),
        })
    }

    /// The version a details panel says is running: what `native` set, or
    /// this build's.
    #[must_use]
    pub fn running(&self) -> &str {
        if self.current.is_empty() {
            baylee_build::VERSION
        } else {
            &self.current
        }
    }

    /// The reading the details say how the download went by: the one
    /// under way, else the last.
    #[must_use]
    pub fn reading(&self) -> Option<&Progress> {
        self.progress.as_ref().or(self.last.as_ref())
    }
}

/// What the face asks of the updater's thread. `native` forwards it.
#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub enum UpdateRequest {
    /// "Check for updates" was pressed.
    CheckNow,
    /// A switch changed.
    Prefs(UpdatePrefs),
    /// "Move to … Applications" was pressed.
    Move(MoveTo),
    /// The old copy after a move goes to the Trash.
    TrashOld,
    /// The old copy after a move stays; stop asking.
    KeepOld,
    /// "Restart now": the ready update is installed as this client quits,
    /// and the client starts again where the player is
    /// (`docs/client/restart.md` §"Restarting into an update").
    RestartNow,
    /// The gateway named this version ([`crate::lobby`]): a reason to look.
    Hint(String),
    /// "Pause": stop the download, keeping what has arrived.
    Pause,
    /// "Resume" (or "Download" after a cancel): fetch it now.
    Resume,
    /// "Cancel": stop the download and throw away what has arrived.
    Cancel,
    /// "Remind me later": the ready update stays staged, and this quit
    /// does not install it; the next start offers it again.
    Defer,
}

/// A button of the updater's face, and what it does.
#[derive(Component, Clone, Debug, PartialEq, Eq)]
pub enum UpdateButton {
    /// Opens a release page.
    Open(String),
    /// Hides the notice for this session.
    Hide,
    /// Flips automatic checking.
    ToggleCheck,
    /// Flips automatic installing.
    ToggleInstall,
    /// Checks now.
    CheckNow,
    /// Moves the app ([`UpdateRequest::Move`]).
    Move(MoveTo),
    /// [`UpdateRequest::TrashOld`].
    TrashOld,
    /// [`UpdateRequest::KeepOld`].
    KeepOld,
    /// [`UpdateRequest::RestartNow`].
    RestartNow,
    /// Not now: the restart offer goes away for the session.
    Later,
    /// A failed download's "Try again": checks now, as the settings'
    /// button does.
    TryAgain,
    /// Flips sharing a download between connections.
    ToggleParallel,
    /// [`UpdateRequest::Pause`].
    Pause,
    /// [`UpdateRequest::Resume`].
    Resume,
    /// [`UpdateRequest::Cancel`].
    Cancel,
    /// [`UpdateRequest::Defer`], and the card goes for the session.
    Defer,
    /// Puts the failure's details on the clipboard.
    CopyDetails,
}

/// A fold of the card: pressing its header folds the part out or in.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpdateFold {
    /// The release notes.
    Notes,
    /// The technical details.
    Details,
}

/// The face: the notice, its buttons, the settings' labels. `native`
/// installs this and the thread behind it; a test installs it alone and
/// sets [`UpdateNotice`] by hand.
pub struct UpdatePlugin;

impl Plugin for UpdatePlugin {
    fn build(&self, app: &mut App) {
        crate::ui_button::know::<UpdateButton>(app.world_mut());
        crate::ui_button::know::<UpdateFold>(app.world_mut());
        app.init_resource::<UpdateNotice>()
            .init_resource::<UpdatePlace>()
            .insert_resource(UpdatePrefs::load())
            .add_message::<UpdateRequest>()
            .add_message::<PointerScroll>()
            .add_message::<crate::shellkit::focus::Activated>()
            .add_systems(
                Update,
                (
                    press,
                    card::scroll_toasts,
                    card::show_toast,
                    card::show_progress,
                    card::transfer::animate,
                    card::transfer::refresh_details,
                    card::follow_the_menu_line,
                    settings::show_settings,
                    settings::show_place,
                )
                    .chain(),
            )
            // The game menu's updater row, the frame the menu draws it.
            .add_systems(
                Update,
                card::keep_the_menu_line
                    .after(crate::hud::sync_menu)
                    .before(card::follow_the_menu_line),
            )
            .add_systems(
                PostUpdate,
                (
                    card::fit_toasts.before(bevy::ui::UiSystems::Layout),
                    card::keep_reading_position.after(bevy::ui::UiSystems::Layout),
                ),
            );
    }
}

/// Answers a click on any of the updater's buttons.
#[allow(clippy::too_many_arguments)] // one press, and everything a button reaches
fn press(
    mut clicks: MessageReader<PointerClick>,
    mut keyed: MessageReader<crate::shellkit::focus::Activated>,
    buttons: Query<&UpdateButton>,
    folds: Query<&UpdateFold>,
    mut notice: ResMut<UpdateNotice>,
    mut prefs: ResMut<UpdatePrefs>,
    mut requests: MessageWriter<UpdateRequest>,
    mut clipboard: Option<ResMut<bevy::clipboard::Clipboard>>,
) {
    // A click, or Enter / Space on a focused button (the settings screen's
    // Updates section walks with the keys, WP5).
    let pressed = clicks
        .read()
        .filter(|click| click.button == bevy::picking::pointer::PointerButton::Primary)
        .map(|click| click.entity)
        .chain(keyed.read().filter(|hit| hit.by_key).map(|hit| hit.entity));
    for entity in pressed {
        if let Ok(fold) = folds.get(entity) {
            match fold {
                UpdateFold::Notes => notice.folds.notes = !notice.folds.notes,
                UpdateFold::Details => notice.folds.details = !notice.folds.details,
            }
            continue;
        }
        let Ok(button) = buttons.get(entity) else {
            continue;
        };
        match button {
            UpdateButton::Open(page) => open(page),
            UpdateButton::Hide | UpdateButton::Later => notice.hidden = true,
            UpdateButton::RestartNow => {
                requests.write(UpdateRequest::RestartNow);
            }
            UpdateButton::ToggleCheck
            | UpdateButton::ToggleInstall
            | UpdateButton::ToggleParallel => {
                match button {
                    UpdateButton::ToggleCheck => prefs.check = !prefs.check,
                    UpdateButton::ToggleInstall => prefs.install = !prefs.install,
                    _ => prefs.parallel = !prefs.parallel,
                }
                prefs.save();
                requests.write(UpdateRequest::Prefs(*prefs));
            }
            UpdateButton::Pause => {
                requests.write(UpdateRequest::Pause);
            }
            UpdateButton::Cancel => {
                // The worker has already stopped when paused. Discarding
                // its partial file sends no further download outcome.
                if let Some(Shown::Fetching {
                    version,
                    page,
                    stage: Fetch::Paused,
                }) = notice.shown.clone()
                {
                    notice.show(Shown::Available {
                        version,
                        page,
                        why: Why::Cancelled,
                    });
                }
                requests.write(UpdateRequest::Cancel);
            }
            UpdateButton::Defer => {
                notice.hidden = true;
                requests.write(UpdateRequest::Defer);
            }
            UpdateButton::CopyDetails => {
                let text = words::diagnostics(&notice, web_time::SystemTime::now());
                notice.copied = copy_text(text, clipboard.as_deref_mut());
            }
            UpdateButton::Resume | UpdateButton::CheckNow | UpdateButton::TryAgain => {
                let resume = matches!(button, UpdateButton::Resume);
                if notice.begin_check() {
                    requests.write(if resume {
                        UpdateRequest::Resume
                    } else {
                        UpdateRequest::CheckNow
                    });
                }
            }
            UpdateButton::Move(to) => {
                requests.write(UpdateRequest::Move(*to));
            }
            UpdateButton::TrashOld => {
                requests.write(UpdateRequest::TrashOld);
            }
            UpdateButton::KeepOld => {
                requests.write(UpdateRequest::KeepOld);
            }
        }
    }
}

/// Puts `text` on the system clipboard. In tests, records it in
/// [`tests::copied`] so headless environments without a display work too.
fn copy_text(text: String, clipboard: Option<&mut bevy::clipboard::Clipboard>) -> bool {
    #[cfg(test)]
    {
        let _ = clipboard;
        tests::copied().push(text);
        true
    }
    #[cfg(not(test))]
    {
        clipboard.is_some_and(|clipboard| clipboard.set_text(text).is_ok())
    }
}

/// Opens a release page in the player's browser: the page comes from the
/// releases' answer, so only an `https` address is opened, or a loopback
/// `http` one (a stub a development build was pointed at).
fn open(page: &str) {
    if !openable(page) {
        warn!("updates: refused invalid release link");
        return;
    }
    #[cfg(test)]
    tests::opened().push(page.to_owned());
    #[cfg(not(test))]
    if let Err(err) = webbrowser::open(page) {
        warn!("could not open update page: {}", err.kind());
    }
}

/// Whether [`open`] opens `page`.
fn openable(page: &str) -> bool {
    let Ok(url) = url::Url::parse(page) else {
        return false;
    };
    url.username().is_empty()
        && url.password().is_none()
        && url.has_host()
        && (url.scheme() == "https"
            || (url.scheme() == "http"
                && matches!(url.host_str(), Some("127.0.0.1" | "localhost"))))
}

#[cfg(test)]
mod tests;
