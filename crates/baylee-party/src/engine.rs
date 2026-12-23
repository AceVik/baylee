//! A table's engine as its owner sees it: a child process on two pipes, held to
//! a time and memory budget, killed and reaped whatever happens.

use crate::party::Event;
use crate::pipe;
use crate::queue::Queue;
use baylee_party_wire::table::{Engine as Identity, FromTable, MESSAGE_BYTES, Message, ToTable};
use baylee_worker::{Budget, Limits};
use std::io;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::process::{Child, Command};
use tokio::sync::{mpsc, oneshot};
use uuid::Uuid;

/// What may wait for an engine that is busy. Every deck of a full party fits
/// several times; an engine this far behind does not come back.
const WAITING: usize = 64 * 1024 * 1024;

/// Players' frames on their way to one table. Whoever sends more waits.
const FRAMES: usize = 64;

/// What an engine gets of our surroundings: where the system and its temporary
/// files are. Whatever else stands there is no business of a process that reads
/// what guests send.
const SURROUNDINGS: [&str; 5] = ["SystemRoot", "windir", "TEMP", "TMP", "TMPDIR"];

/// Held while a child is started and while a connection is taken. On Windows a
/// child gets every socket that is not marked yet, and between taking a
/// connection and marking it there is a moment.
static STARTING: Mutex<()> = Mutex::new(());

/// Does `work` while no child is being started.
pub(crate) fn without_a_child<T>(work: impl FnOnce() -> T) -> T {
    let _held = STARTING.lock().unwrap_or_else(PoisonError::into_inner);
    work()
}

/// A started engine: its pipes, and the process when it is one.
pub struct Started {
    /// Where messages to it are written.
    pub input: Box<dyn AsyncWrite + Send + Unpin>,
    /// Where its messages are read.
    pub output: Box<dyn AsyncRead + Send + Unpin>,
    /// The process, which is held to the budget and killed at the end.
    pub child: Option<Child>,
}

/// Where a party gets an engine for a table.
pub trait Engines: Send + 'static {
    /// Starts one.
    ///
    /// # Errors
    /// When it does not start. The table is broken then, and the party goes on.
    fn start(&self) -> io::Result<Started>;
}

/// The engine that is shipped with the client.
#[derive(Debug)]
pub struct Program(PathBuf);

impl Program {
    /// The program at this path.
    #[must_use]
    pub const fn at(path: PathBuf) -> Self {
        Self(path)
    }

    /// The one beside this program.
    ///
    /// # Errors
    /// When the system does not say where this program is.
    pub fn beside_this_one() -> io::Result<Self> {
        let name = format!("baylee-engine-local{}", std::env::consts::EXE_SUFFIX);
        Ok(Self(std::env::current_exe()?.with_file_name(name)))
    }
}

impl Engines for Program {
    fn start(&self) -> io::Result<Started> {
        let mut command = Command::new(&self.0);
        #[cfg(windows)]
        {
            // It speaks over its pipes and has no window.
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        let surroundings = SURROUNDINGS
            .into_iter()
            .filter_map(|name| Some((name, std::env::var_os(name)?)));
        command
            .arg("table")
            .env_clear()
            .envs(surroundings)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true);
        let mut child = without_a_child(|| command.spawn())?;
        // Taken out: waiting for a child that still holds its input closes it.
        let (Some(input), Some(output)) = (child.stdin.take(), child.stdout.take()) else {
            return Err(io::ErrorKind::BrokenPipe.into());
        };
        Ok(Started {
            input: Box::new(input),
            output: Box::new(output),
            child: Some(child),
        })
    }
}

/// A running engine. Dropping it ends the process.
#[derive(Debug)]
pub(crate) struct Engine {
    said: Queue,
    /// Where a seated player's connection puts their frames.
    pub frames: mpsc::Sender<Message<ToTable>>,
    _stop: oneshot::Sender<()>,
}

/// The other half, for the task that owns the process.
pub(crate) struct Owned {
    table: Uuid,
    said: Queue,
    frames: mpsc::Receiver<Message<ToTable>>,
    stop: oneshot::Receiver<()>,
}

impl Engine {
    /// A handle, and what [`Owned::run`] needs to serve it.
    pub fn new(table: Uuid) -> (Self, Owned) {
        let said = Queue::new(WAITING);
        let (frames, incoming) = mpsc::channel(FRAMES);
        let (stop, stopped) = oneshot::channel();
        (
            Self {
                said: said.clone(),
                frames,
                _stop: stop,
            },
            Owned {
                table,
                said,
                frames: incoming,
                stop: stopped,
            },
        )
    }

    /// Says something to it. `false`: it does not listen any more.
    pub fn say(&self, said: ToTable) -> bool {
        Message::Said(said)
            .write()
            .is_ok_and(|message| self.said.put(message))
    }
}

impl Owned {
    /// Runs the engine until it ends, fails, breaks its budget or is not wanted
    /// any more, and tells the party.
    pub async fn run(
        self,
        started: io::Result<Started>,
        events: mpsc::Sender<Event>,
        limits: Limits,
    ) {
        let table = self.table;
        if let Ok(started) = started {
            self.own(started, &events, limits).await;
        }
        let _ = events.send(Event::EngineGone { table }).await;
    }

