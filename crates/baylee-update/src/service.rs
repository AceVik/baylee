//! The updater's own thread: when to check, and what it says while it does.
//!
//! The client starts one [`Service`] and reads its [`Report`]s from a
//! channel, so a check (a request, a 150 MB download, a signature over all
//! of it, the unpacking) never runs on the client's frame. It checks once at
//! start and then at the pace of a [`Schedule`]: every hour, soon and often
//! while a gateway's word ([`Command::Hint`]) says that a release is coming,
//! and whenever the player presses "Check for updates"
//! ([`Command::CheckNow`]). [`Report::Expecting`] says which release is
//! awaited. Every check begins with
//! [`Report::Checking`], says how far staging a newer release has got
//! ([`Report::Stage`], a few times a second while it downloads), and ends
//! with [`Report::Done`].
//!
//! With automatic checks off ([`Settings::check`]) it makes **no request at
//! all** until the player asks for one: not at start, not every hour, not when
//! a gateway names a version.
//! That is the privacy promise `docs/privacy.md` makes, and
//! `tests/end_to_end.rs` counts the requests a stub server receives to hold
//! it.
//!
//! **Pause, resume, cancel.** [`Command::Pause`] stops a download under way
//! at once (the door sets the shared [`Control`] before the command is even
//! read) and keeps what has arrived; [`Command::Cancel`] stops it and throws
//! that away. Either holds the thread: no check of its own starts until
//! [`Command::Resume`] (or [`Command::CheckNow`]) releases it, and a resumed
//! download continues where it stopped. A switch set during a download is
//! heard at once as well: checking or installing switched off stops it, one
//! connection instead of several lets the others end with what they fetch.

use crate::apply::Install;
use crate::check::{self, Checker, Context, Manual, Outcome};
use crate::download::{Control, Manners};
use crate::pace::{self, Look, Pace, Schedule};
use crate::progress::Stage;
use semver::Version;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

/// What the player chose, per device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    /// Ask GitHub at start and at the pace of a [`Schedule`]. Off: never, unless asked.
    pub check: bool,
    /// Download and install a newer release by itself. Off: the notice
    /// only links to it.
    pub install: bool,
    /// Share a large download between several connections where the
    /// server allows it. Off: one connection.
    pub parallel: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            check: true,
            install: true,
            parallel: true,
        }
    }
}

/// What the client can tell the thread.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    /// Check now, whatever [`Settings::check`] says: the player asked. A
    /// paused or cancelled download is released by it.
    CheckNow,
    /// The player changed a setting.
    Settings(Settings),
    /// The gateway knows of this version. Only a reason to look, and none at
    /// all with [`Settings::check`] off; a paused or cancelled download stays
    /// so.
    Hint(Version),
    /// Wake a staging worker when a table opens or the lobby returns.
    Activity,
    /// Stop the download under way, keeping what has arrived, and start
    /// none until [`Command::Resume`].
    Pause,
    /// Continue a paused download (or one cancelled, from nothing): check
    /// now.
    Resume,
    /// Stop the download under way and throw away what has arrived; start
    /// none until [`Command::Resume`].
    Cancel,
}

/// What the thread says, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Report {
    /// A check begins: its request for the releases leaves now (unless
    /// GitHub's limit is still spent). `at` is when, so a client can say
    /// how soon after its own start it asked.
    Checking {
        /// When the request was made.
        at: Instant,
    },
    /// How far staging a newer release has got.
    Stage(Stage),
    /// The check's end.
    Done(Outcome),
    /// Which release is awaited from now on: named by a gateway, or seen
    /// without this platform's package. Said when it changes.
    Expecting(Option<String>),
}

impl Report {
    /// The check's end, if this is it.
    #[must_use]
    pub fn outcome(self) -> Option<Outcome> {
        match self {
            Self::Done(outcome) => Some(outcome),
            Self::Checking { .. } | Self::Stage(_) | Self::Expecting(_) => None,
        }
    }
}

/// The running thread's door.
pub struct Service {
    commands: Sender<Command>,
    control: Arc<Control>,
    staging: bool,
    /// The switches as last set, to see which of them is switched.
    settings: Mutex<Settings>,
    /// Everything the thread says, in order.
    pub reports: Receiver<Report>,
}

impl Service {
    /// Starts the thread. `dev` is a development build, which checks and
    /// never installs.
    ///
    /// # Errors
    ///
    /// When the system refuses a thread.
    pub fn start(
        api: String,
        context: Context,
        settings: Settings,
        dev: bool,
        pace: Pace,
    ) -> std::io::Result<Self> {
        let version = context.current.to_string();
        Self::start_with(
            move |control| Checker::with_control(api, &version, control),
            context,
            settings,
            dev,
            pace,
        )
    }

