//! The updater behind the face, on a desktop build (#326).
//!
//! At start, before anything else reads the installation, an update a crash
//! interrupted is finished or undone, and one that finished last time is
//! announced once ("Updated to X"). Then a thread (`baylee_update::service`)
//! asks GitHub at start, every hour, and soon and often while a gateway says
//! that a release is coming ([`UpdateRequest::Hint`]), unless the player
//! switched that off, and downloads, verifies and unpacks a newer release beside the
//! installation. When the program ends (the `Drop` of its resource), a
//! staged update replaces it. `docs/client/update.md` §"Updating" is the whole
//! story.
//!
//! All of that starts as early as the client can ([`begin`]): before its
//! window, renderer and lobby are built, so the first check has left long
//! before the lobby draws its first frame. The thread reports as it goes
//! ([`Report`]), and [`take`] turns each report into the card.
//!
//! A stamped staging package has its own feed, key and generations.
//! Other development builds check and never replace themselves,
//! because the folder it runs from is `target/release`, not an installation
//! (the notice says so). The release workflow marks its builds with
//! `BAYLEE_RELEASE_BUILD=1`.

#[cfg(feature = "dev-control")]
mod dev;
pub(crate) mod games;
#[cfg(feature = "dev-control")]
pub(crate) use dev::feed as dev_feed;

use super::{
    Asked, Fault, Fetch, MoveTo, Offered, Progress, Retrying, Shown, Speeds, UpdateNotice,
    UpdatePlace, UpdatePlugin, UpdatePrefs, UpdateRequest, Why,
};
use baylee_client_core::deployment::{self, Deployment};
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_update::apply::{self, Install, Recovery, Unplaceable};
use baylee_update::check::{Context, GITHUB_RELEASES, Interrupt, Manual, Outcome};
use baylee_update::download::Manners;
use baylee_update::launch::{self, Blocked};
use baylee_update::pace::Pace;
use baylee_update::plan::Os;
use baylee_update::progress::Stage;
use baylee_update::relaunch;
use baylee_update::relocate::{self, Destination, Moved, SystemTrash, Trash};
use baylee_update::service::{Command, Report, Service, Settings};
use baylee_update::{VerifyingKey, Version, sign, staging};
use bevy::prelude::*;
use games::Games;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// Whether this build may replace itself: built by the release workflow,
/// with optimisations, from a clean commit.
#[must_use]
pub fn is_release_build() -> bool {
    option_env!("BAYLEE_RELEASE_BUILD") == Some("1")
        && !cfg!(debug_assertions)
        && !baylee_build::DIRTY
        && baylee_build::COMMIT != "unknown"
}

/// What this process is, as the updater sees it.
#[derive(Clone, Debug)]
pub struct Build {
    /// The version it reports.
    pub version: Version,
    /// Its target triple.
    pub target: String,
    /// Where it asks for releases.
    pub api: String,
    /// The keys an archive must be signed with.
    pub keys: Vec<VerifyingKey>,
    /// A development build: checks, never installs.
    pub dev: bool,
    /// Its installation, or why there is none to replace.
    pub install: Result<Install, Unplaceable>,
}

impl Build {
    /// This process. `None` for a target the updater knows no archive for.
    #[must_use]
    pub fn this(notes: &mut Notes) -> Option<Self> {
        let os = Os::of_target(baylee_build::TARGET)?;
        let exe = std::env::current_exe().ok()?;
        if deployment::current() == Deployment::Staging {
            return Some(Self {
                version: Version::parse(staging::STAMP.unwrap_or(staging::FIRST)).ok()?,
                target: baylee_build::TARGET.to_owned(),
                api: String::new(),
                keys: Vec::new(),
                dev: staging::STAMP.is_none() && !is_release_build(),
                install: Err(Unplaceable::NotLaunched),
            });
        }
        let mut build = Self {
            version: Version::parse(baylee_build::VERSION).ok()?,
            target: baylee_build::TARGET.to_owned(),
            api: GITHUB_RELEASES.to_owned(),
            keys: sign::trusted_keys(),
            dev: !is_release_build(),
            install: Install::around(&exe, os),
        };
        build.overrides(notes);
        Some(build)
    }

    /// The dev-control harness may point the updater elsewhere, to test it
    /// against a stub: `BAYLEE_UPDATE_API` (the releases address),
    /// `BAYLEE_UPDATE_VERSION` (the version to pretend to be) and
    /// `BAYLEE_UPDATE_KEY` (one more key to trust). A shipped build never
    /// has the feature, and so reads none of these.
    #[cfg(feature = "dev-control")]
    fn overrides(&mut self, notes: &mut Notes) {
        if let Ok(api) = std::env::var("BAYLEE_UPDATE_API") {
            notes.warn(format!("updates: asking {api} (BAYLEE_UPDATE_API)"));
            self.api = api;
        }
        if let Some(version) = std::env::var("BAYLEE_UPDATE_VERSION")
            .ok()
            .and_then(|v| Version::parse(&v).ok())
        {
            notes.warn(format!(
                "updates: pretending to be {version} (BAYLEE_UPDATE_VERSION)"
            ));
            self.version = version;
        }
        if let Some(key) = std::env::var("BAYLEE_UPDATE_KEY")
            .ok()
            .and_then(|k| sign::public_key(&k).ok())
        {
            notes.warn("updates: also trusting a test key (BAYLEE_UPDATE_KEY)".into());
            self.keys.push(key);
        }
    }