    async fn own(self, started: Started, events: &mpsc::Sender<Event>, limits: Limits) {
        let Self {
            table,
            said,
            frames,
            stop,
        } = self;
        let Started {
            input,
            output,
            mut child,
        } = started;
        let born = Instant::now();
        let budget = Mutex::new(Budget::new(limits, Duration::ZERO));
        let pid = child.as_ref().and_then(Child::id);
        let watched = async {
            match pid {
                Some(pid) => {
                    baylee_worker::watch(pid, &budget, born).await;
                }
                None => std::future::pending().await,
            }
        };
        tokio::select! {
            _ = stop => {}
            _ = write(input, &said, frames) => {}
            // Its end is where its output ends, not where the process does:
            // the last thing it said may still be in the pipe.
            _ = read(output, table, events, &budget, born) => {}
            () = watched => {}
        }
        said.finish();
        if let Some(child) = &mut child {
            // Only this child is signalled, never a number somebody else got.
            let _ = child.start_kill();
            let _ = child.wait().await;
        }
    }
}

/// Which engine this program plays with.
pub(crate) fn expected() -> Identity {
    Identity::new(baylee_view::VIEW_VERSION, baylee_build::engine())
}

async fn write(
    mut pipe: Box<dyn AsyncWrite + Send + Unpin>,
    said: &Queue,
    mut frames: mpsc::Receiver<Message<ToTable>>,
) -> io::Result<()> {
    let broken = |_| io::ErrorKind::InvalidData;
    let hello = Message::Said(ToTable::Hello(expected()));
    pipe::write(&mut pipe, &hello.write().map_err(broken)?).await?;
    loop {
        let message = tokio::select! {
            // A player is announced before their first frame.
            biased;
            said = said.next() => match said {
                Some(message) => message,
                None => return Ok(()),
            },
            Some(frame) = frames.recv() => frame.write().map_err(broken)?,
        };
        pipe::write(&mut pipe, &message).await?;
    }
}

async fn read(
    mut pipe: Box<dyn AsyncRead + Send + Unpin>,
    table: Uuid,
    events: &mpsc::Sender<Event>,
    budget: &Mutex<Budget>,
    born: Instant,
) -> io::Result<()> {
    let broken = || io::Error::from(io::ErrorKind::InvalidData);
    let mut greeted = false;
    loop {
        let message = pipe::read(&mut pipe, MESSAGE_BYTES).await?;
        let message = Message::<FromTable>::read(message).map_err(|_| broken())?;
        match message {
            Message::Said(FromTable::Hello(engine)) if !greeted && engine == expected() => {
                greeted = true;
            }
            _ if !greeted => return Err(broken()),
            Message::Work(marker) => budget
                .lock()
                .map_err(|_| broken())?
                .observe(marker, born.elapsed())
                .map_err(|_| broken())?,
            said => events
                .send(Event::Table { table, said })
                .await
                .map_err(|_| io::ErrorKind::BrokenPipe)?,
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    /// A program that never says a word, whatever it is told.
    struct Mute;

    impl Engines for Mute {
        fn start(&self) -> io::Result<Started> {
            let mut child = Command::new("sleep")
                .arg("600")
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .kill_on_drop(true)
                .spawn()?;
            Ok(Started {
                input: Box::new(child.stdin.take().unwrap()),
                output: Box::new(child.stdout.take().unwrap()),
                child: Some(child),
            })
        }
    }

    /// What stands in our surroundings can be a key. `yes table` says "table" until
    /// it is killed, which is long enough to look at what it was given.
    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn an_engine_is_told_nothing_of_our_surroundings_but_where_the_system_is() {
        assert!(std::env::var_os("PATH").is_some());
        let started = Program("/usr/bin/yes".into()).start().unwrap();
        let pid = started.child.as_ref().unwrap().id().unwrap();
        let given = std::fs::read(format!("/proc/{pid}/environ")).unwrap();
        for one in given.split(|byte| *byte == 0).filter(|one| !one.is_empty()) {
            let one = String::from_utf8_lossy(one);
            let (name, _) = one.split_once('=').unwrap();
            assert!(SURROUNDINGS.contains(&name), "{name}");
        }
    }

    fn running(pid: u32) -> bool {
        let mut system = sysinfo::System::new().unwrap();
        let pid = sysinfo::Pid::from_u32(pid);
        system.refresh_processes(sysinfo::ProcessesToUpdate::Some(&[pid]), true);
        system.process(pid).is_some()
    }

    async fn ended(limits: Limits, wanted: bool) {
        let (engine, owned) = Engine::new(Uuid::nil());
        let engine = wanted.then_some(engine);
        let (events, mut happened) = mpsc::channel(1);
        let started = Mute.start().unwrap();
        let pid = started.child.as_ref().and_then(Child::id).unwrap();
        assert!(running(pid));
        owned.run(Ok(started), events, limits).await;
        assert!(matches!(
            happened.recv().await,
            Some(Event::EngineGone { .. })
        ));
        assert!(!running(pid), "left behind");
        assert!(engine.is_none_or(|engine| !engine.say(ToTable::Forget { deck: 1 })));
    }

    #[tokio::test]
    async fn an_engine_past_its_budget_is_killed_and_reaped() {
        let limits = Limits {
            startup: Duration::from_millis(300),
            ..Limits::default()
        };
        ended(limits, true).await;
    }

    #[tokio::test]
    async fn an_engine_nobody_wants_any_more_is_killed_and_reaped() {
        ended(Limits::default(), false).await;
    }

    #[tokio::test]
    async fn an_engine_that_does_not_start_is_gone_like_any_other() {
        let (_engine, owned) = Engine::new(Uuid::nil());
        let (events, mut happened) = mpsc::channel(1);
        let started = Program::at("/nowhere/baylee-engine-local".into()).start();
        assert!(started.is_err());
        owned.run(started, events, Limits::default()).await;
        assert!(matches!(
            happened.recv().await,
            Some(Event::EngineGone { .. })
        ));
    }
}
