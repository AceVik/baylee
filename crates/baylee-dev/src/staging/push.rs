//! `push` and `key`: the builder's steps, the package's way to the staging
//! machine, and what became of it there.
use super::Push;
use super::{
    commits::{Local, There},
    hosts::Hosts,
    queue::Turn,
    remote::{Host, pipe},
    review,
    status::{self, Outcome},
};
use crate::run;
mod desktop;
mod publish;
use anyhow::{Context, Result, bail};
use std::{
    fmt::Write as _,
    time::{Duration, Instant},
};

/// The machine's checkout and its deployer, as on a live server.
const MACHINE_SRC: &str = "/opt/baylee/src";
pub(super) const DEPLOYER: &str = "/usr/local/sbin/baylee-deploy";
/// Where the package lies on the machine while it is read. One name, made
/// anew each time: a push that was cut off leaves no second one.
const INCOMING: &str = "/var/tmp/baylee-staging";
/// The cargo profile of a quick build (`Cargo.toml`).
const PROFILE: &str = "quick";
/// What `baylee-deploy stage --from` ends with while another deploy runs.
const BUSY: i32 = 75;
/// How long another deploy on the machine is waited for.
const BUSY_TRIES: u32 = 300;
/// How long the new gateway may take to answer, once it is deployed.
const ANSWER_TRIES: u32 = 60;

/// Each step's seconds, for the table at the end.
#[derive(Default)]
pub(super) struct Steps(Vec<(String, f64)>);

impl Steps {
    fn run<T>(&mut self, name: &str, step: impl FnOnce() -> Result<T>) -> Result<T> {
        eprintln!("staging: {name}");
        let started = Instant::now();
        let done = step()?;
        self.0.push((name.into(), started.elapsed().as_secs_f64()));
        Ok(done)
    }

    /// A step the builder timed: `STEP <name> <seconds>`.
    fn hear(&mut self, line: &str) {
        if let Some((name, seconds)) = line
            .strip_prefix("STEP ")
            .and_then(|step| step.rsplit_once(' '))
            && let Ok(seconds) = seconds.parse()
        {
            self.0.push((name.into(), seconds));
        }
    }

    pub(super) fn table(&self) -> String {
        let mut table = String::new();
        for (name, seconds) in &self.0 {
            let _ = writeln!(table, "{seconds:>7.1} s  {name}");
        }
        table
    }
}

/// The builder's folder and the commands that run in it.
struct Builder<'a> {
    host: &'a Host,
    dir: &'a str,
    src: String,
    /// Where cargo is: an ssh command reads no profile.
    path: String,
}

impl<'a> Builder<'a> {
    fn of(hosts: &'a Hosts) -> Result<Self> {
        let (host, dir) = (&hosts.builder, hosts.build_dir.as_str());
        let src = format!("{dir}/src");
        host.must(
            &format!(
                "{dir} has to be a folder of the builder's user (once: sudo install -d -o <user> -g <user> {dir}); making it"
            ),
            &["mkdir", "-p", &src],
        )?;
        let home = host.must("asking for the home directory", &["printenv", "HOME"])?;
        Ok(Self {
            host,
            dir,
            src,
            path: format!("PATH={home}/.cargo/bin:/usr/local/bin:/usr/bin:/bin"),
        })
    }

    fn key(&self) -> String {
        format!("{}/keys/staging.key", self.dir)
    }

    fn out(&self) -> String {
        format!("{}/out", self.dir)
    }

    /// `words` in the checkout, at low priority, under the lock that keeps
    /// another build's checkout away (`queue.rs`).
    fn words(&self, words: &[&str]) -> Vec<String> {
        let lock = format!("{}/work.lock", self.dir);
        [
            "flock", &lock, "nice", "-n", "10", "env", "-C", &self.src, &self.path,
        ]
        .iter()
        .chain(words)
        .map(|word| (*word).to_owned())
        .collect()
    }