    /// [`Self::start`] with a checker of the caller's making (a test tunes
    /// its pauses), given the control the door shares.
    ///
    /// # Errors
    ///
    /// When the system refuses a thread.
    pub fn start_with(
        checker: impl FnOnce(Arc<Control>) -> Checker + Send + 'static,
        context: Context,
        settings: Settings,
        dev: bool,
        pace: Pace,
    ) -> std::io::Result<Self> {
        Self::spawn(checker, context, settings, dev, pace, None)
    }

    /// Check only the pinned staging inventory. A table holds requests,
    /// including one the player asked for, until the lobby returns.
    ///
    /// # Errors
    /// When the system refuses a thread.
    pub fn staging(
        pin: crate::staging::Pin,
        context: Context,
        settings: Settings,
        dev: bool,
        seated: bool,
    ) -> std::io::Result<Self> {
        let version = context.current.to_string();
        Self::spawn(
            move |control| Checker::staging(pin, &version, control),
            context,
            settings,
            dev,
            Pace::default(),
            Some(seated),
        )
    }

    pub(crate) fn spawn(
        checker: impl FnOnce(Arc<Control>) -> Checker + Send + 'static,
        context: Context,
        settings: Settings,
        dev: bool,
        pace: Pace,
        staging: Option<bool>,
    ) -> std::io::Result<Self> {
        let (commands, inbox) = mpsc::channel();
        let (answers, reports) = mpsc::channel();
        let control = Arc::new(Control::default());
        if staging == Some(true) {
            control.behave(Manners::Hold);
        }
        let shared = Arc::clone(&control);
        std::thread::Builder::new()
            .name("baylee-update".into())
            .spawn(move || {
                crate::aside::step_aside();
                let mut checker = checker(Arc::clone(&shared));
                Worker {
                    schedule: Schedule::new(context.current.clone(), pace),
                    checker: &mut checker,
                    context,
                    settings,
                    dev,
                    held: None,
                    asked: false,
                    heard: None,
                    said: None,
                    answers: &answers,
                }
                .run(&shared, &inbox);
            })?;
        Ok(Self {
            commands,
            control,
            staging: staging.is_some(),
            settings: Mutex::new(settings),
            reports,
        })
    }

    /// Tells the thread something. Ignored once it has stopped. A pause, a
    /// cancel and a switch reach a download under way at once, before the
    /// thread reads its commands.
    pub fn send(&self, command: Command) {
        match command {
            Command::Pause => self.control.pause(),
            Command::Cancel => self.control.cancel(),
            Command::Resume | Command::CheckNow => self.control.run(),
            Command::Settings(next) => self.switch(next),
            Command::Hint(_) | Command::Activity => {}
        }
        let _ = self.commands.send(command);
    }

    /// What a switch means for a download under way. One the player asked for
    /// with checking off goes on until something is switched off again.
    fn switch(&self, next: Settings) {
        let mut settings = self.settings.lock().unwrap_or_else(PoisonError::into_inner);
        let was = std::mem::replace(&mut *settings, next);
        self.control.share(next.parallel);
        if (was.check && !next.check) || (was.install && !next.install) {
            self.control.switch(true);
        } else if next.check && next.install {
            self.control.switch(false);
        }
    }

    /// How a download behaves towards a game that is on: at once, one under
    /// way included.
    pub fn behave(&self, manners: Manners) {
        let manners = if self.staging && manners != Manners::Free {
            Manners::Hold
        } else {
            manners
        };
        if self.control.manners() != manners {
            self.control.behave(manners);
            if self.staging {
                self.send(Command::Activity);
            }
        }
    }

    /// Ends the thread, for a client that quits. A download under way stops
    /// within a moment, as if paused: what arrived stays, and the folder is
    /// free for the exit to install an older package that lies there.
    pub fn quit(self) {
        self.control.pause();
    }
}

fn installs(settings: Settings, dev: bool) -> Result<(), Manual> {
    if dev {
        Err(Manual::DevBuild)
    } else if settings.install {
        Ok(())
    } else {
        Err(Manual::Off)
    }
}

/// Why the thread starts no check of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Held {
    /// A download was paused: its part waits for a resume.
    Paused,
    /// A download was cancelled.
    Cancelled,
}

/// The thread's whole world.
struct Worker<'a> {
    checker: &'a mut Checker,
    context: Context,
    settings: Settings,
    dev: bool,
    schedule: Schedule,
    held: Option<Held>,
    /// The next look is the player's own.
    asked: bool,
    /// The last version a gateway named, for when checking is switched on.
    heard: Option<Version>,
    /// What was last said to be awaited.
    said: Option<String>,
    answers: &'a Sender<Report>,
}

