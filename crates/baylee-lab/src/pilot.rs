//! A program pilot: a seat bridge started for one chair, handed its ticket
//! on stdin, and always reaped.

use anyhow::{Context as _, Result, bail};
use std::collections::BTreeMap;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// What the placeholders of an argument stand for.
pub struct Vars<'a> {
    /// The table's game id.
    pub game: &'a str,
    /// The chair's index.
    pub seat: usize,
    /// The gateway's base address.
    pub gateway: &'a str,
}

impl Vars<'static> {
    /// Stand-ins, to check an argument's placeholders at load time.
    #[must_use]
    pub const fn probe() -> Self {
        Vars {
            game: "game",
            seat: 0,
            gateway: "gateway",
        }
    }
}

/// An argument with `{game}`, `{seat}` and `{gateway}` filled in; `{{` and
/// `}}` are literal braces.
///
/// # Errors
/// For any other placeholder, or a brace left open.
pub fn template(arg: &str, vars: &Vars<'_>) -> Result<String> {
    let mut out = String::with_capacity(arg.len());
    let mut chars = arg.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' if chars.peek() == Some(&'{') => {
                chars.next();
                out.push('{');
            }
            '}' if chars.peek() == Some(&'}') => {
                chars.next();
                out.push('}');
            }
            '{' => {
                let mut name = String::new();
                loop {
                    match chars.next() {
                        Some('}') => break,
                        Some(c) => name.push(c),
                        None => bail!("`{arg}` leaves a `{{` open"),
                    }
                }
                match name.as_str() {
                    "game" => out.push_str(vars.game),
                    "seat" => out.push_str(&vars.seat.to_string()),
                    "gateway" => out.push_str(vars.gateway),
                    _ => bail!(
                        "`{{{name}}}` is no placeholder (`{{game}}`, `{{seat}}`, `{{gateway}}`)"
                    ),
                }
            }
            '}' => bail!("`{arg}` has a stray `}}`"),
            c => out.push(c),
        }
    }
    Ok(out)
}

