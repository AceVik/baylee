//! Starting the other side, and ending it.

use std::{
    io::{self, Read, Write},
    sync::{Arc, Condvar, Mutex},
    thread,
    time::{Duration, Instant},
};

use super::{FLAG, PATIENCE, serve::serve};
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
    end: Box<dyn FnMut() + Send>,
}

impl Side {
    pub(super) fn start(place: Place) -> Option<Self> {
        match place {
            Place::Process => process(),
            Place::Thread => beside(),
        }
    }
}

fn beside() -> Option<Side> {
    let (input, to) = io::pipe().ok()?;
    let (from, mut output) = io::pipe().ok()?;
    thread::Builder::new()
        .name("video".into())
        .spawn(move || serve(input, &mut output, |_| Maker::ALL))
        .ok()?;
    // Its pipes close with whoever reads, and that ends it.
    Some(Side {
        to: Box::new(to),
        from: Box::new(from),
        end: Box::new(|| ()),
    })
}

fn process() -> Option<Side> {
    use std::process::{Command, Stdio};
    let mut command = Command::new(std::env::current_exe().ok()?);
    command
        .arg(FLAG)
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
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
        end: Box::new(end),
    })
}

/// Who watches, and both pipes.
pub(super) type Watched = (Arc<Watch>, Box<dyn Write + Send>, Box<dyn Read + Send>);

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
        let Side { to, from, mut end } = side;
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
        Some((watch, to, from))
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
