//! `baylee-mcp-codex play`: what the runner starts for one game.

use super::{Config, invitation, log::Log, pane::read_line, prune, session};
use std::{
    io::{BufRead, Write as _},
    os::unix::net::{UnixListener, UnixStream},
    path::Path,
    process::{Command, Stdio},
    time::{Duration, Instant, SystemTime},
};
use zeroize::Zeroizing;

/// The controller's waits.
#[derive(Clone, Copy)]
pub(crate) struct Timing {
    /// How long the pane may take to connect.
    pub(crate) accept: Duration,
    /// How long after a Codex run the controller waits before it answers: the
    /// runner kills it within seconds if the game has ended.
    pub(crate) grace: Duration,
}

impl Default for Timing {
    fn default() -> Self {
        Self {
            accept: Duration::from_secs(30),
            grace: Duration::from_secs(15),
        }
    }
}

/// What to do after a Codex run.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Decision {
    Again,
    Stop(&'static str),
}

pub(crate) fn decide(runs: u32, elapsed: Duration, config: &Config) -> Decision {
    if runs >= config.max_runs {
        Decision::Stop("the run limit is reached")
    } else if elapsed >= Duration::from_secs(config.max_minutes.saturating_mul(60)) {
        Decision::Stop("the time limit is reached")
    } else {
        Decision::Again
    }
}

/// Plays one game's controller. It only ever returns an error: the runner
/// ends the process when the game is over, and every exit before that is a
/// failure.
pub(crate) fn run(
    config_path: &Path,
    input: &mut impl BufRead,
    timing: Timing,
) -> anyhow::Result<()> {
    let config = Config::load(config_path)?;
    session::private_dir(&config.state_dir)?;
    let log = Log::new(&config.state_dir);
    let result = play(&config, input, timing, &log);
    if let Err(error) = &result {
        log.line(&format!("error: {error}"));
    }
    result
}

fn play(
    config: &Config,
    input: &mut impl BufRead,
    timing: Timing,
    log: &Log,
) -> anyhow::Result<()> {
    let started = Instant::now();
    let invitation = invitation::read(input)?;
    let bearer = enroll(&invitation)?;
    drop(invitation.enrollment_token);
    prune_old(config, log);
    let session = session::create(
        config,
        &invitation.mcp_url,
        invitation.port,
        SystemTime::now(),
        invitation.guidance.as_deref(),
    )?;
    log.line(&format!(
        "game start: port {}, session {}",
        invitation.port, session.name
    ));
    let listener = UnixListener::bind(session.socket())?;
    start_pane(config, &session)?;
    let stream = accept_within(&listener, timing.accept)?;
    Err(serve(&stream, &bearer, config, timing, started, log))
}

/// Enrolls exactly as a fixture does and returns the seat's bearer.
fn enroll(invitation: &invitation::Invitation) -> anyhow::Result<Zeroizing<String>> {
    let agent = ureq::Agent::config_builder()
        .proxy(None)
        .timeout_global(Some(Duration::from_secs(8)))
        .build()
        .new_agent();
    let mut response = agent
        .post(&invitation.enrollment_url)
        .header(
            "Authorization",
            &format!("Bearer {}", invitation.enrollment_token.as_str()),
        )
        // A fixed-length empty body: a bodyless POST would be chunked.
        .send(b"")
        .map_err(|_| anyhow::anyhow!("Enrollment at the seat's MCP server failed."))?;
    let mut grant: serde_json::Value = response
        .body_mut()
        .read_json()
        .map_err(|_| anyhow::anyhow!("Enrollment answered with no valid grant."))?;
    match grant["access_token"].take() {
        serde_json::Value::String(token) if !token.is_empty() => Ok(Zeroizing::new(token)),
        _ => anyhow::bail!("Enrollment's grant has no access token."),
    }
}

fn tmux(config: &Config, program: &Path, args: &[&str]) -> std::io::Result<std::process::Output> {
    let mut command = Command::new(program);
    command
        .env_clear()
        .env("PATH", &config.path)
        .env("HOME", &config.codex_home)
        .env("TERM", "xterm-256color")
        .env("LANG", "C.UTF-8")
        .arg("-S")
        .arg(config.state_dir.join("tmux.sock"))
        .args(args)
        .stdin(Stdio::null());
    command.output()
}