    /// `BAYLEE_UPDATE_INTO` names an empty folder a harness build downloads
    /// and unpacks an update into, as a release build would beside its own
    /// installation: a development build otherwise stops at the offer.
    #[cfg(feature = "dev-control")]
    fn stage_into(&mut self, notes: &mut Notes) {
        let Some(base) = std::env::var_os("BAYLEE_UPDATE_INTO").map(PathBuf::from) else {
            return;
        };
        let Some(os) = Os::of_target(baylee_build::TARGET) else {
            return;
        };
        notes.warn(format!(
            "updates: staging into {} (BAYLEE_UPDATE_INTO)",
            base.display()
        ));
        self.dev = false;
        self.install = Ok(Install {
            state: None,
            os,
            base,
            program: "baylee-client".into(),
        });
    }

    #[cfg(not(feature = "dev-control"))]
    #[allow(clippy::unused_self)] // the feature's twin takes it
    fn overrides(&mut self, _notes: &mut Notes) {}
}

// Statics live until OS process teardown: clearing Bevy's world must not
// release an orphaned runtime's lifetime lease while other destructors run.
static CLIENT_LEASE: OnceLock<launch::ClientLease> = OnceLock::new();

/// The installation the launcher started this runtime for, and where its
/// original package is: what "Restart now" starts again. Unset for a
/// runtime started without a launcher.
static LAUNCHED: OnceLock<(Install, Option<PathBuf>)> = OnceLock::new();

/// The state directory of the installation whose launcher started this
/// runtime, writable or not: its link door is named after it
/// (`crate::links`). Unset for a runtime started without a launcher.
static STAGE: OnceLock<PathBuf> = OnceLock::new();

/// The installation's state directory, when a launcher started this runtime.
pub(crate) fn launched_stage() -> Option<&'static Path> {
    STAGE.get().map(PathBuf::as_path)
}

/// The relaunch helper's pipe, for the same reason as the lease: it must
/// stay open until the process ends, after the update is installed on the
/// way out ([`Updater`]'s `Drop`), and a resource would close it as the
/// world is cleared, which may come first.
static RELAUNCH: OnceLock<relaunch::Handoff> = OnceLock::new();

/// When this process was started as the relaunch helper
/// (`baylee_update::relaunch::FLAG`), does that and nothing else, and says
/// so: `main` then returns before anything of the client is started — no
/// settings, no window, no launcher session.
#[must_use]
pub fn helper_if_asked() -> bool {
    let args: Vec<std::ffi::OsString> = std::env::args_os().collect();
    let Some(again) = relaunch::asked(&args) else {
        return false;
    };
    if let Err(err) = relaunch::helper(std::io::stdin(), &again, relaunch::WAIT) {
        baylee_client_core::say_err!("relaunch: {err}");
    }
    true
}

/// "Restart now": leaves the helper behind with `handoff` on its pipe, to
/// start the client again once this one (and its launcher) has ended, with
/// [`baylee_client_core::resume::RESUME_ARG`] when `resume`. The caller then
/// quits; the staged update installs on the way out, as on any quit.
///
/// # Errors
/// A restart already under way, or the helper not starting.
pub(crate) fn restart(handoff: &[u8], resume: bool) -> std::io::Result<()> {
    if RELAUNCH.get().is_some() {
        return Err(std::io::Error::other("a restart is already under way"));
    }
    let args = again_with(deployment::current(), resume);
    let exe = std::env::current_exe()?;
    let again = match LAUNCHED.get() {
        Some((install, original)) => relaunch::Again::launcher(install, original.as_deref(), args),
        None => relaunch::Again::direct(&exe, args),
    };
    let pipe = relaunch::leave_behind(std::process::Command::new(&exe), &again, handoff)?;
    info!("updates: restarting through {}", again.program.display());
    let _ = RELAUNCH.set(pipe);
    Ok(())
}

/// What the client is started again with. A staging client stays one: without the
/// switch it would come back as the live one, with the live one's files.
fn again_with(here: Deployment, resume: bool) -> Vec<std::ffi::OsString> {
    let staging = (here == Deployment::Staging).then_some(baylee_update::staging::FLAG);
    let resume = resume.then_some(baylee_client_core::resume::RESUME_ARG);
    staging.into_iter().chain(resume).map(Into::into).collect()
}

/// The thread's door, and what the exit needs.
#[derive(Resource)]
struct Updater {
    service: Mutex<Option<Service>>,
    install: Option<Install>,
    version: String,
    dev: bool,
    /// "Update automatically", as the player last set it.
    allowed: AtomicBool,
    /// "Remind me later": keep a staged update, skip installing on this quit.
    deferred: AtomicBool,
    /// The networked games this player still has a seat at.
    games: Games,
}

impl Updater {
    /// Whether an update installs itself when this client quits.
    fn installs(&self) -> bool {
        self.install.is_some() && !self.dev && self.allowed.load(Ordering::Relaxed)
    }
}

/// What the updater says before Bevy's logger exists: [`begin`] runs before
/// `LogPlugin` is built, which drops every `info!` and `warn!` until then.
/// Kept, and said once the plugin is built.
#[derive(Default)]
pub struct Notes(Vec<(bool, String)>);

impl Notes {
    fn info(&mut self, line: String) {
        self.0.push((false, line));
    }