/// What a pilot is handed on stdin.
#[derive(Clone, Copy)]
pub enum Input<'a> {
    /// This, and stdin held open until the pilot is finished (a tethered
    /// bridge stops when it closes).
    Held(&'a str),
    /// This, and stdin closed: as the ranked runner hands an MCP controller
    /// its invitation.
    Closed(&'a str),
}

/// The pilots of one table, killed and reaped when this is dropped.
///
/// Each pilot's stdin stays open while it runs and closes as it is
/// finished: a tethered bridge (`baylee-seat join --tethered`) stops when
/// its stdin closes, so a ticket handed over and then a closed pipe would
/// end it before it sat down.
#[derive(Default)]
pub struct Pilots {
    children: Vec<(usize, Child, Option<std::process::ChildStdin>)>,
}

impl Pilots {
    /// Start `program` for chair `vars.seat`: a cleared environment with
    /// `PATH` and `env`, the `ticket` and a newline on stdin, which stays
    /// open until the pilot is finished, stdout and stderr appended to `log`.
    ///
    /// # Errors
    /// When the log or the program cannot be opened or started, or the
    /// ticket cannot be written (the child is kept and reaped regardless).
    pub fn spawn(
        &mut self,
        program: &Path,
        args: &[String],
        env: &BTreeMap<String, String>,
        vars: &Vars<'_>,
        ticket: &str,
        log: &Path,
    ) -> Result<()> {
        self.spawn_line(
            program,
            args,
            env,
            vars,
            Input::Held(&format!("{ticket}\n")),
            log,
        )
    }

    /// As [`Pilots::spawn`], handing over `input` (its own newline
    /// included) instead of a ticket line, held open or closed after it
    /// ([`Input`]).
    ///
    /// # Errors
    /// As [`Pilots::spawn`].
    pub fn spawn_line(
        &mut self,
        program: &Path,
        args: &[String],
        env: &BTreeMap<String, String>,
        vars: &Vars<'_>,
        input: Input<'_>,
        log: &Path,
    ) -> Result<()> {
        let (input, keep) = match input {
            Input::Held(line) => (line, true),
            Input::Closed(line) => (line, false),
        };
        let args: Vec<String> = args
            .iter()
            .map(|arg| template(arg, vars))
            .collect::<Result<_>>()?;
        let out = open_log(log)?;
        let err = out.try_clone().context("duplicating the log handle")?;
        let mut command = Command::new(program);
        command
            .args(&args)
            .env_clear()
            .envs(env)
            .stdin(Stdio::piped())
            .stdout(out)
            .stderr(err);
        if let Some(path) = std::env::var_os("PATH") {
            // The pilot's own `PATH` wins when it sets one.
            if !env.contains_key("PATH") {
                command.env("PATH", path);
            }
        }
        let mut child = command
            .spawn()
            .with_context(|| format!("starting {}", program.display()))?;
        let stdin = child.stdin.take();
        self.children.push((vars.seat, child, None));
        let mut stdin = stdin.context("the pilot has no stdin")?;
        match stdin
            .write_all(input.as_bytes())
            .and_then(|()| stdin.flush())
        {
            // A pilot that is already gone closed its end first: it is one
            // that exited, which `exited` reports and its table answers for,
            // not a start that failed.
            Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => return Ok(()),
            result => result.context("handing the pilot its input")?,
        }
        if keep && let Some(last) = self.children.last_mut() {
            last.2 = Some(stdin);
        }
        Ok(())
    }

    /// Start an MCP seat worker for chair `seat`: no arguments, a cleared
    /// environment with `PATH` and `env`, `bootstrap` on stdin and then EOF,
    /// stdout appended to `log`. Its stderr is copied line by line to `log`
    /// too, and the port of its `BAYLEE_HOSTED_MCP_READY=` line is returned.
    ///
    /// # Errors
    /// When it cannot be started, or says nothing ready within `wait` (it
    /// stays in this set and is killed with it).
    pub fn spawn_worker(
        &mut self,
        program: &Path,
        env: &BTreeMap<String, String>,
        seat: usize,
        bootstrap: &str,
        log: &Path,
        wait: Duration,
    ) -> Result<u16> {
        let out = open_log(log)?;
        let copy = out.try_clone().context("duplicating the log handle")?;
        let mut command = Command::new(program);
        command
            .env_clear()
            .envs(env)
            .stdin(Stdio::piped())
            .stdout(out)
            .stderr(Stdio::piped());
        if let Some(path) = std::env::var_os("PATH")
            && !env.contains_key("PATH")
        {
            command.env("PATH", path);
        }
        let mut child = command
            .spawn()
            .with_context(|| format!("starting {}", program.display()))?;
        let stdin = child.stdin.take();
        let stderr = child.stderr.take();
        self.children.push((seat, child, None));
        let mut stdin = stdin.context("the worker has no stdin")?;
        stdin
            .write_all(bootstrap.as_bytes())
            .and_then(|()| stdin.flush())
            .context("handing the worker its bootstrap")?;
        // The worker reads its bootstrap to EOF.
        drop(stdin);
        let stderr = stderr.context("the worker has no stderr")?;
        let (sender, receiver) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            use std::io::BufRead as _;
            let mut copy = copy;
            let mut told = false;
            for line in std::io::BufReader::new(stderr).lines() {
                let Ok(line) = line else { break };
                let _ = writeln!(copy, "{line}");
                if !told && let Some(port) = crate::mcp::ready_port(&line) {
                    told = true;
                    let _ = sender.send(port);
                }
            }
        });
        receiver
            .recv_timeout(wait)
            .map_err(|_| anyhow::anyhow!("the worker was not ready within {} s", wait.as_secs()))
    }

    /// Give the pilots up to `grace` to exit by themselves, then kill what is
    /// left; all are reaped.
    pub fn finish(&mut self, grace: Duration) {
        // The table is over: a tethered bridge leaves when its stdin closes.
        for (_, _, stdin) in &mut self.children {
            drop(stdin.take());
        }
        let deadline = Instant::now() + grace;
        while Instant::now() < deadline
            && self
                .children
                .iter_mut()
                .any(|(_, c, _)| matches!(c.try_wait(), Ok(None)))
        {
            std::thread::sleep(Duration::from_millis(200));
        }
        self.kill_all();
    }

    /// The chairs of children that have exited, with the exit code (`None`
    /// for a signal), one entry per child. Looks without waiting; a child
    /// seen here is still reaped by [`Pilots::finish`] and
    /// [`Pilots::kill_all`], and shows again on the next call.
    pub fn exited(&mut self) -> Vec<(usize, Option<i32>)> {
        self.children
            .iter_mut()
            .filter_map(|(seat, child, _)| match child.try_wait() {
                Ok(Some(status)) => Some((*seat, status.code())),
                _ => None,
            })
            .collect()
    }

    /// Kill every pilot still running and reap all.
    pub fn kill_all(&mut self) {
        for (_, child, stdin) in &mut self.children {
            // Closing it first lets a tethered bridge leave as for ctrl-c.
            drop(stdin.take());
            if matches!(child.try_wait(), Ok(None)) {
                let _ = child.kill();
            }
            let _ = child.wait();
        }
        self.children.clear();
    }
}

