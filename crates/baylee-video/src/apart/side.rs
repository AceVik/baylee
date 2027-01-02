//! Starting the other side, and ending it.

use std::{
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::{Arc, Condvar, Mutex},
    thread,
    time::{Duration, Instant},
};

use super::{FLAG, PATIENCE, memory::Memory, serve::serve};
use crate::decode::Maker;

/// Where the work is done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// This executable, started again.
    Process,
    /// A thread of this one: on a phone, which starts no second process, and
    /// in tests, which are another program.
    Thread,
}

pub(super) struct Side {
    pub to: Box<dyn Write + Send>,
    pub from: Box<dyn Read + Send>,
    /// What both see, if it was wanted and there is such a thing.
    pub memory: Option<Memory>,
    /// What the file it reads is called there, if that is another name.
    pub own: Option<PathBuf>,
    end: Box<dyn FnMut() + Send>,
}

impl Side {
    /// `plays`: whether pictures will come one after the other.
    pub(super) fn start(place: Place, plays: bool) -> Option<Self> {
        Self::reads(place, plays, None)
    }

    /// The same for somebody who reads the file at `own`.
    pub(super) fn reads(place: Place, plays: bool, own: Option<&Path>) -> Option<Self> {
        match place {
            Place::Process => process(plays.then(Memory::new).flatten(), own),
            Place::Thread => beside(),
        }
    }
}

fn beside() -> Option<Side> {
    let (input, to) = io::pipe().ok()?;
    let (from, mut output) = io::pipe().ok()?;
    thread::Builder::new()
        .name("video".into())
        .spawn(move || serve(input, &mut output, None, |_| Some(beside_others())))
        .ok()?;
    // Its pipes close with whoever reads, and that ends it.
    Some(Side {
        to: Box::new(to),
        from: Box::new(from),
        memory: None,
        own: None,
        end: Box::new(|| ()),
    })
}

/// Who may decode beside everything else that runs here: what no file takes
/// over. The files of a test are its own.
const fn beside_others() -> &'static [Maker] {
    if cfg!(test) { Maker::ALL } else { Maker::SAFE }
}

fn process(memory: Option<(Memory, Handle)>, own: Option<&Path>) -> Option<Side> {
    use std::process::{Command, Stdio};
    let (memory, handle) = memory.unzip();
    let program = std::env::current_exe().ok()?;
    #[cfg(windows)]
    let memory = match inside(&program, memory, handle.as_ref(), own) {
        Ok(side) => return Some(side),
        // Outside it reads what was received with safe decoders, and no file.
        Err(memory) => memory,
    };
    // Elsewhere it is locked in when it has read the name.
    let _ = own;
    let mut command = Command::new(program);
    command
        .arg(FLAG)
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(handle.map_or_else(Stdio::null, Stdio::from));
    #[cfg(windows)]
    if let Some(root) = std::env::var_os("SystemRoot") {
        command.env("SystemRoot", root);
    }
    let mut child = command.spawn().ok()?;
    let pipes = child.stdin.take().zip(child.stdout.take());
    let mut end = move || {
        let _ = child.kill();
        let _ = child.wait();
    };
    let Some((to, from)) = pipes else {
        end();
        return None;
    };
    Some(Side {
        to: Box::new(to),
        from: Box::new(from),
        memory,
        own: None,
        end: Box::new(end),
    })
}

/// The other side in the container that holds it, or what it was to get.
#[cfg(windows)]
fn inside(
    program: &Path,
    memory: Option<Memory>,
    handle: Option<&Handle>,
    own: Option<&Path>,
) -> Result<Side, Option<Memory>> {
    let started = super::cage::Start {
        program,
        words: &[FLAG],
        beside: handle,
        own,
    }
    .run();
    let Ok(started) = started else {
        return Err(memory);
    };
    let held = started.held;
    Ok(Side {
        to: Box::new(started.to),
        from: Box::new(started.from),
        memory,
        own: started.own,
        end: Box::new(move || held.end()),
    })
}

/// How what both see goes over.
#[cfg(unix)]
type Handle = std::os::fd::OwnedFd;
#[cfg(windows)]
type Handle = std::os::windows::io::OwnedHandle;

/// Who watches, and the ways to the other side.
pub(super) struct Watched {
    pub watch: Arc<Watch>,
    pub to: Box<dyn Write + Send>,
    pub from: Box<dyn Read + Send>,
    pub memory: Option<Memory>,
}

/// Who watches that an answer comes while one is waited for, and ends the
/// other side when none does or nobody wants one any more.
#[derive(Default)]
pub(super) struct Watch {
    state: Mutex<State>,
    changed: Condvar,
}

#[derive(Default)]
struct State {
    since: Option<Instant>,
    over: bool,
}

impl Watch {
    /// Watches over `side`, and asks `stop` now and then as well.
    pub(super) fn over(side: Side, stop: impl Fn() -> bool + Send + 'static) -> Option<Watched> {
        let Side {
            to,
            from,
            memory,
            mut end,
            ..
        } = side;
        let watch = Arc::<Self>::default();
        let mine = watch.clone();
        thread::Builder::new()
            .name("video watch".into())
            .spawn(move || {
                mine.wait(&stop);
                mine.end();
                end();
            })
            .ok()?;
        Some(Watched {
            watch,
            to,
            from,
            memory,
        })
    }

    fn wait(&self, stop: &dyn Fn() -> bool) {
        let Ok(mut state) = self.state.lock() else {
            return;
        };
        loop {
            let late = state.since.is_some_and(|since| since.elapsed() > PATIENCE);
            if state.over || late || stop() {
                return;
            }
            let pause = Duration::from_millis(100);
            match self.changed.wait_timeout(state, pause) {
                Ok((next, _)) => state = next,
                Err(_) => return,
            }
        }
    }

    /// Whether an answer is waited for from now on.
    pub(super) fn waits(&self, waits: bool) {
        if let Ok(mut state) = self.state.lock() {
            state.since = waits.then(Instant::now);
        }
    }

    /// Whether it ended.
    pub(super) fn ended(&self) -> bool {
        self.state.lock().map_or(true, |state| state.over)
    }

    /// Ends the other side at once.
    pub(super) fn end(&self) {
        if let Ok(mut state) = self.state.lock() {
            state.over = true;
        }
        self.changed.notify_all();
    }
}