    fn work(&self, what: &str, words: &[&str], line: impl FnMut(&str)) -> Result<()> {
        match self.host.show(&self.words(words), line)? {
            Some(0) => Ok(()),
            _ => bail!("{what} failed on the builder"),
        }
    }

    /// The checkout at `commit`, and the commit's own packer.
    fn checkout(&self, commit: &str) -> Result<()> {
        let nothing = |_: &str| {};
        self.work(
            "the checkout",
            &["git", "checkout", "-q", "-f", "--detach", commit],
            nothing,
        )?;
        self.work(
            "cleaning the checkout",
            &["git", "clean", "-q", "-fd", "-e", "target"],
            nothing,
        )
    }

    fn prepare(&self, commit: &str) -> Result<()> {
        self.checkout(commit)?;
        self.work(
            "building the packer",
            &[
                "cargo",
                "build",
                "-q",
                "--profile",
                PROFILE,
                "--locked",
                "-p",
                "baylee-ops",
                "--bin",
                "baylee-server-package",
            ],
            |_| {},
        )
    }

    fn packer(&self) -> String {
        format!("{}/target/{PROFILE}/baylee-server-package", self.src)
    }
}

/// This checkout's `HEAD`, which is all that travels.
fn head(local: &Local) -> Result<String> {
    let head = local.git(&["rev-parse", "HEAD"])?;
    if !local
        .git(&["status", "--porcelain", "--untracked-files=no"])?
        .is_empty()
    {
        eprintln!(
            "staging: uncommitted changes stay here; this is {}",
            &head[..10.min(head.len())]
        );
    }
    Ok(head)
}

/// `cargo dev staging key`.
pub fn key(hosts: &Hosts) -> Result<i32> {
    let local = Local {
        root: run::enter_root()?,
    };
    let head = head(&local)?;
    review::check(&local, &head)?;
    let builder = Builder::of(hosts)?;
    There {
        host: builder.host,
        src: &builder.src,
    }
    .bring(&local, &head)?;
    let _turn = Turn::take(builder.host, builder.dir)?;
    builder.prepare(&head)?;
    builder.work(
        "the staging key",
        &[&builder.packer(), "staging-key", &builder.key()],
        |_| {},
    )?;
    Ok(0)
}

/// `cargo dev staging push`.
pub fn push(hosts: &Hosts, options: &Push) -> Result<i32> {
    let started = Instant::now();
    let local = Local {
        root: run::enter_root()?,
    };
    let head = head(&local)?;
    let mut steps = Steps::default();
    steps.run("whose commits these are", || review::check(&local, &head))?;
    let builder = Builder::of(hosts)?;
    let ended = steps_of_a_push(hosts, &builder, &local, &head, options, &mut steps);
    steps
        .0
        .push(("in all".into(), started.elapsed().as_secs_f64()));
    print!("{}", steps.table());
    let outcome = match ended {
        // A newer push is under way, which notes itself.
        Ok(None) => return Ok(0),
        Ok(Some(outcome)) => outcome,
        Err(error) => Outcome::Stopped(format!("{error:#}")),
    };
    println!("staging: {}", outcome.says(&head));
    let subject = local.git(&["log", "-1", "--format=%s"])?;
    builder.host.feed(
        "noting the push",
        &["tee", &status::note(builder.dir)],
        &status::record(&head, &subject, &outcome, &steps),
    )?;
    Ok(i32::from(!outcome.good()))
}