    fn warn(&mut self, line: String) {
        self.0.push((true, line));
    }

    /// Says what was kept.
    fn say(self) {
        for (warned, line) in self.0 {
            if warned {
                warn!("{line}");
            } else {
                info!("{line}");
            }
        }
    }
}

/// When this process started, as near as the client can tell: the first
/// thing `main` does is [`mark_start`]. What the first check's time is
/// measured from.
static STARTED: OnceLock<Instant> = OnceLock::new();

/// Marks the process's start. `main`'s first line; later calls change
/// nothing.
pub fn mark_start() {
    let _ = STARTED.set(Instant::now());
}

/// How long ago, in milliseconds, `at` was after the process's start.
fn after_start(at: Instant) -> Option<u128> {
    STARTED
        .get()
        .map(|started| at.saturating_duration_since(*started).as_millis())
}

/// Everything the updater sets up before the app exists, ready for the
/// plugin to hand to the app.
struct Running {
    place: UpdatePlace,
    mover: Mover,
    notice: UpdateNotice,
    updater: Updater,
}

/// The updater as [`begin`] left it.
struct Begun {
    notes: Notes,
    running: Option<Running>,
}

/// The updater, on a desktop build: what [`begin`] started, given to the
/// app. Added without [`begin`] (an app that embeds the client), it begins
/// when it is built.
#[derive(Default)]
pub struct NativeUpdatePlugin {
    begun: Mutex<Option<Begun>>,
}

/// Starts the updater as early as the client can: before the window, the
/// renderer and the lobby are built, right after the settings store is
/// open (the switches are read from it). Joins the launcher's session,
/// finishes or undoes an interrupted update, and starts the thread, whose
/// first check (unless checks are off) leaves at once.
#[must_use]
pub fn begin(seated: bool) -> NativeUpdatePlugin {
    NativeUpdatePlugin {
        begun: Mutex::new(Some(begun(seated))),
    }
}

fn begun(seated: bool) -> Begun {
    let mut notes = Notes::default();
    let Some(mut build) = Build::this(&mut notes) else {
        notes.warn(format!(
            "updates: no archive exists for {}",
            baylee_build::TARGET
        ));
        return Begun {
            notes,
            running: None,
        };
    };
    let lease = match launch::join() {
        Ok(Some((install, lease))) => {
            let _ = STAGE.set(install.stage());
            build.install = if lease.writable() {
                Ok(install)
            } else if lease.blocked() == Some(&Blocked::Translocated) {
                Err(Unplaceable::Translocated)
            } else {
                Err(Unplaceable::ReadOnly)
            };
            Some(lease)
        }
        Ok(None) => {
            build.install = Err(Unplaceable::NotLaunched);
            None
        }
        Err(err) => {
            // A child of a killed launcher may have been superseded.
            // It must stop before touching installation state.
            baylee_client_core::say_err!("updates: cannot join the launcher session: {err}");
            std::process::exit(1);
        }
    };
    #[cfg(feature = "dev-control")]
    if deployment::current() == Deployment::Live {
        build.stage_into(&mut notes);
    }
    let exe = std::env::current_exe().ok();
    let running = exe.as_deref().and_then(relocate::bundle_of);
    let seen = lease.as_ref().map(Seen::of);
    let mover = Mover {
        trash: Box::new(SystemTrash),
        source: running.clone(),
        original: lease
            .as_ref()
            .and_then(|l| l.original().map(Path::to_path_buf)),
        home: std::env::var_os("HOME").map(PathBuf::from),
    };
    let place = if deployment::current() == Deployment::Staging {
        UpdatePlace::default()
    } else {
        let mut place = place_of(
            seen.as_ref(),
            running.is_some() && cfg!(target_os = "macos"),
            || relocate::can_write(&Destination::System.folder(Path::new("/"))),
        );
        place.moved = moved_here(mover.here().as_deref());
        place
    };
    if let Some(lease) = lease {
        if let Ok(install) = &build.install {
            let original = lease.original().map(Path::to_path_buf);
            let _ = LAUNCHED.set((install.clone(), original));
        }
        let _ = CLIENT_LEASE.set(lease);
    }
    let channel = channel(&mut build, &mut notes);
    let prefs = UpdatePrefs::load();
    // The interrupted update first: a check staging into a directory whose
    // recovery has not finished is refused.
    let mut notice = on_start(&build, &mut notes);
    notice.current = build.version.to_string();
    let service = channel.and_then(|source| start(source, &build, prefs, &mut notes, seated));
    if let Some(ms) = after_start(Instant::now()) {
        notes.info(format!("updates: begun {ms} ms after the process started"));
    }
    let updater = Updater {
        games: Games::beside(build.install.as_ref().ok()),
        service: Mutex::new(service),
        install: build.install.ok(),
        version: build.version.to_string(),
        dev: build.dev,
        allowed: AtomicBool::new(prefs.install),
        deferred: AtomicBool::new(false),
    };
    Begun {
        notes,
        running: Some(Running {
            place,
            mover,
            notice,
            updater,
        }),
    }
}

