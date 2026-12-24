//! `baylee-mcp-codex pane <session-dir>`: runs inside the tmux pane, asks the
//! controller for the seat's bearer, and runs the client until the controller
//! says stop (or goes away: the game is over). It shows a person what the
//! client says, and hears in it when the plan's quota or the sign-in is gone
//! ([`super::signals`]).

use super::{
    quota,
    session::{self, Launch},
    signals::{self, Cause, Signal},
};
use std::{
    io::{BufRead, Read as _, Write as _},
    os::unix::net::UnixStream,
    path::Path,
    process::{Command, Stdio},
    sync::{Arc, Mutex, PoisonError, mpsc},
    time::Duration,
};
use zeroize::Zeroizing;

/// The longest line of the client's output that is read as one.
const LINE: u64 = 1024 * 1024;

/// How a run of the client ended.
enum Ended {
    Exited(i32),
    /// It cannot go on with any game, and until when.
    Stopped(Cause, Option<i64>),
    /// The controller closed its end while the client was running.
    Hangup,
}

/// Why the client must stop, once a line said so.
type Heard = Arc<Mutex<Option<(Cause, Option<i64>)>>>;

/// One line of at most `limit` bytes, newline stripped; `None` at EOF.
pub(crate) fn read_line(
    input: &mut impl BufRead,
    limit: u64,
) -> anyhow::Result<Option<Zeroizing<String>>> {
    let mut line = Zeroizing::new(Vec::new());
    std::io::Read::take(&mut *input, limit + 1).read_until(b'\n', &mut line)?;
    if line.is_empty() {
        return Ok(None);
    }
    anyhow::ensure!(
        line.last() == Some(&b'\n'),
        "A control line is cut off or too long."
    );
    line.pop();
    let text =
        std::str::from_utf8(&line).map_err(|_| anyhow::anyhow!("A control line is not text."))?;
    Ok(Some(Zeroizing::new(text.to_owned())))
}

/// Plays until the controller stops or hangs up.
pub(crate) fn run(dir: &Path) -> anyhow::Result<()> {
    let launch: Launch = serde_json::from_slice(&std::fs::read(dir.join("launch.json"))?)?;
    let stream = UnixStream::connect(dir.join("ctl.sock"))?;
    let mut reader = std::io::BufReader::new(stream.try_clone()?);
    let bearer = read_line(&mut reader, 512)?
        .ok_or_else(|| anyhow::anyhow!("The controller closed before it sent the bearer."))?;
    let mut runs = 0_u32;
    loop {
        runs += 1;
        println!(
            "Run {runs}: {} ... (game {})",
            launch
                .argv
                .first()
                .map_or(launch.client.as_str(), String::as_str),
            launch.name
        );
        let prompt = if runs == 1 {
            &launch.first_prompt
        } else {
            &launch.continue_prompt
        };
        let ended = match client(&launch, &bearer, prompt, &stream)? {
            Ended::Exited(code) => {
                println!("The client exited with status {code}.");
                format!("exit {code}\n")
            }
            Ended::Stopped(cause, until) => {
                println!("The client cannot go on: {}.", cause.as_str());
                let until = until.map_or_else(|| "-".to_owned(), |at| at.to_string());
                format!("stopped {} {until}\n", cause.as_str())
            }
            Ended::Hangup => {
                println!("The controller has gone: the game is over. Stopping the client.");
                return Ok(());
            }
        };
        (&stream).write_all(ended.as_bytes())?;
        match read_line(&mut reader, 64)?.as_deref().map(String::as_str) {
            Some("again") => {}
            Some("stop") => {
                println!("The controller says stop: no further run for this game.");
                return Ok(());
            }
            None => {
                println!("The controller has gone: the game is over.");
                return Ok(());
            }
            Some(_) => anyhow::bail!("The controller sent an unknown reply."),
        }
    }
}

/// One run of the client with the prompt on stdin and the bearer, and its
/// sign-in where a file holds it, in its environment only.
fn client(
    launch: &Launch,
    bearer: &str,
    prompt: &str,
    stream: &UnixStream,
) -> anyhow::Result<Ended> {
    let (program, args) = launch
        .argv
        .split_first()
        .ok_or_else(|| anyhow::anyhow!("The launch file has no command."))?;
    let mut command = Command::new(program);
    command
        .args(args)
        .env_clear()
        .envs(&launch.env)
        .env(super::argv::BEARER_VAR, bearer)
        .current_dir(&launch.cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(file) = &launch.token_file {
        command.env(session::TOKEN_VAR, session::token(file)?.as_str());
    }
    let mut child = command
        .spawn()
        .map_err(|error| anyhow::anyhow!("Could not start the client: {error}"))?;
    let heard = Heard::default();
    // Both ends of its output, read to their end; one a grandchild keeps
    // open is not waited for longer than a moment.
    let (closed, over) = mpsc::channel();
    if let Some(output) = child.stdout.take() {
        listen(output, launch, &heard, closed.clone());
    }
    if let Some(output) = child.stderr.take() {
        listen(output, launch, &heard, closed);
    }
    if let Some(mut input) = child.stdin.take() {
        // A client that died already has closed its end; its status says so.
        let _ = input.write_all(prompt.as_bytes());
    }
    let stop = || *heard.lock().unwrap_or_else(PoisonError::into_inner);
    stream.set_nonblocking(true)?;
    let ended = loop {
        if let Some(status) = child.try_wait()? {
            for _ in 0..2 {
                let _ = over.recv_timeout(Duration::from_secs(1));
            }
            break stop().map_or(
                Ended::Exited(status.code().unwrap_or(-1)),
                |(cause, until)| Ended::Stopped(cause, until),
            );
        }
        if let Some((cause, until)) = stop() {
            let _ = child.kill();
            let _ = child.wait();
            break Ended::Stopped(cause, until);
        }
        // The controller says nothing while the client runs: a read that
        // returns is its hang-up (or a protocol break, which ends the run
        // the same).
        let mut probe = [0_u8; 1];
        if (&*stream).read(&mut probe).is_ok() {
            let _ = child.kill();
            let _ = child.wait();
            break Ended::Hangup;
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    stream.set_nonblocking(false)?;
    Ok(ended)
}

/// Shows every line of `output` and keeps what it says of the plan.
fn listen(
    output: impl std::io::Read + Send + 'static,
    launch: &Launch,
    heard: &Heard,
    closed: mpsc::Sender<()>,
) {
    let (name, quota_file, heard) = (
        launch.client.clone(),
        launch.quota_file.clone(),
        Arc::clone(heard),
    );
    std::thread::spawn(move || {
        let mut output = std::io::BufReader::new(output);
        let mut bytes = Vec::new();
        loop {
            bytes.clear();
            let read = std::io::Read::take(&mut output, LINE).read_until(b'\n', &mut bytes);
            if !matches!(read, Ok(length) if length > 0) {
                break;
            }
            let line = String::from_utf8_lossy(&bytes);
            let line = line.trim_end_matches(['\n', '\r']);
            if let Some(shown) = signals::shown(&name, line) {
                println!("{shown}");
            }
            match signals::hear(&name, line) {
                Some(Signal::Used { percent, until }) => {
                    quota::note(quota_file.as_deref(), percent, until);
                }
                Some(Signal::Stop { cause, until }) => {
                    if cause == Cause::Quota {
                        quota::note(quota_file.as_deref(), 100.0, until);
                    }
                    heard
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .get_or_insert((cause, until));
                }
                None => {}
            }
        }
        let _ = closed.send(());
    });
}
