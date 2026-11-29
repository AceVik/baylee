//! The updater's own thread: when to check, and what it says while it does.
//!
//! The client starts one [`Service`] and reads its [`Report`]s from a
//! channel, so a check (a request, a 150 MB download, a signature over all
//! of it, the unpacking) never runs on the client's frame. It checks once at
//! start and then every [`EVERY`], and whenever the player presses "Check
//! for updates" ([`Command::CheckNow`]). Every check begins with
//! [`Report::Checking`], says how far staging a newer release has got
//! ([`Report::Stage`], a few times a second while it downloads), and ends
//! with [`Report::Done`].
//!
//! With automatic checks off ([`Settings::check`]) it makes **no request at
//! all** until the player asks for one: not at start, not every six hours.
//! That is the privacy promise `docs/privacy.md` makes, and
//! `tests/end_to_end.rs` counts the requests a stub server receives to hold
//! it.
//!
//! **Pause, resume, cancel.** [`Command::Pause`] stops a download under way
//! at once (the door sets the shared [`Control`] before the command is even
//! read) and keeps what has arrived; [`Command::Cancel`] stops it and throws
//! that away. Either holds the thread: no check of its own starts until
//! [`Command::Resume`] (or [`Command::CheckNow`]) releases it, and a resumed
//! download continues where it stopped.

use crate::apply::Install;
use crate::check::{self, Checker, Context, Manual, Outcome};
use crate::download::Control;
use crate::progress::Stage;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

/// How often a running client checks.
pub const EVERY: Duration = Duration::from_hours(6);

/// What the player chose, per device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    /// Ask GitHub at start and every six hours. Off: never, unless asked.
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    /// Check now, whatever [`Settings::check`] says: the player asked. A
    /// paused or cancelled download is released by it.
    CheckNow,
    /// The player changed a setting.
    Settings(Settings),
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
}

impl Report {
    /// The check's end, if this is it.
    #[must_use]
    pub fn outcome(self) -> Option<Outcome> {
        match self {
            Self::Done(outcome) => Some(outcome),
            Self::Checking { .. } | Self::Stage(_) => None,
        }
    }
}

/// The running thread's door.
pub struct Service {
    commands: Sender<Command>,
    control: Arc<Control>,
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
        every: Duration,
    ) -> std::io::Result<Self> {
        let version = context.current.to_string();
        Self::start_with(
            move |control| Checker::with_control(api, &version, control),
            context,
            settings,
            dev,
            every,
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
        every: Duration,
    ) -> std::io::Result<Self> {
        let (commands, inbox) = mpsc::channel();
        let (answers, reports) = mpsc::channel();
        let control = Arc::new(Control::default());
        let shared = Arc::clone(&control);
        std::thread::Builder::new()
            .name("baylee-update".into())
            .spawn(move || {
                let mut checker = checker(Arc::clone(&shared));
                run(
                    &mut checker,
                    &shared,
                    context,
                    settings,
                    dev,
                    every,
                    &inbox,
                    &answers,
                );
            })?;
        Ok(Self {
            commands,
            control,
            reports,
        })
    }

    /// Tells the thread something. Ignored once it has stopped. A pause or
    /// a cancel reaches a download under way at once, before the thread
    /// reads its commands.
    pub fn send(&self, command: Command) {
        match command {
            Command::Pause => self.control.pause(),
            Command::Cancel => self.control.cancel(),
            Command::Resume | Command::CheckNow => self.control.run(),
            Command::Settings(_) => {}
        }
        let _ = self.commands.send(command);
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

#[allow(clippy::too_many_arguments)] // the thread's whole world, handed over once
fn run(
    checker: &mut Checker,
    control: &Control,
    mut context: Context,
    mut settings: Settings,
    dev: bool,
    every: Duration,
    inbox: &Receiver<Command>,
    answers: &Sender<Report>,
) {
    let mut due = settings.check;
    let mut held: Option<Held> = None;
    checker.set_parallel(settings.parallel);
    loop {
        if due && held.is_none() {
            context.installs = installs(settings, dev);
            if answers
                .send(Report::Checking { at: Instant::now() })
                .is_err()
            {
                return;
            }
            // A client that has gone stops a download in the middle.
            let outcome = checker.run_reporting(&context, &mut |stage| {
                answers.send(Report::Stage(stage)).is_ok()
            });
            match outcome {
                Outcome::Paused { .. } => held = Some(Held::Paused),
                Outcome::Cancelled { .. } => held = Some(Held::Cancelled),
                _ => {}
            }
            if answers.send(Report::Done(outcome)).is_err() {
                return;
            }
        }
        due = match inbox.recv_timeout(every) {
            Ok(Command::CheckNow | Command::Resume) => {
                held = None;
                control.run();
                true
            }
            Ok(Command::Settings(next)) => {
                settings = next;
                checker.set_parallel(settings.parallel);
                false
            }
            Ok(Command::Pause) => {
                held.get_or_insert(Held::Paused);
                false
            }
            Ok(Command::Cancel) => {
                // A paused download's part goes; one under way removed its
                // own as it stopped.
                if let Ok(install) = &context.install {
                    discard(install);
                }
                held = Some(Held::Cancelled);
                false
            }
            Err(RecvTimeoutError::Timeout) => settings.check,
            Err(RecvTimeoutError::Disconnected) => return,
        };
    }
}

fn discard(install: &Install) {
    check::discard_partial(install);
}
