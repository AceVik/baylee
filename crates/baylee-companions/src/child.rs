//! One child of the supervisor. Its standard input is a pipe only the
//! supervisor holds, and the end of that pipe is the order to stop: the
//! kernel closes it however the supervisor ends, so no child outlives it and
//! nothing about a process has to be written down. A part is told
//! [`STOP_WORD`] before; without it, it is on its own and lets the gateway
//! store its games first.

use crate::lines::Lines;
use baylee_worker::{STOP_WORD, log};
use std::ffi::OsString;
use std::io::Write as _;
use std::path::PathBuf;
use std::process::{ExitStatus, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::io::{
    AsyncBufReadExt as _, AsyncRead, AsyncReadExt as _, AsyncWriteExt as _, BufReader,
};
use tokio::process::{Child, ChildStdin, Command};

/// The longest line of a part's log that is passed on in one piece.
const LINE: u64 = 8 * 1024;
/// After this a line of a part's log is offered to the gateway once more, which
/// takes a few at a time. One that took none then is waited for no more until it
/// takes one: a part would wait with it.
const AGAIN: Duration = Duration::from_millis(10);
/// How long a line to the gateway may take to be taken.
const TELL: Duration = Duration::from_secs(5);

/// How a child is started.
#[derive(Debug)]
pub(crate) struct Start {
    /// What it is called in the log, and with `baylee-` in the process list.
    pub(crate) name: &'static str,
    /// Its program.
    pub(crate) program: PathBuf,
    /// Its whole environment.
    pub(crate) env: Vec<(OsString, OsString)>,
    /// A part's output goes through the supervisor, with its name in front, and
    /// the lines of its log also to the gateway for its administrators; the
    /// gateway writes where the supervisor would.
    pub(crate) part: Option<Lines>,
}

/// A running child.
#[derive(Debug)]
pub(crate) struct Running {
    child: Child,
    pipe: Option<ChildStdin>,
    part: bool,
    name: &'static str,
    /// Since when.
    pub(crate) since: Instant,
}

impl Start {
    pub(crate) fn spawn(self) -> std::io::Result<Running> {
        let mut command = Command::new(&self.program);
        command
            .env_clear()
            .envs(self.env)
            .stdin(Stdio::piped())
            .kill_on_drop(true);
        #[cfg(unix)]
        command.arg0(format!("baylee-{}", self.name));
        let mark = mark()?;
        if self.part.is_some() {
            command.env(log::MARK_ENV, &*mark);
            command.stdout(Stdio::piped()).stderr(Stdio::piped());
            // Out of the terminal's group: Ctrl-C is the gateway's, which
            // stores its games while the engines still run.
            #[cfg(unix)]
            command.process_group(0);
        }
        let mut child = command.spawn()?;
        let part = self.part.is_some();
        if let Some(lines) = self.part.map(Arc::new) {
            if let Some(out) = child.stdout.take() {
                tokio::spawn(pass_on(out, self.name, mark.clone(), lines.clone()));
            }
            if let Some(err) = child.stderr.take() {
                tokio::spawn(pass_on(err, self.name, mark, lines));
            }
        }
        Ok(Running {
            pipe: child.stdin.take(),
            part,
            child,
            name: self.name,
            since: Instant::now(),
        })
    }
}

impl Running {
    /// Resolves when it ended by itself.
    pub(crate) async fn ended(&mut self) -> String {
        match self.child.wait().await {
            Ok(status) => status.to_string(),
            Err(e) => e.to_string(),
        }
    }

    /// Its exit code, once it ended: a signal's is 128 and the number, as a
    /// shell says it.
    pub(crate) fn code(&mut self) -> i32 {
        self.child.try_wait().ok().flatten().map_or(1, code)
    }

    /// Its process, while it runs.
    pub(crate) fn id(&self) -> Option<u32> {
        self.child.id()
    }

    /// Writes a line to it. One that does not take it hears the next.
    pub(crate) async fn tell(&mut self, line: &str) {
        if let Some(pipe) = &mut self.pipe {
            let told = tokio::time::timeout(TELL, pipe.write_all(line.as_bytes())).await;
            if !matches!(told, Ok(Ok(()))) {
                tracing::debug!("the {} did not take a line", self.name);
            }
        }
    }

    /// Closes its pipe and waits until it is gone; killed after `within`.
    pub(crate) async fn stop(&mut self, within: Duration) {
        if self.part {
            self.tell(&format!("{STOP_WORD}\n")).await;
        }
        drop(self.pipe.take());
        if tokio::time::timeout(within, self.child.wait())
            .await
            .is_err()
        {
            tracing::warn!("the {} did not stop in time and is killed", self.name);
            let _ = self.child.kill().await;
        }
    }
}

fn code(status: ExitStatus) -> i32 {
    #[cfg(unix)]
    if let Some(signal) = std::os::unix::process::ExitStatusExt::signal(&status) {
        return 128 + signal;
    }
    status.code().unwrap_or(1)
}

/// A word nobody knows but a part and its supervisor.
fn mark() -> std::io::Result<Arc<str>> {
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).map_err(std::io::Error::other)?;
    Ok(baylee_package::hex(&bytes).into())
}

/// Passes a part's output on, line by line, each with its name in front, and to
/// the gateway what is of its log: a line that somebody's words made, or that a
/// panic printed, does not have the `mark`.
async fn pass_on(
    from: impl AsyncRead + Unpin,
    name: &'static str,
    mark: Arc<str>,
    lines: Arc<Lines>,
) {
    let mut from = BufReader::new(from);
    let mut line = Vec::new();
    let mut listens = true;
    loop {
        line.clear();
        match (&mut from).take(LINE).read_until(b'\n', &mut line).await {
            Ok(n) if n > 0 => {}
            _ => return,
        }
        let text = String::from_utf8_lossy(&line);
        let text = text.trim_end();
        let own = log::unmarked(text, &mark);
        // A log nobody reads any more is no reason to stop.
        let _ = writeln!(std::io::stdout().lock(), "{name} | {}", own.unwrap_or(text));
        let Some(text) = own else {
            continue;
        };
        let sent = lines.send(name, text);
        listens = sent
            || (listens && {
                tokio::time::sleep(AGAIN).await;
                lines.send(name, text)
            });
    }
}