impl Drop for Pilots {
    fn drop(&mut self) {
        self.kill_all();
    }
}

fn open_log(path: &Path) -> Result<std::fs::File> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
    }
    let mut options = std::fs::OpenOptions::new();
    options.create(true).append(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        options.mode(0o600);
    }
    options
        .open(path)
        .with_context(|| format!("opening {}", path.display()))
}

/// Where an MCP chair's controller logs; the worker takes [`log_path`].
#[must_use]
pub fn controller_log_path(out_dir: &Path, game: &str, seat: usize) -> PathBuf {
    out_dir
        .join("logs")
        .join(format!("{game}-{seat}.controller.log"))
}

/// Where chair `seat` of `game` logs, under the manifest's directory.
#[must_use]
pub fn log_path(out_dir: &Path, game: &str, seat: usize) -> PathBuf {
    out_dir.join("logs").join(format!("{game}-{seat}.log"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vars() -> Vars<'static> {
        Vars {
            game: "g1",
            seat: 3,
            gateway: "https://g",
        }
    }

    #[test]
    fn placeholders_are_filled() {
        assert_eq!(template("{game}", &vars()).unwrap(), "g1");
        assert_eq!(template("--chair={seat}", &vars()).unwrap(), "--chair=3");
        assert_eq!(
            template("{gateway}/x/{game}", &vars()).unwrap(),
            "https://g/x/g1"
        );
        assert_eq!(template("plain", &vars()).unwrap(), "plain");
    }

    #[test]
    fn braces_can_be_literal_and_strays_are_refused() {
        assert_eq!(template("{{x}}", &vars()).unwrap(), "{x}");
        assert!(template("{nope}", &vars()).is_err());
        assert!(template("{game", &vars()).is_err());
        assert!(template("a}", &vars()).is_err());
    }

    #[test]
    fn the_log_lives_under_the_out_directory() {
        assert_eq!(
            log_path(Path::new("/o"), "g", 1),
            PathBuf::from("/o/logs/g-1.log")
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_pilot_gets_its_ticket_on_stdin_and_is_reaped() {
        let dir = tempfile::tempdir().unwrap();
        let log = dir.path().join("logs").join("p.log");
        let mut pilots = Pilots::default();
        let args = ["-c".to_owned(), "read t; echo got-$t-{seat}".to_owned()];
        let mut env = BTreeMap::new();
        env.insert("K".to_owned(), "v".to_owned());
        pilots
            .spawn(Path::new("/bin/sh"), &args, &env, &vars(), "tick", &log)
            .unwrap();
        pilots.finish(Duration::from_secs(5));
        assert!(pilots.children.is_empty());
        assert_eq!(std::fs::read_to_string(&log).unwrap(), "got-tick-3\n");
    }

    #[cfg(unix)]
    #[test]
    fn a_worker_reads_its_bootstrap_to_eof_and_reports_its_port() {
        let dir = tempfile::tempdir().unwrap();
        let log = dir.path().join("w.log");
        let mut pilots = Pilots::default();
        // Waits for EOF on stdin before announcing, as the real worker does.
        let script =
            "cat >/dev/null; echo noise >&2; echo BAYLEE_HOSTED_MCP_READY=4242 >&2; sleep 30";
        let program = dir.path().join("worker");
        std::fs::write(&program, format!("#!/bin/sh\n{script}\n")).unwrap();
        {
            use std::os::unix::fs::PermissionsExt as _;
            std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
        }
        let port = pilots
            .spawn_worker(
                &program,
                &BTreeMap::new(),
                2,
                "{}",
                &log,
                Duration::from_secs(10),
            )
            .unwrap();
        assert_eq!(port, 4242);
        pilots.kill_all();
        assert!(std::fs::read_to_string(&log).unwrap().contains("noise"));
    }

    #[cfg(unix)]
    #[test]
    fn a_silent_worker_times_out() {
        let dir = tempfile::tempdir().unwrap();
        let mut pilots = Pilots::default();
        let program = dir.path().join("worker");
        std::fs::write(&program, "#!/bin/sh\nsleep 30\n").unwrap();
        {
            use std::os::unix::fs::PermissionsExt as _;
            std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
        }
        let err = pilots
            .spawn_worker(
                &program,
                &BTreeMap::new(),
                0,
                "{}",
                &dir.path().join("l"),
                Duration::from_millis(300),
            )
            .unwrap_err();
        assert!(err.to_string().contains("not ready"));
        pilots.kill_all();
    }

    #[cfg(unix)]
    #[test]
    fn a_child_that_exits_is_seen_and_still_reaped() {
        let dir = tempfile::tempdir().unwrap();
        let mut pilots = Pilots::default();
        let quick = ["-c".to_owned(), "exit 7".to_owned()];
        let slow = ["-c".to_owned(), "sleep 30".to_owned()];
        let spawn = |pilots: &mut Pilots, seat: usize, args: &[String]| {
            pilots
                .spawn(
                    Path::new("/bin/sh"),
                    args,
                    &BTreeMap::new(),
                    &Vars {
                        game: "g",
                        seat,
                        gateway: "x",
                    },
                    "t",
                    &dir.path().join(format!("{seat}.log")),
                )
                .unwrap();
        };
        spawn(&mut pilots, 1, &quick);
        spawn(&mut pilots, 2, &slow);
        let begun = Instant::now();
        let seen = loop {
            let seen = pilots.exited();
            if !seen.is_empty() || begun.elapsed() > Duration::from_secs(10) {
                break seen;
            }
            std::thread::sleep(Duration::from_millis(50));
        };
        assert_eq!(seen, [(1, Some(7))]);
        assert_eq!(pilots.exited(), [(1, Some(7))]);
        pilots.finish(Duration::from_millis(300));
        assert!(pilots.children.is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn a_stubborn_pilot_is_killed_after_the_grace() {
        let dir = tempfile::tempdir().unwrap();
        let log = dir.path().join("p.log");
        let mut pilots = Pilots::default();
        let args = ["-c".to_owned(), "sleep 60".to_owned()];
        pilots
            .spawn(
                Path::new("/bin/sh"),
                &args,
                &BTreeMap::new(),
                &vars(),
                "t",
                &log,
            )
            .unwrap();
        let started = Instant::now();
        pilots.finish(Duration::from_millis(400));
        assert!(started.elapsed() < Duration::from_secs(10));
        assert!(pilots.children.is_empty());
    }
}