impl Plugin for NativeUpdatePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(UpdatePlugin);
        let begun = self
            .begun
            .lock()
            .ok()
            .and_then(|mut begun| begun.take())
            .unwrap_or_else(|| begun(false));
        begun.notes.say();
        if let Some(ms) = after_start(Instant::now()) {
            info!("updates: built into the app {ms} ms after the process started");
        }
        let Some(running) = begun.running else {
            return;
        };
        app.insert_resource(running.updater.games.clone())
            .insert_resource(running.place)
            .insert_resource(running.mover)
            .insert_resource(running.notice)
            .insert_resource(running.updater)
            .add_systems(Update, (mind_the_game, forward, receive).chain());
        if deployment::current() == Deployment::Live {
            app.add_systems(Update, relocate_on_request);
        }
        #[cfg(feature = "dev-control")]
        app.add_systems(Update, dev::apply_direct);
    }
}

/// The start: finish or undo an interrupted update, announce a finished
/// one once, and say so if one is staged already.
#[must_use]
pub fn on_start(build: &Build, notes: &mut Notes) -> UpdateNotice {
    let mut notice = UpdateNotice::default();
    let Ok(install) = &build.install else {
        return notice;
    };
    match apply::recover(install) {
        Recovery::Deferred => {
            notes.warn("updates: legacy recovery deferred; keeping its journal and files".into());
            return notice;
        }
        Recovery::Nothing => {}
        Recovery::Finished(applied) => {
            notes.info(format!(
                "updates: finished the interrupted update to {}",
                applied.to
            ));
        }
        Recovery::RolledBack => notes.warn("updates: undid an interrupted update".into()),
    }
    if let Ok(Some(version)) = launch::take_updated(install) {
        notice.shown = Some(Shown::Updated {
            page: (!staging::separate(install)).then(|| release_page(&version)),
            version,
        });
    }
    if let Some(applied) = apply::take_applied(install) {
        notes.info(format!(
            "updates: updated from {} to {}",
            applied.from, applied.to
        ));
        notice.shown = Some(Shown::Updated {
            page: Some(release_page(&applied.to)),
            version: applied.to,
        });
    }
    if let Some(staged) = apply::staged(install)
        && Version::parse(&staged.version).is_ok_and(|v| v > build.version)
    {
        notice.shown = Some(if build.dev {
            Shown::Available {
                version: staged.version,
                page: staged.page,
                why: Why::DevBuild,
            }
        } else {
            Shown::Ready {
                version: staged.version,
                page: staged.page,
            }
        });
    }
    notice
}

/// A release's page on GitHub, for the "Updated to X" notice.
fn release_page(version: &str) -> String {
    format!("https://github.com/AceVik/baylee/releases/tag/v{version}")
}

enum Channel {
    Live,
    Staging(staging::Pin),
}

/// Pick the feed and its trust anchor together, before recovery or any request.
fn channel(build: &mut Build, notes: &mut Notes) -> Option<Channel> {
    let here = deployment::current();
    if let Ok(install) = &build.install
        && staging::separate(install) != (here == Deployment::Staging)
    {
        build.install = Err(Unplaceable::NotLaunched);
        return None;
    }
    if here == Deployment::Live {
        return Some(Channel::Live);
    }
    match staging::pinned() {
        Ok(pin) => Some(Channel::Staging(pin)),
        Err(why) => {
            super::settings::NO_STAGING_PIN.store(true, Ordering::Relaxed);
            notes.warn(format!("updates: staging public key unavailable: {why}"));
            build.install = Err(Unplaceable::Staging);
            None
        }
    }
}

fn start(
    here: Channel,
    build: &Build,
    prefs: UpdatePrefs,
    notes: &mut Notes,
    seated: bool,
) -> Option<Service> {
    let context = Context {
        current: build.version.clone(),
        target: build.target.clone(),
        install: build.install.clone(),
        keys: build.keys.clone(),
        installs: Ok(()),
    };
    let started = match here {
        Channel::Staging(pin) => Service::staging(pin, context, settings(prefs), build.dev, seated),
        Channel::Live => Service::start(
            build.api.clone(),
            context,
            settings(prefs),
            build.dev,
            Pace::default(),
        ),
    };
    match started {
        Ok(service) => Some(service),
        Err(err) => {
            notes.warn(format!("updates: no thread to check on: {err}"));
            None
        }
    }
}

fn settings(prefs: UpdatePrefs) -> Settings {
    Settings {
        check: prefs.check,
        install: prefs.install,
        parallel: prefs.parallel,
    }
}

/// Hands the face's requests to the thread.
fn forward(mut requests: MessageReader<UpdateRequest>, updater: Res<Updater>) {
    let Ok(service) = updater.service.lock() else {
        return;
    };
    for request in requests.read() {
        // The exit obeys the switch and deferral even with no thread to tell.
        match request {
            UpdateRequest::Prefs(prefs) => {
                updater.allowed.store(prefs.install, Ordering::Relaxed);
            }
            UpdateRequest::Defer => {
                updater.deferred.store(true, Ordering::Relaxed);
            }
            UpdateRequest::RestartNow => {
                updater.deferred.store(false, Ordering::Relaxed);
            }
            _ => {}
        }
        let Some(service) = service.as_ref() else {
            continue;
        };
        service.send(match request {
            UpdateRequest::CheckNow => Command::CheckNow,
            UpdateRequest::Prefs(prefs) => Command::Settings(settings(*prefs)),
            UpdateRequest::Pause => Command::Pause,
            UpdateRequest::Resume => Command::Resume,
            UpdateRequest::Hint(version) => match Version::parse(version) {
                Ok(version) => Command::Hint(version),
                Err(_) => continue,
            },
            UpdateRequest::Cancel => Command::Cancel,
            // `relocate` or the exit answers these; the thread has no part in them.
            UpdateRequest::Move(_)
            | UpdateRequest::TrashOld
            | UpdateRequest::KeepOld
            | UpdateRequest::RestartNow
            | UpdateRequest::Defer => continue,
        });
    }
}