impl Worker<'_> {
    /// Checks and waits until the door is gone.
    fn run(mut self, control: &Control, inbox: &Receiver<Command>) {
        self.checker.set_parallel(self.settings.parallel);
        let mut due = self.settings.check.then(Instant::now);
        loop {
            let playing = self.checker.is_staging() && control.manners() != Manners::Free;
            let wait = match due.filter(|_| self.held.is_none() && !playing) {
                Some(at) => at.saturating_duration_since(Instant::now()),
                // Nothing to do before the player says something.
                None => Duration::MAX,
            };
            if wait.is_zero() {
                if self.look().is_none() {
                    return;
                }
                due = self.settings.check.then(|| self.next());
                continue;
            }
            match inbox.recv_timeout(wait) {
                Ok(Command::CheckNow | Command::Resume) => {
                    self.held = None;
                    self.asked = true;
                    control.run();
                    due = Some(Instant::now());
                }
                Ok(Command::Settings(next)) => {
                    let was = std::mem::replace(&mut self.settings, next);
                    self.checker.set_parallel(next.parallel);
                    if !next.check {
                        self.schedule.forget();
                        due = None;
                    } else if next.install && !was.install {
                        // What was only a link is fetched now.
                        due = Some(self.at_once());
                    } else if !was.check {
                        due = Some(self.next());
                        if self.heed() {
                            due = Some(self.at_once());
                        }
                    }
                }
                Ok(Command::Hint(version)) if self.checker.is_staging() => {
                    if self.settings.check && self.new_build(&version) {
                        self.heard = Some(version);
                        due = Some(Instant::now());
                    }
                }
                Ok(Command::Hint(version)) => {
                    self.heard = Some(version);
                    if self.settings.check && self.heed() {
                        due = Some(self.at_once());
                    }
                }
                Ok(Command::Pause) => {
                    self.held.get_or_insert(Held::Paused);
                }
                Ok(Command::Cancel) => {
                    // A paused download's part goes; one under way removed
                    // its own as it stopped.
                    if let Ok(install) = &self.context.install {
                        discard(install);
                    }
                    self.held = Some(Held::Cancelled);
                }
                Ok(Command::Activity) | Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
            if self.say_what_is_awaited().is_none() {
                return;
            }
        }
    }

    /// One check, begun and ended. `None` once nobody listens.
    fn look(&mut self) -> Option<()> {
        self.context.installs = installs(self.settings, self.dev);
        self.checker.insist(std::mem::take(&mut self.asked));
        let begun = Report::Checking { at: Instant::now() };
        self.answers.send(begun).ok()?;
        // A client that has gone stops a download in the middle.
        let answers = self.answers;
        let outcome = self.checker.run_reporting(&self.context, &mut |stage| {
            answers.send(Report::Stage(stage)).is_ok()
        });
        let now = Instant::now();
        self.schedule.looked(look_of(&outcome), now);
        match &outcome {
            Outcome::Paused { .. } => self.held = Some(Held::Paused),
            Outcome::Cancelled { .. } => self.held = Some(Held::Cancelled),
            // The release itself says that this platform's package follows.
            Outcome::Preparing { version } if self.settings.check => {
                if let Ok(version) = Version::parse(version) {
                    self.schedule.hint(&version, now);
                }
            }
            _ => {}
        }
        self.say_what_is_awaited()?;
        self.answers.send(Report::Done(outcome)).ok()
    }

    /// Takes the last hint to the schedule; whether to look at once.
    fn heed(&mut self) -> bool {
        if self.checker.is_staging() {
            return true;
        }
        self.heard
            .as_ref()
            .is_some_and(|version| self.schedule.hint(version, Instant::now()))
    }

    /// Now, or as soon as GitHub takes a request again and this client has not
    /// made its share of them.
    fn at_once(&self) -> Instant {
        let now = Instant::now();
        if self.checker.is_staging() {
            return now;
        }
        let held = self.checker.held().unwrap_or_default();
        now + held.max(self.schedule.spared(now))
    }

    fn next(&mut self) -> Instant {
        let now = Instant::now();
        if self.checker.is_staging() {
            return now + Duration::from_mins(2);
        }
        now + self.schedule.wait(now, pace::chance(), self.checker.held())
    }

    fn new_build(&self, version: &Version) -> bool {
        let number = |v: &Version| crate::staging::build(&v.to_string()).map(|(n, _)| n);
        number(version) > number(&self.context.current)
            && number(version) > self.heard.as_ref().and_then(number)
    }

    fn say_what_is_awaited(&mut self) -> Option<()> {
        let awaited = self.schedule.expected(Instant::now());
        if awaited != self.said {
            self.said.clone_from(&awaited);
            self.answers.send(Report::Expecting(awaited)).ok()?;
        }
        Some(())
    }
}

/// What a check's end means for the next one. A refused archive and one there
/// was no room for are the checker's to remember: looking costs no download.
fn look_of(outcome: &Outcome) -> Look<'_> {
    match outcome {
        Outcome::UpToDate | Outcome::Preparing { .. } | Outcome::Unknown(_) => Look::Nothing,
        Outcome::Available { version, why, .. } => match why {
            Manual::Download(_) => Look::Broken(version),
            _ => Look::Found(version),
        },
        Outcome::Staged { version, .. }
        | Outcome::Paused { version, .. }
        | Outcome::Cancelled { version, .. } => Look::Found(version),
    }
}

fn discard(install: &Install) {
    check::discard_partial(install);
}