/// Every step up to the new version's answer; `None` when a newer push
/// replaced this one while it waited.
fn steps_of_a_push(
    hosts: &Hosts,
    builder: &Builder<'_>,
    local: &Local,
    head: &str,
    options: &Push,
    steps: &mut Steps,
) -> Result<Option<Outcome>> {
    let machine = &hosts.machine;
    let desktop = (options.client || options.client_only)
        .then(|| desktop::Targets::new(hosts, options))
        .transpose()?;
    steps.run(
        if options.client_only {
            "commits to builder"
        } else {
            "commits to both machines"
        },
        || {
            let to = |host, src| There { host, src }.bring(local, head);
            if options.client_only {
                return to(builder.host, &builder.src);
            }
            std::thread::scope(|scope| {
                let there = scope.spawn(|| to(machine, MACHINE_SRC));
                let here = to(builder.host, &builder.src);
                let there = there.join().unwrap_or_else(|_| bail!("a thread failed"));
                here.context("the builder")
                    .and(there.context("the machine"))
            })
        },
    )?;
    let turn = steps.run("waiting for the builder", || {
        Turn::of_push(builder.host, builder.dir, head)
    })?;
    let Some(turn) = turn else {
        return Ok(None);
    };
    if let Some(targets) = desktop {
        let summary = targets.publish(hosts, builder, local, head, steps)?;
        println!("staging: {summary}");
        if options.client_only {
            return Ok(Some(Outcome::Desktop(summary)));
        }
    }
    if !options.force
        && let Some(said) = machine.ask(&[DEPLOYER, "status"])?
        && status::outcome(&said, head, &[]) == Outcome::Answers
    {
        println!("staging: servers unchanged");
        return Ok(Some(Outcome::Answers));
    }
    servers(builder, machine, head, options.force, turn, steps)
}

fn servers(
    builder: &Builder<'_>,
    machine: &Host,
    head: &str,
    force: bool,
    turn: Turn,
    steps: &mut Steps,
) -> Result<Option<Outcome>> {
    steps.run("checkout and packer", || {
        builder.host.must(
            "emptying the last package",
            &["rm", "-rf", "--", &builder.out()],
        )?;
        builder.prepare(head)
    })?;
    eprintln!("staging: building, packing and signing");
    builder.work(
        "the quick build",
        &[
            &builder.packer(),
            "quick",
            &builder.out(),
            "--commit",
            head,
            "--key",
            &builder.key(),
        ],
        |line| steps.hear(line),
    )?;
    steps.run("sending the package", || {
        machine.must("emptying the last one", &["rm", "-rf", "--", INCOMING])?;
        machine.must("making room", &["mkdir", "-m", "700", "--", INCOMING])?;
        pipe(
            "sending the package",
            builder
                .host
                .command(&["tar", "-c", "-f", "-", "-C", &builder.out(), "."]),
            machine.command(&["tar", "-x", "-f", "-", "--no-same-owner", "-C", INCOMING]),
        )
    })?;
    let (deployer, staged) = steps.run("deploying", || {
        let deployer = deployer(machine)?;
        let staged = stage(machine, &deployer, head, force)?;
        Ok((deployer, staged))
    })?;
    // The next push may build while this one's gateway comes up.
    drop(turn);
    let outcome = match staged {
        Staged::Stopped(why) => Outcome::Stopped(why),
        Staged::Took(said) => steps.run("the new version's answer", || {
            answer(machine, &deployer, head, &said)
        })?,
    };
    machine.must("emptying the package", &["rm", "-rf", "--", INCOMING])?;
    Ok(Some(outcome))
}

/// What `baylee-deploy stage` did.
#[derive(Debug, PartialEq, Eq)]
enum Staged {
    /// It took the package: deployed, or waiting. Everything it said.
    Took(Vec<String>),
    /// It refused the package or stopped on the way, for this reason.
    Stopped(String),
}

/// The machine's own deployer, which checks the package with what was
/// installed before it. Where there is none, or one from before `--from`, it
/// is taken out of the package, as `cargo dev deploy` takes the commit's: a
/// first time, for whoever reaches the machine as its operator.
fn deployer(machine: &Host) -> Result<String> {
    let usage = machine
        .command(&[DEPLOYER, "help"])
        .output()
        .context("running ssh")?;
    if String::from_utf8_lossy(&usage.stderr).contains("--from <dir>") {
        return Ok(DEPLOYER.into());
    }
    eprintln!(
        "staging: the machine has no deployer that takes a folder; the package's own does it"
    );
    let files = machine.must("reading the package", &["ls", INCOMING])?;
    let archive = files
        .lines()
        .find(|name| name.ends_with(".tar.gz"))
        .context("the package has no archive")?;
    let archive = format!("{INCOMING}/{archive}");
    machine.must(
        "unpacking the deployer",
        &[
            "tar",
            "-x",
            "-z",
            "-f",
            &archive,
            "-C",
            INCOMING,
            "baylee-deploy",
        ],
    )?;
    Ok(format!("{INCOMING}/baylee-deploy"))
}