/// Removes the oldest games' tmux sessions and directories, leaving room for
/// the one about to start. Nothing here may fail the game.
fn prune_old(config: &Config, log: &Log) {
    if let Some(program) = &config.tmux {
        // No tmux server running is an empty list, not an error.
        let listed = tmux(config, program, &["list-sessions", "-F", "#{session_name}"])
            .ok()
            .filter(|output| output.status.success())
            .map_or_else(String::new, |output| {
                String::from_utf8_lossy(&output.stdout).into_owned()
            });
        let names = listed
            .lines()
            .filter(|name| prune::is_session_name(name))
            .map(str::to_owned)
            .collect();
        for name in prune::beyond_newest(names, config.keep_sessions) {
            let target = format!("={name}");
            let _ = tmux(config, program, &["kill-session", "-t", &target]);
            log.line(&format!("pruned tmux session {name}"));
        }
    }
    let sessions = config.state_dir.join("sessions");
    for name in prune::beyond_newest(prune::directories(&sessions), config.keep_sessions) {
        if std::fs::remove_dir_all(sessions.join(&name)).is_ok() {
            log.line(&format!("pruned session directory {name}"));
        }
    }
}

/// Starts the pane process: in a named tmux session the owner can attach to,
/// or as a direct child.
fn start_pane(config: &Config, session: &session::Session) -> anyhow::Result<()> {
    let exe = std::env::current_exe()?;
    let dir = session.dir.to_string_lossy().into_owned();
    if let Some(program) = &config.tmux {
        let exe = exe.to_string_lossy().into_owned();
        let output = tmux(
            config,
            program,
            &[
                "new-session",
                "-d",
                "-s",
                &session.name,
                "-x",
                "220",
                "-y",
                "50",
                &exe,
                "pane",
                &dir,
            ],
        )
        .map_err(|error| anyhow::anyhow!("Could not run tmux: {error}"))?;
        anyhow::ensure!(output.status.success(), "tmux could not start the session.");
        // Keep a finished game readable.
        let _ = tmux(
            config,
            program,
            &["set-option", "-t", &session.name, "remain-on-exit", "on"],
        );
    } else {
        let pane_log = std::fs::File::create(session.dir.join("pane.log"))?;
        Command::new(&exe)
            .arg("pane")
            .arg(&dir)
            .env_clear()
            .stdin(Stdio::null())
            .stdout(pane_log.try_clone()?)
            .stderr(pane_log)
            .spawn()
            .map_err(|error| anyhow::anyhow!("Could not start the pane: {error}"))?;
    }
    Ok(())
}

/// Accepts the pane's one connection.
fn accept_within(listener: &UnixListener, wait: Duration) -> anyhow::Result<UnixStream> {
    listener.set_nonblocking(true)?;
    let deadline = Instant::now() + wait;
    loop {
        match listener.accept() {
            Ok((stream, _)) => {
                stream.set_nonblocking(false)?;
                return Ok(stream);
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                anyhow::ensure!(
                    Instant::now() < deadline,
                    "The pane did not connect in time."
                );
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(error) => return Err(error.into()),
        }
    }
}

/// Hands the bearer over and answers the pane after each run. Returns why it
/// ended, which is always a failure.
fn serve(
    stream: &UnixStream,
    bearer: &str,
    config: &Config,
    timing: Timing,
    started: Instant,
    log: &Log,
) -> anyhow::Error {
    let go = || -> anyhow::Result<()> {
        let mut writer = stream;
        writer.write_all(format!("{bearer}\n").as_bytes())?;
        let mut reader = std::io::BufReader::new(stream);
        let mut runs = 0_u32;
        loop {
            let Some(line) = read_line(&mut reader, 64)? else {
                anyhow::bail!("The pane closed its connection.");
            };
            let code = line
                .strip_prefix("exit ")
                .and_then(|code| code.parse::<i32>().ok())
                .ok_or_else(|| anyhow::anyhow!("The pane sent an unknown message."))?;
            runs += 1;
            log.line(&format!("run {runs} exited with status {code}"));
            // The runner kills this process within seconds if the game ended.
            std::thread::sleep(timing.grace);
            match decide(runs, started.elapsed(), config) {
                Decision::Again => {
                    log.line("decision: again");
                    writer.write_all(b"again\n")?;
                }
                Decision::Stop(why) => {
                    log.line(&format!("decision: stop ({why})"));
                    writer.write_all(b"stop\n")?;
                    anyhow::bail!("Codex did not finish the game: {why}.");
                }
            }
        }
    };
    go().err()
        .unwrap_or_else(|| anyhow::anyhow!("The controller ended."))
}

#[cfg(test)]
mod tests;