/// How much later than its quickest a table's answer may come before a
/// download is taken to be in its way, in milliseconds.
const LATE_MS: u64 = 250;
/// How long the table's connection has to be well before a download reads
/// again.
const WELL: Duration = Duration::from_secs(5);
/// A connection that suffers again this soon after the download went on was
/// too narrow for both, and is left alone for twice as long as before.
const TOO_SOON: Duration = Duration::from_mins(1);
/// The longest it is left alone at a time.
const MOST_ALONE: Duration = Duration::from_mins(2);

/// When a table's connection last suffered, and how long a download leaves it
/// alone from then on.
#[derive(Clone, Copy)]
struct Suffered {
    at: Duration,
    alone: Duration,
}

impl Suffered {
    fn again(before: Option<Self>, now: Duration) -> Self {
        let alone = before.map_or(WELL, |before| {
            let went_on = before.at + before.alone;
            if now < went_on {
                before.alone
            } else if now.saturating_sub(went_on) < TOO_SOON {
                (before.alone * 2).min(MOST_ALONE)
            } else {
                WELL
            }
        });
        Self { at: now, alone }
    }
}

/// How a download behaves `now`, given whether a game is on and how `late` the
/// answers over its connection are (`None` while that is being found out).
/// `suffered` keeps when they last were too late.
fn manners(
    playing: bool,
    late: Option<u64>,
    now: Duration,
    suffered: &mut Option<Suffered>,
) -> Manners {
    if !playing {
        *suffered = None;
        return Manners::Free;
    }
    let Some(late) = late else {
        return Manners::Hold;
    };
    if late > LATE_MS {
        *suffered = Some(Suffered::again(*suffered, now));
    }
    if suffered.is_some_and(|it| now < it.at + it.alone) {
        Manners::Yield
    } else {
        Manners::Quiet
    }
}

/// Keeps a download out of the way of a game: gentle while one is on, still
/// while the game's own connection suffers, at full speed again once it is
/// over. In the world too, which is played over the same line.
fn mind_the_game(
    updater: Res<Updater>,
    phase: Option<Res<State<crate::DuelPhase>>>,
    destination: Option<Res<State<crate::lobby::destination::Destination>>>,
    host: Option<ResMut<crate::InstalledHost>>,
    notice: Res<UpdateNotice>,
    time: Res<Time<Real>>,
    mut suffered: Local<Option<Suffered>>,
) {
    use crate::DuelPhase::{Opening, Playing};
    let at_table = phase.is_some_and(|phase| matches!(phase.get(), Opening | Playing));
    // Measured only while there is something to hold back. A line that is down
    // is no crowded one: the gateway may be restarting into the very version
    // that is being fetched.
    let late = host.map_or(Some(0), |mut host| {
        let host = &mut host.bypass_change_detection().0;
        host.measure(at_table && notice.downloads());
        host.late_ms()
    });
    let playing = at_table || crate::lobby::destination::away(destination);
    if deployment::current() == Deployment::Staging {
        updater.games.at_table(playing);
    }
    let manners = manners(playing, late, time.elapsed(), &mut suffered);
    if let Ok(service) = updater.service.lock()
        && let Some(service) = service.as_ref()
    {
        service.behave(manners);
    }
}

/// Reads what the thread says into the notice, and in a `dev-control` build
/// what the harness feeds it (`dev`), by the same path. The first check's
/// start is logged against the process's: how soon the client asked.
fn receive(updater: Res<Updater>, mut notice: ResMut<UpdateNotice>, mut timed: Local<bool>) {
    let mut reports: Vec<Report> = Vec::new();
    if let Ok(service) = updater.service.lock()
        && let Some(service) = service.as_ref()
    {
        reports.extend(service.reports.try_iter());
    }
    #[cfg(feature = "dev-control")]
    reports.extend(dev::fed());
    let installs = updater.installs();
    if notice.installs != installs {
        notice.installs = installs;
    }
    for report in reports {
        if let Report::Checking { at } = &report
            && !*timed
        {
            *timed = true;
            if let Some(ms) = after_start(*at) {
                info!("updates: first check asked {ms} ms after the process started");
            }
        }
        take(&mut notice, report);
    }
}

