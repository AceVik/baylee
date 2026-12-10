//! `baylee-mcp-codex pane <session-dir>`: runs inside the tmux pane, asks the
//! controller for the seat's bearer, and runs Codex until the controller says
//! stop (or goes away: the game is over).

use super::session::Launch;
use std::{
    io::{BufRead, Read as _, Write as _},
    os::unix::net::UnixStream,
    path::Path,
    process::{Command, Stdio},
    time::Duration,
};
use zeroize::Zeroizing;

/// How a Codex run ended.
enum Ended {
    Exited(i32),
    /// The controller closed its end while Codex was running.
    Hangup,
}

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
            "Run {runs}: {} exec ... (game {})",
            launch.argv.first().map_or("codex", String::as_str),
            launch.name
        );
        let prompt = if runs == 1 {
            &launch.first_prompt
        } else {
            &launch.continue_prompt
        };
        let code = match codex(&launch, &bearer, prompt, &stream)? {
            Ended::Exited(code) => code,
            Ended::Hangup => {
                println!("The controller has gone: the game is over. Stopping Codex.");
                return Ok(());
            }
        };
        println!("Codex exited with status {code}.");
        (&stream).write_all(format!("exit {code}\n").as_bytes())?;
        match read_line(&mut reader, 64)?.as_deref().map(String::as_str) {
            Some("again") => {}
            Some("stop") => {
                println!("The controller says stop: no further Codex run for this game.");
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

/// One `codex exec` with the prompt on stdin and the bearer in its
/// environment only.
fn codex(
    launch: &Launch,
    bearer: &str,
    prompt: &str,
    stream: &UnixStream,
) -> anyhow::Result<Ended> {
    let (program, args) = launch
        .argv
        .split_first()
        .ok_or_else(|| anyhow::anyhow!("The launch file has no command."))?;
    let mut child = Command::new(program)
        .args(args)
        .env_clear()
        .envs(&launch.env)
        .env(super::argv::BEARER_VAR, bearer)
        .current_dir(&launch.cwd)
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|error| anyhow::anyhow!("Could not start Codex: {error}"))?;
    if let Some(mut input) = child.stdin.take() {
        // A Codex that died already has closed its end; its status says so.
        let _ = input.write_all(prompt.as_bytes());
    }
    stream.set_nonblocking(true)?;
    let ended = loop {
        if let Some(status) = child.try_wait()? {
            break Ended::Exited(status.code().unwrap_or(-1));
        }
        // The controller says nothing while Codex runs: a read that returns
        // is its hang-up (or a protocol break, which ends the run the same).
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
