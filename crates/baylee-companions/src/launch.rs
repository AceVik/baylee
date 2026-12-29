//! The program the operator started, for as long as the machine runs it: it
//! picks the release that is to run and starts that release's own program as
//! the supervisor.
//!
//! Nobody can reach the people who run other gateways, so the supervisor, which
//! fetches and installs releases, has to come with the release like everything
//! else. What the operator started is never written over; it stays as the
//! parent, with its process number, whatever is installed later:
//!
//! - **Which** ([`Launch::choose`]): the installed release, or the new one on
//!   trial, where it is newer than this program, not bad, and still what was
//!   signed. Else this program is the supervisor itself.
//! - **The next one**: a supervisor with a newer release writes the record,
//!   stops its parts and ends with [`EXIT_NEXT`]; what the record names then is
//!   started.
//! - **The trial** ([`crate::record::Trial`]): the judge of a new release is the
//!   program that was there before it. It counts the ends nobody ordered, waits
//!   only so long for a supervisor that says nothing, and goes back.
//!
//! This is the one piece no update replaces, so it stays small, and what it
//! shares with a supervisor of another release is only ever added to
//! ([`crate::wire`]).

use crate::child::Start;
use crate::locks;
use crate::record::{Moment, Record};
use crate::store::{Held, Store};
use crate::supervisor::{End, Setup, blocking, supervise};
use crate::wire::{
    Choice, EXIT_NEXT, EXIT_NO_DATABASE, LAUNCHED_VAR, LAUNCHER_KEYS_VAR, LAUNCHER_VERSION_VAR,
    Mode,
};
use baylee_package::Refused;
use semver::Version;
use std::ffi::OsString;
use std::path::PathBuf;
use std::pin::Pin;
use std::time::{Duration, Instant};

/// From this exit code on a signal ended a process ([`crate::child`]).
const KILLED: i32 = 128;

/// What becomes of a release of Baylee's whose signature the operator's own
/// program cannot check. That program is never replaced from here. Said only
/// where a program that knows the key has checked it: who would believe it of
/// any other release could be sent to fetch anything.
pub(crate) const NEEDS_A_PROGRAM: &str = "this release needs a newer program from you: the one \
    you started knows no key it is signed with. Get the gateway's program from \
    github.com/AceVik/baylee and nowhere else, check its signature as docs/guide/gateway.md there \
    says, and start that";

/// Where packages and the record lie, or why this run goes without.
#[derive(Debug)]
pub(crate) struct Ground {
    pub(crate) state: Option<PathBuf>,
    pub(crate) store: Option<Store>,
    pub(crate) none: Option<String>,
}

/// The order to stop, which can be asked after again.
struct Order<F> {
    future: Pin<Box<F>>,
    given: bool,
}

impl<F: Future<Output = ()>> Order<F> {
    async fn given(&mut self) {
        if !self.given {
            self.future.as_mut().await;
            self.given = true;
        }
    }

    /// Waits for `how_long`; whether the order came meanwhile.
    async fn within(&mut self, how_long: Duration) -> bool {
        tokio::time::timeout(how_long, self.given()).await.is_ok()
    }
}

/// Runs a whole Baylee until `stop` or until its gateway ends; the exit code.
///
/// # Errors
/// One sentence when nothing could be started: a setting that is none, no
/// private directory, no gateway.
pub async fn run(setup: Setup, stop: impl Future<Output = ()>) -> Result<i32, String> {
    let setup = std::sync::Arc::new(setup);
    Mode::from_env(setup.text(crate::parts::UPDATES_VAR).as_deref())?;
    let launched = setup.text(LAUNCHED_VAR).is_some();
    let ground = crate::supervisor::ground(&setup);
    let _here = match &ground.state {
        // Whoever started this one has it to themselves already.
        Some(state) if launched => locks::at_work(state),
        Some(state) => {
            locks::prepare(state);
            locks::alone(state)?
        }
        None => None,
    };
    let launch = Launch {
        setup,
        ground,
        launched,
    };
    let order = Order {
        future: Box::pin(async {
            if launched {
                tokio::select! {
                    () = stop => {}
                    () = pipe_closed() => {}
                }
            } else {
                stop.await;
            }
        }),
        given: false,
    };
    launch.run(order).await
}

/// Resolves when whoever started this program closed its standard input or is
/// gone.
async fn pipe_closed() {
    let (tell, told) = tokio::sync::oneshot::channel::<()>();
    let listening = std::thread::Builder::new()
        .name("launcher".into())
        .spawn(move || {
            // Nothing is said to a supervisor; later words are read over.
            let _ = std::io::copy(&mut std::io::stdin().lock(), &mut std::io::sink());
            drop(tell);
        });
    if let Err(e) = listening {
        tracing::error!("nobody can listen for the order to stop: {e}");
    }
    let _ = told.await;
}

/// What the record says is to run.
enum Next {
    /// This, and whether it is on trial.
    Runs(Box<Held>, bool),
    /// Another than it said before.
    Other,
}