/// One report into the notice: a download's stages into
/// [`Shown::Fetching`] and its readings into [`UpdateNotice::progress`],
/// the check's end through [`finish`].
pub(crate) fn take(notice: &mut UpdateNotice, report: Report) {
    match report {
        Report::Checking { .. } => {}
        Report::Stage(Stage::OldStagingIndex(old)) => {
            if old && !notice.old_staging_index {
                notice.hidden = false;
            }
            notice.old_staging_index = old;
        }
        Report::Expecting(version) => {
            // Once for the wait, whatever a gateway names while it lasts.
            if let Some(version) = version.as_ref().filter(|_| notice.expecting.is_none()) {
                info!("updates: {version} is on its way");
            }
            notice.expecting = version;
        }
        Report::Stage(Stage::Offered(details)) => {
            notice.offered = Some(Offered {
                version: details.version,
                notes: details.notes,
                published: details.published,
                size: details.size,
                asset: details.asset,
                target: details.target,
            });
        }
        Report::Stage(Stage::Found {
            version,
            page,
            size,
        }) => {
            info!("updates: downloading {version} ({size} bytes)");
            // Resume checks the release again before reporting the actual
            // offsets. Avoid flashing 0% between the pause and that reading.
            let retained = notice.progress.filter(|p| {
                p.total == size && matches!(&notice.shown, Some(Shown::Fetching { version: current, .. }) if *current == version)
            });
            notice.retry = None;
            notice.speeds = Speeds::default();
            notice.show(Shown::Fetching {
                version,
                page,
                stage: Fetch::Downloading,
            });
            notice.progress = Some(retained.unwrap_or(Progress {
                total: size,
                ..Progress::default()
            }));
        }
        Report::Stage(Stage::Downloading(reading)) => {
            let reading = Progress {
                received: reading.received,
                total: reading.total,
                rate: reading.rate,
                left: reading.left,
                average: reading.average,
                peak: reading.peak,
                elapsed_ms: reading.elapsed_ms,
                streams: reading.streams,
                reused: reading.reused_bytes,
                retries: reading.retries,
            };
            if notice
                .retry
                .as_ref()
                .is_some_and(|retry| reading.received > retry.at)
            {
                notice.retry = None;
            }
            notice.speeds.record(&reading);
            if notice.progress != Some(reading) {
                notice.progress = Some(reading);
            }
        }
        Report::Stage(Stage::Retrying(retry)) => {
            let at = notice.progress.map_or(0, |p| p.received);
            notice.retry = Some(Retrying {
                attempt: retry.attempt,
                of: retry.of,
                wait_secs: retry.wait_secs,
                why: retry.why,
                at,
            });
        }
        Report::Stage(Stage::Verifying) => {
            notice.retry = None;
            onto(notice, Fetch::Verifying);
        }
        Report::Stage(Stage::Unpacking) => {
            notice.retry = None;
            onto(notice, Fetch::Unpacking);
        }
        Report::Done(outcome) => {
            notice.checked = Some(std::time::SystemTime::now());
            finish(notice, outcome);
        }
    }
}

/// A download moves on to its next stage.
fn onto(notice: &mut UpdateNotice, stage: Fetch) {
    if let Some(Shown::Fetching { version, page, .. }) = notice.shown.clone() {
        notice.show(Shown::Fetching {
            version,
            page,
            stage,
        });
    }
}

/// No release or an unavailable feed must also finish any provisional
/// transfer shown by Resume. A locally staged update remains installable.
fn no_offer(notice: &mut UpdateNotice, result: Asked) {
    if notice.asked == Some(Asked::Checking) {
        notice.asked = Some(result);
    }
    if result == Asked::UpToDate {
        if matches!(
            notice.shown,
            Some(Shown::Fetching { .. } | Shown::Failed { .. } | Shown::Available { .. })
        ) {
            notice.shown = None;
            notice.offered = None;
            notice.clear_transfer();
        }
    } else if let Some(Shown::Fetching {
        version,
        page,
        stage: Fetch::Downloading,
    }) = notice.shown.clone()
    {
        notice.show(Shown::Failed {
            version,
            page,
            reason: "release check failed".to_owned(),
            fault: Fault::Other,
        });
    }
}

/// A check's end into the notice: what it found, and how the check the
/// player asked for went. A failed download is said as one, and the next
/// check tries it again.
pub(crate) fn finish(notice: &mut UpdateNotice, outcome: Outcome) {
    let asked = notice.asked == Some(Asked::Checking);
    let mut paused = None;
    let found = match outcome {
        // Not there for this platform yet: awaited, and nothing to offer.
        Outcome::UpToDate | Outcome::Preparing { .. } => return no_offer(notice, Asked::UpToDate),
        Outcome::Unknown(why) => {
            info!("updates: could not check: {why}");
            return no_offer(notice, Asked::Failed);
        }
        Outcome::Staged { version, page } => {
            info!("updates: {version} is staged and installs on exit");
            Shown::Ready { version, page }
        }
        Outcome::Paused {
            version,
            page,
            received,
            total,
        }
        | Outcome::Available {
            version,
            page,
            why: Manual::Interrupted(Interrupt::Paused { received, total }),
        } => {
            info!("updates: {version} paused ({received}/{total} bytes)");
            notice.retry = None;
            paused = Some((received, total));
            Shown::Fetching {
                version,
                page,
                stage: Fetch::Paused,
            }
        }
        Outcome::Cancelled { version, page }
        | Outcome::Available {
            version,
            page,
            why: Manual::Interrupted(Interrupt::Cancelled),
        } => {
            info!("updates: {version} download cancelled");
            Shown::Available {
                version,
                page,
                why: Why::Cancelled,
            }
        }
        Outcome::Available {
            version,
            page,
            why: Manual::NoSpace { need, free },
        } => {
            warn!("updates: {version} needs {need} bytes free, only {free} free");
            Shown::Failed {
                version,
                page,
                reason: format!("not enough space ({free} free, {need} needed)"),
                fault: Fault::Disk { need, free },
            }
        }
        Outcome::Available {
            version,
            page,
            why: Manual::Download(reason),
        } => {
            warn!("updates: {version} did not download: {reason}");
            let fault = Fault::of_reason(&reason);
            Shown::Failed {
                version,
                page,
                reason,
                fault,
            }
        }
        Outcome::Available { version, page, why } => {
            info!("updates: {version} is available, not installed: {why:?}");
            Shown::Available {
                version,
                page,
                why: why_of(&why),
            }
        }
    };
    if asked {
        notice.asked = Some(Asked::Found);
    }
    notice.show(found);
    if let Some((received, total)) = paused {
        let progress = notice.progress.get_or_insert_default();
        progress.received = received;
        progress.total = total;
        progress.rate = None;
        progress.left = None;
    }
}