/// Runs `baylee-deploy stage` there, again while another deploy has the
/// lock (the timer's, once a minute).
fn stage(machine: &Host, deployer: &str, commit: &str, force: bool) -> Result<Staged> {
    let mut words = vec![deployer, "stage", commit, "--from", INCOMING];
    words.extend(force.then_some("--force"));
    for _ in 0..BUSY_TRIES {
        let mut said = Vec::new();
        match machine.show(&words, |line| said.push(line.to_owned()))? {
            Some(0) => return Ok(Staged::Took(said)),
            Some(BUSY)
                if said
                    .iter()
                    .any(|line| line.contains("another deploy is running")) =>
            {
                std::thread::sleep(Duration::from_secs(2));
            }
            _ => return Ok(Staged::Stopped(status::last_word(&said))),
        }
    }
    bail!("another deploy on the staging machine does not end")
}

/// Asks the machine until the new version answers, or answers at once with
/// what the deploy waits for.
fn answer(machine: &Host, deployer: &str, commit: &str, said: &[String]) -> Result<Outcome> {
    for _ in 0..ANSWER_TRIES {
        let status = machine.must("asking for its state", &[deployer, "status"])?;
        match status::outcome(&status, commit, said) {
            Outcome::Silent => std::thread::sleep(Duration::from_secs(1)),
            outcome => return Ok(outcome),
        }
    }
    Ok(Outcome::Silent)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_builder_s_own_steps_join_the_table() {
        let mut steps = Steps::default();
        steps.run("one", || Ok(())).unwrap();
        steps.hear("STEP engine standard-loops 12.5");
        steps.hear("baylee-server-package: STEP x 1");
        steps.hear("STEP nothing");
        steps.hear("STEP engine fast");
        assert!(steps.run("lost", || -> Result<()> { bail!("no") }).is_err());
        assert_eq!(
            steps.table(),
            "    0.0 s  one\n   12.5 s  engine standard-loops\n"
        );
    }

    /// A deploy that has the lock is waited for; a refusal is not tried
    /// again, whatever status it ends with.
    #[cfg(unix)]
    #[test]
    fn only_a_busy_machine_is_asked_again() {
        let dir = tempfile::tempdir().unwrap();
        let at = |name: &str| dir.path().join(name).to_str().unwrap().to_owned();
        let machine = Host::here("machine");
        let deployer = |name: &str, script: &str| {
            std::fs::write(at(name), script).unwrap();
            format!("{}/{name}", dir.path().display())
        };
        // `stage` runs its words as they are, so the stand-in is a shell's
        // script by way of `sh`: written by one process, run by another.
        let run = |name: &str, script: &str| {
            let script = deployer(name, script);
            let link = at(&format!("{name}.run"));
            machine
                .must("linking", &["install", "-m", "755", &script, &link])
                .unwrap();
            stage(&machine, &link, "abc", true)
        };
        let count = at("count");
        let said = run(
            "busy",
            &format!(
                "#!/bin/sh\necho x >> {count}\nif [ $(wc -l < {count}) -lt 2 ]; then echo 'baylee-deploy: another deploy is running'; exit 75; fi\necho \"$@\"\n"
            ),
        )
        .unwrap();
        let took = vec![format!("stage abc --from {INCOMING} --force")];
        assert_eq!(said, Staged::Took(took));
        for (name, code) in [("refused", 1), ("other", 75)] {
            let script = format!("#!/bin/sh\necho 'baylee-deploy: no, {name}'\nexit {code}\n");
            let stopped = Staged::Stopped(format!("no, {name}"));
            assert_eq!(run(name, &script).unwrap(), stopped);
        }
    }
}