struct Launch {
    setup: std::sync::Arc<Setup>,
    ground: Ground,
    /// Another program started this one and judges it.
    launched: bool,
}

impl Launch {
    async fn run<F: Future<Output = ()>>(self, mut order: Order<F>) -> Result<i32, String> {
        let mut pause = self.setup.pace.again;
        let mut broken = Vec::new();
        loop {
            self.vacant().await?;
            if order.within(Duration::ZERO).await {
                return Ok(0);
            }
            let mut record = self.record();
            let Some((held, on_trial)) = self.choose(&mut record, &broken).await else {
                match supervise(&self.setup, &self.ground, order.given()).await? {
                    End::Told => return Ok(0),
                    End::Gateway(code) => return Ok(code),
                    End::Next if self.launched => return Ok(EXIT_NEXT),
                    End::Next => continue,
                }
            };
            let version = held.version.clone();
            let since = Instant::now();
            let (code, came_up) = match self.child(&held, on_trial, &mut order).await {
                Ok(None) => return Ok(0),
                Ok(Some(ended)) => ended,
                Err(e) if on_trial => {
                    tracing::error!("release {version} does not start: {e}");
                    (1, false)
                }
                Err(e) => {
                    tracing::error!("the installed release {version} does not start: {e}");
                    broken.push(version);
                    continue;
                }
            };
            drop(held);
            if code >= KILLED {
                // Its gateway is still storing its games, and in a container
                // it ends with this program.
                tracing::error!("the supervisor of release {version} was killed");
                self.vacant().await?;
            }
            if code == EXIT_NEXT {
                pause = self.setup.pace.again;
                continue;
            }
            // As its supervisor left it: it may have shown enough meanwhile.
            let mut record = self.record();
            if !on_trial || record.trial.is_none() {
                return Ok(code);
            }
            if code == 0 || code == EXIT_NO_DATABASE {
                record.excused();
                self.write(&record);
                return Ok(code);
            }
            if came_up {
                record.seen_up();
            }
            record.found(&Moment::now());
            if let Some(why) = record.failed(true) {
                self.back(&mut record, why);
            } else {
                self.write(&record);
                if since.elapsed() >= self.setup.pace.steady {
                    pause = self.setup.pace.again;
                }
                tracing::error!(
                    "release {version} is on trial and ended by itself (code {code}); it is \
                     started again in {} s",
                    pause.as_secs()
                );
                order.within(pause).await;
                pause = (pause * 2).min(self.setup.pace.again_most);
            }
        }
    }

    /// Waits until nobody of an earlier start is left here: a gateway whose
    /// supervisor was killed still stores its games, and one beside it would
    /// find its port and its rows taken and be blamed for that.
    async fn vacant(&self) -> Result<(), String> {
        let Some(state) = self.ground.state.as_deref().filter(|_| !self.launched) else {
            return Ok(());
        };
        let pace = &self.setup.pace;
        let until = Instant::now() + (pace.gateway_stops + pace.part_stops) * 2;
        let mut waits = false;
        while !locks::vacant(state) {
            if !std::mem::replace(&mut waits, true) {
                tracing::warn!("the gateway of before is still there and stores its games");
            }
            if Instant::now() > until {
                return Err(format!(
                    "a gateway of an earlier start is still at work on {}: end it first",
                    state.display()
                ));
            }
            tokio::time::sleep(pace.tick).await;
        }
        Ok(())
    }

    fn record(&self) -> Record {
        self.ground
            .state
            .as_deref()
            .map_or_else(Record::default, Record::read)
    }

    fn write(&self, record: &Record) -> bool {
        let Some(state) = &self.ground.state else {
            return false;
        };
        let written = record.write(state);
        if let Err(e) = &written {
            tracing::error!("{}: {e}", state.display());
        }
        written.is_ok()
    }

    fn back(&self, record: &mut Record, why: String) {
        if let Some(trial) = &record.trial {
            tracing::error!(
                "release {} {why}: back to {}, and it is not tried again",
                trial.version,
                trial.before
            );
        }
        record.give_up(why);
        self.write(record);
    }

    /// The release that takes this program's place, checked, and whether it is
    /// on trial; `None` where this program is the supervisor. Never an older
    /// one than this program: an operator's newer file wins.
    async fn choose(&self, record: &mut Record, broken: &[Version]) -> Option<(Held, bool)> {
        if self.launched {
            // Which release runs is for the one that started this program.
            return None;
        }
        loop {
            match self.next(record, broken).await {
                Some(Next::Runs(held, on_trial)) => return Some((*held, on_trial)),
                // What ran before that one may be on trial itself.
                Some(Next::Other) => {}
                None => return None,
            }
        }
    }