fn why_of(manual: &Manual) -> Why {
    match manual {
        Manual::Off => Why::Off,
        Manual::DevBuild => Why::DevBuild,
        Manual::NotWritable(_) | Manual::Unplaceable(Unplaceable::ReadOnly) => Why::Folder,
        Manual::Unplaceable(Unplaceable::Translocated) => Why::MoveApp,
        Manual::Unsigned | Manual::NotOurs(_) => Why::NotVerified,
        Manual::Interrupted(Interrupt::Cancelled) => Why::Cancelled,
        Manual::NoArchive
        | Manual::Unplaceable(_)
        | Manual::FailedBefore(_)
        | Manual::Download(_)
        | Manual::NoSpace { .. }
        | Manual::Interrupted(_) => Why::Other,
    }
}

/// When the program ends: stops the thread, then installs a staged update
/// if this device lets it and this is not a development build.
///
/// A `Drop` and not a system reading [`AppExit`], because on macOS "Quit"
/// (⌘Q, the menu, the Dock) never sends one: macOS ends the process from
/// `applicationWillTerminate`, and all winit lets Bevy do first is clear its
/// world (`bevy_winit`'s `exiting`), which drops this resource. Closing the
/// window drops it the same way, once the event loop has ended. Seen in the
/// live check of 27.09.2026, where ⌘Q left the update staged. The window is
/// gone by then; nothing of the installation is read after this.
impl Drop for Updater {
    fn drop(&mut self) {
        if std::thread::panicking() {
            // A crash installs nothing; the next exit will.
            return;
        }
        if let Ok(mut service) = self.service.lock()
            && let Some(service) = service.take()
        {
            service.quit();
        }
        let Some(install) = &self.install else {
            return;
        };
        let allowed =
            self.allowed.load(Ordering::Relaxed) && !self.deferred.load(Ordering::Relaxed);
        let waits = self.games.at_exit();
        if let Some(outcome) = exit_with(install, &self.version, allowed, self.dev, waits) {
            info!("updates: {outcome}");
        }
    }
}

/// How long an exit waits for the folder of a download that was told to stop.
const LETS_GO: Duration = Duration::from_millis(1500);

/// What the exit does, apart from Bevy: installs what is staged, if it may and
/// no game `waits` for this version to come back. Returns what to log, `None`
/// when nothing was staged.
pub(crate) fn exit_with(
    install: &Install,
    from: &str,
    allowed: bool,
    dev: bool,
    waits: bool,
) -> Option<String> {
    let staged = apply::staged(install)?;
    if dev {
        return Some(format!(
            "{} is staged; a development build never installs it",
            staged.version
        ));
    }
    if !allowed {
        return Some(format!(
            "{} is staged; automatic updates are off",
            staged.version
        ));
    }
    if waits {
        return Some(format!(
            "{} is staged; it waits for a game that still runs",
            staged.version
        ));
    }
    // A download of a still newer one was just told to stop. What does not let
    // go of the folder by then (an unpacking) leaves it for the next exit.
    let until = Instant::now() + LETS_GO;
    let mut installed = launch::activate(install, from);
    while Instant::now() < until
        && installed
            .as_ref()
            .is_err_and(|err| err.kind() == std::io::ErrorKind::WouldBlock)
    {
        std::thread::sleep(Duration::from_millis(50));
        installed = launch::activate(install, from);
    }
    Some(match installed {
        Ok(version) => format!("installed {version}; it starts next time"),
        Err(err) => format!("did not install {}: {err}", staged.version),
    })
}

/// What the launcher said about the place, as `place_of` needs it.
pub(crate) struct Seen {
    pub writable: bool,
    pub blocked: Option<Blocked>,
    pub translocated: bool,
}

impl Seen {
    fn of(lease: &launch::ClientLease) -> Self {
        Self {
            writable: lease.writable(),
            blocked: lease.blocked().cloned(),
            translocated: lease.translocated(),
        }
    }
}

/// What the face says about where the app lies, and the moves it offers:
/// on macOS, from a bundle, when installing is off where it lies or macOS
/// translocates it. `/Applications` is offered too where this user may
/// write it (`system_writable`, asked only then). A runtime the launcher
/// did not start (`None`) has nothing to say.
pub(crate) fn place_of(
    seen: Option<&Seen>,
    movable: bool,
    system_writable: impl FnOnce() -> bool,
) -> UpdatePlace {
    let mut place = UpdatePlace::default();
    let Some(seen) = seen else {
        return place;
    };
    if let Some(Blocked::ReadOnly { folder, error }) = &seen.blocked {
        place.read_only = Some((folder.display().to_string(), error.clone()));
    }
    place.translocated = seen.translocated || seen.blocked == Some(Blocked::Translocated);
    if movable && (!seen.writable || place.translocated) {
        place.moves.push(MoveTo::Home);
        if system_writable() {
            place.moves.push(MoveTo::System);
        }
    }
    place
}

/// Where the move's marker is kept, beside the settings: the copy reads it
/// at its first start to offer the old one to the Trash.
const MOVED_FILE: &str = "moved.json";

/// What the move needs to know about this process.
#[derive(Resource)]
pub(crate) struct Mover {
    /// Where the old copy goes: the system's Trash, a fake in tests.
    pub trash: Box<dyn Trash + Send + Sync>,
    /// The bundle this runtime runs from: the original package (perhaps a
    /// translocation mount of it) or the update generation the launcher
    /// selected, which is a complete release bundle of the newest version.
    pub source: Option<PathBuf>,
    /// The original package, where it lies (never a mount), if known.
    pub original: Option<PathBuf>,
    /// The player's home.
    pub home: Option<PathBuf>,
}

impl Mover {
    /// The package this process belongs to, to compare with a marker.
    fn here(&self) -> Option<PathBuf> {
        self.original.clone().or_else(|| self.source.clone())
    }

    /// Copies the running bundle to `to`, under the original's name.
    fn copy(&self, to: MoveTo) -> Result<PathBuf, String> {
        let source = self
            .source
            .as_ref()
            .ok_or("Baylee is not running from an app bundle")?;
        let home = self.home.as_ref().ok_or("no home folder")?;
        let name = self
            .original
            .as_deref()
            .and_then(Path::file_name)
            .map_or_else(
                || "Baylee.app".to_owned(),
                |n| n.to_string_lossy().into_owned(),
            );
        let folder = destination(to).folder(home);
        relocate::copy_bundle(source, &folder, &name).map_err(|err| err.to_string())
    }
}

fn destination(to: MoveTo) -> Destination {
    match to {
        MoveTo::Home => Destination::Home,
        MoveTo::System => Destination::System,
    }
}

/// The old copy to offer to the Trash, if the marker names this package as
/// the copy and the old one is still there; a stale marker is removed.
fn moved_here(here: Option<&Path>) -> Option<(String, String)> {
    let text = crate::settings::store::read_named(MOVED_FILE)?;
    let moved: Moved = serde_json::from_str(&text).ok()?;
    let same = |a: &Path, b: &Path| {
        std::fs::canonicalize(a)
            .ok()
            .zip(std::fs::canonicalize(b).ok())
            .is_some_and(|(a, b)| a == b)
    };
    if !here.is_some_and(|here| same(here, &moved.to)) {
        // The old copy is running again, or something else: ask the copy.
        return None;
    }
    if std::fs::symlink_metadata(&moved.from).is_err() {
        crate::settings::store::remove_named(MOVED_FILE);
        return None;
    }
    Some((
        moved.to.display().to_string(),
        moved.from.display().to_string(),
    ))
}

/// Answers the move's buttons: copy, start the copy and quit; or put the
/// old copy in the Trash; or keep it. Synchronous: in the live check of
/// 06.10.2026 the whole move of the 142 MB bundle out of a translocation
/// mount (a real copy, not a clone), signature check included, took 0.28 s.
fn relocate_on_request(
    mut requests: MessageReader<UpdateRequest>,
    mut place: ResMut<UpdatePlace>,
    mover: Res<Mover>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    mut exit: MessageWriter<AppExit>,
) {
    let lang = settings.map_or(Lang::En, |s| Lang::of(&s.lang));
    for request in requests.read() {
        match request {
            UpdateRequest::Move(to) => {
                let copied = mover.copy(*to);
                let started = copied.and_then(|copy| {
                    if let Some(from) = &mover.original {
                        let moved = Moved {
                            from: from.clone(),
                            to: copy.clone(),
                        };
                        if let Ok(text) = serde_json::to_string_pretty(&moved) {
                            crate::settings::store::write_named(MOVED_FILE, &text);
                        }
                    }
                    relocate::relaunch(&copy).map_err(|err| {
                        format!("{} was made, but did not start ({err})", copy.display())
                    })
                });
                match started {
                    Ok(()) => {
                        info!("updates: moved; the copy is starting, this one quits");
                        exit.write(AppExit::Success);
                    }
                    Err(why) => {
                        warn!("updates: move failed: {why}");
                        place.failed = Some(Phrase::UpdateMoveFailed.fill(lang, &[&why]));
                    }
                }
            }
            UpdateRequest::TrashOld => {
                let Some((_, old)) = place.moved.clone() else {
                    continue;
                };
                match mover.trash.trash(Path::new(&old)) {
                    Ok(at) => {
                        info!("updates: the old copy is in the Trash: {}", at.display());
                        crate::settings::store::remove_named(MOVED_FILE);
                        place.moved = None;
                        place.failed = None;
                    }
                    Err(err) => {
                        place.failed =
                            Some(Phrase::UpdateTrashFailed.fill(lang, &[&err.to_string()]));
                    }
                }
            }
            UpdateRequest::KeepOld => {
                crate::settings::store::remove_named(MOVED_FILE);
                place.moved = None;
                place.failed = None;
            }
            UpdateRequest::CheckNow
            | UpdateRequest::Prefs(_)
            | UpdateRequest::RestartNow
            | UpdateRequest::Pause
            | UpdateRequest::Resume
            | UpdateRequest::Cancel
            | UpdateRequest::Hint(_)
            | UpdateRequest::Defer => {}
        }
    }
}

#[cfg(test)]
mod tests;