    async fn next(&self, record: &mut Record, broken: &[Version]) -> Option<Next> {
        let (state, store) = (self.ground.state.as_ref()?, self.ground.store.as_ref()?);
        if self.setup.mode(&Choice::read(state)) == Mode::Off {
            return None;
        }
        let newer = |version: &String| {
            Version::parse(version)
                .is_ok_and(|version| version > self.setup.version && !broken.contains(&version))
        };
        match record.trial.as_ref().map(|trial| newer(&trial.version)) {
            Some(true) => {
                record.found(&Moment::now());
                if let Some(why) = record.failed(false) {
                    self.back(record, why);
                }
            }
            // An operator's newer file has overtaken it.
            Some(false) => {
                record.trial = None;
                self.write(record);
            }
            None => {}
        }
        let trial = record.trial.as_ref().map(|trial| trial.version.clone());
        let installed = [&record.current, &record.previous];
        let wanted = trial.into_iter().map(|version| (version, true)).chain(
            installed
                .into_iter()
                .flatten()
                .map(|version| (version.clone(), false)),
        );
        let wanted: Vec<_> = wanted
            .filter(|(version, _)| newer(version) && !record.is_bad(version))
            .collect();
        for (version, on_trial) in wanted {
            let (store, name) = (store.clone(), version.clone());
            let held = match blocking(move || store.taken(&name)).await {
                Ok(held) => held,
                Err(why) if on_trial => {
                    if self.no_trial(record, &version, why.as_ref()) {
                        return Some(Next::Other);
                    }
                    continue;
                }
                Err(_) => {
                    tracing::warn!(
                        "release {version} was installed here and is not usable any more"
                    );
                    continue;
                }
            };
            if on_trial {
                record.starts(Moment::now());
                // A start nobody can count is none, but one that has come up
                // before is not kept away by a full disk.
                if !self.write(record) && record.current.as_ref() != Some(&version) {
                    return None;
                }
            }
            tracing::info!(
                "release {version} is installed and is started in place of this program's {}",
                self.setup.version
            );
            return Some(Next::Runs(Box::new(held), on_trial));
        }
        None
    }

    /// The release on trial is not to be started, and why; whether its trial is
    /// over with that.
    fn no_trial(&self, record: &mut Record, version: &str, why: Option<&Refused>) -> bool {
        if matches!(why, Some(Refused::UnknownKey)) {
            // The one before it says so too, on the page, and brings it no more
            // (`Setup::launcher_keys`).
            tracing::error!("release {version}: {NEEDS_A_PROGRAM}");
            record.leave();
            self.write(record);
            return true;
        }
        record.starts(Moment::default());
        if let Some(trial) = &mut record.trial {
            trial.fault = Some("its package was not usable".into());
        }
        if let Some(why) = record.failed(false) {
            self.back(record, why);
            true
        } else {
            tracing::error!("release {version} is not usable; the one before it runs again");
            self.write(record);
            false
        }
    }

    /// Runs `held`'s own program as the supervisor until it ends: its code and
    /// whether it had come up, or `None` when it was told to stop.
    async fn child<F: Future<Output = ()>>(
        &self,
        held: &Held,
        on_trial: bool,
        order: &mut Order<F>,
    ) -> std::io::Result<Option<(i32, bool)>> {
        let pace = &self.setup.pace;
        let mut env: Vec<(OsString, OsString)> = self
            .setup
            .env
            .iter()
            .filter(|(name, _)| {
                ![LAUNCHED_VAR, LAUNCHER_KEYS_VAR, LAUNCHER_VERSION_VAR]
                    .iter()
                    .any(|own| name == own)
            })
            .cloned()
            .collect();
        env.push((LAUNCHED_VAR.into(), "1".into()));
        let keys = self.setup.source.keys().iter();
        let keys: Vec<_> = keys.map(baylee_package::public_text).collect();
        env.push((LAUNCHER_KEYS_VAR.into(), keys.join(",").into()));
        let own = self.setup.version.to_string();
        env.push((LAUNCHER_VERSION_VAR.into(), own.into()));
        let mut child = Start {
            name: "supervisor",
            program: held.program("baylee-gateway"),
            env,
            part: None,
        }
        .spawn()?;
        // It gives itself up first; this is for one that does nothing at all.
        let late = Instant::now() + pace.healthy + pace.healthy / 4;
        let mut waits = on_trial;
        // What it stops takes its time first.
        let within = pace.gateway_stops + pace.part_stops * 2;
        loop {
            tokio::select! {
                biased;
                () = order.given() => {
                    child.stop(within).await;
                    return Ok(None);
                }
                _ = child.ended() => return Ok(Some((child.code(), !waits))),
                () = tokio::time::sleep(pace.tick), if waits => {
                    // The lock says it where a full disk takes no record.
                    let up = self.ground.state.as_deref().is_some_and(locks::is_up);
                    if up || self.record().trial.is_none_or(|trial| trial.up) {
                        waits = false;
                    } else if Instant::now() > late {
                        tracing::error!("release {} says nothing and is stopped", held.version);
                        child.stop(within).await;
                        return Ok(Some((1, false)));
                    }
                }
            }
        }
    }
}
