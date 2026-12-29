//! The parent of a whole Baylee: it starts the serving gateway and then the
//! parts, keeps the parts running, and puts a newer release in their place.
//!
//! It listens on nothing, opens no database and talks to nobody but GitHub.
//! When the gateway ends by itself, so does everything: a person or systemd
//! sees what they would see without it.

use crate::assemble::{Set, assemble};
use crate::child::{Running, Start};
use crate::fetch::Source;
use crate::parts::{COMPANIONS_VAR, EVERY_CHILD, PACKAGES_VAR, PARTS, Part, UPDATES_VAR, Whose};
use crate::parts::{off, plan};
use crate::store::{Held, Store};
use crate::update::{Errands, News, Now, Record, siblings, unix_now};
use crate::wire::{
    Choice, EXIT_AGAIN, LATER_SCHEMA_VAR, Mode, Row, SUPERVISED_STATE_VAR, SUPERVISED_VAR, Says,
    Stage, State, Told, socket,
};
use semver::Version;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::{mpsc, watch};

/// The part this release starts. A second entry of [`PARTS`] makes this a
/// list of running ones.
const AGENT: &Part = &PARTS[0];

/// How long things take, and how often.
#[derive(Clone, Debug)]
pub struct Pace {
    /// How often the gateway's word is read.
    pub tick: Duration,
    /// How often a newer release is looked for: twelve questions an hour, of
    /// the sixty GitHub answers a caller without a name.
    pub look: Duration,
    /// The first pause after an errand that failed, doubling.
    pub retry: Duration,
    /// The longest pause before the running version's own package is tried
    /// again.
    pub retry_most: Duration,
    /// How long the parts wait for the first word about that package.
    pub first_word: Duration,
    /// How long a new release has to come up.
    pub healthy: Duration,
    /// The first pause before a part is started again, doubling to `again_most`.
    pub again: Duration,
    /// The longest.
    pub again_most: Duration,
    /// After this long without a fault the pauses begin anew.
    pub steady: Duration,
    /// How long the gateway has to store its games when it is stopped.
    pub gateway_stops: Duration,
    /// How long a part has to stop.
    pub part_stops: Duration,
}

impl Default for Pace {
    fn default() -> Self {
        let secs = Duration::from_secs;
        Self {
            tick: secs(2),
            look: secs(5 * 60),
            retry: secs(60),
            retry_most: secs(3600),
            first_word: secs(20),
            healthy: secs(15 * 60),
            again: secs(1),
            again_most: secs(60),
            steady: secs(10 * 60),
            gateway_stops: secs(30),
            part_stops: secs(10),
        }
    }
}

/// What the supervisor is started with.
#[derive(Debug)]
pub struct Setup {
    /// The gateway's program: on Linux the open file of this process, so
    /// that one replaced meanwhile mixes no versions.
    pub gateway: PathBuf,
    /// Where the other programs of an installation lie.
    pub beside: PathBuf,
    /// This program's version.
    pub version: Version,
    /// Its commit.
    pub commit: String,
    /// Built from a changed tree.
    pub dirty: bool,
    /// Its whole stamp (`baylee_build::short`).
    pub build: String,
    /// The operator's environment.
    pub env: Vec<(OsString, OsString)>,
    /// Where packages come from.
    pub source: Source,
    /// How long things take.
    pub pace: Pace,
}

impl Setup {
    /// This process's own.
    ///
    /// # Errors
    /// Its own program cannot be found.
    pub fn here() -> std::io::Result<Self> {
        let exe = std::env::current_exe()?;
        let open = Path::new("/proc/self/exe");
        Ok(Self {
            beside: exe.parent().unwrap_or(Path::new("/")).to_owned(),
            gateway: if cfg!(target_os = "linux") && open.exists() {
                open.to_owned()
            } else {
                exe
            },
            version: Version::parse(baylee_build::VERSION).map_err(std::io::Error::other)?,
            commit: baylee_build::COMMIT.into(),
            dirty: baylee_build::DIRTY,
            build: baylee_build::short().into(),
            env: std::env::vars_os().collect(),
            source: Source::chosen(),
            pace: Pace::default(),
        })
    }

    fn var(&self, name: &str) -> Option<&OsStr> {
        self.env
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_os_str())
            .filter(|v| !v.is_empty())
    }

    fn text(&self, name: &str) -> Option<String> {
        self.var(name).map(|v| v.to_string_lossy().into_owned())
    }

    /// Whether this program is of `held`'s commit, unchanged.
    pub(crate) fn is_of(&self, held: &Held) -> bool {
        !self.dirty && held.manifest.commit == self.commit
    }

    /// Whether the archive of this version's package, signed at `commit`, is
    /// of use: for the ranked engine where this gateway is of that commit,
    /// and otherwise where something is missing beside it.
    pub(crate) fn wants(&self, commit: &str) -> bool {
        let ranked = !off(self.text("BAYLEE_RANKED_HOST").as_deref());
        (ranked && !self.dirty && commit == self.commit) || !siblings(self)
    }

    /// What happens to a newer release: the operator's word, else the
    /// administrator's, else it is installed.
    pub(crate) fn mode(&self, choice: &Choice) -> Mode {
        self.fixed_mode()
            .unwrap_or_else(|| choice.mode.unwrap_or_default())
    }

    fn fixed_mode(&self) -> Option<Mode> {
        // Checked when the supervisor started.
        Mode::from_env(self.text(UPDATES_VAR).as_deref())
            .ok()
            .flatten()
    }

    /// Whether anything is to be started beside the gateway at all.
    #[must_use]
    pub fn supervises(&self) -> bool {
        plan(|name| self.text(name))
            .iter()
            .any(|(_, whose)| *whose == Whose::Ours)
    }
}

/// A set that waits to take the place of the running one.
#[derive(Debug)]
struct Next {
    set: Set,
    /// It is a newer release, not only the engines of this one.
    update: bool,
    /// The database change that leaves no way back.
    bars: Option<String>,
}

struct Supervisor {
    setup: Arc<Setup>,
    run: tempfile::TempDir,
    state: Option<PathBuf>,
    store: Option<Store>,
    token: String,
    record: Record,
    told: Told,
    set: Set,
    gateway: Running,
    agent: Option<Running>,
    /// When the agent may be started, and the pause after the next fault.
    due: Instant,
    pause: Duration,
    next: Option<Next>,
    now: watch::Sender<Now>,
    swept: Option<Instant>,
}

/// Why the loop ended.
enum End {
    /// The order to stop.
    Told,
    /// The gateway ended, with this code.
    Gateway(i32),
}

/// Runs a whole Baylee until `stop` or until its gateway ends; the exit code.
///
/// # Errors
/// One sentence when nothing could be started: a setting that is none, no
/// private directory, no gateway.
pub async fn run(setup: Setup, stop: impl Future<Output = ()>) -> Result<i32, String> {
    let setup = Arc::new(setup);
    let locked = Mode::from_env(setup.text(UPDATES_VAR).as_deref())?;
    let (state, store, none) = ground(&setup);
    let run = run_directory(&setup, state.as_deref())
        .map_err(|e| format!("no private directory for the parts' socket: {e}"))?;

    let record = state.as_deref().map_or_else(Default::default, Record::read);
    let choice = state.as_deref().map_or_else(Default::default, Choice::read);
    let (first, held) = {
        let (setup, store, record) = (setup.clone(), store.clone(), record.clone());
        let off = setup.mode(&choice) == Mode::Off;
        blocking(move || {
            let held = store
                .as_ref()
                .filter(|_| !off)
                .and_then(|store| installed(&setup, store, &record));
            let own = held.is_some();
            (assemble(&setup, store.as_ref(), held.map(Arc::new)), own)
        })
        .await
    };
    if held {
        tracing::info!(
            "release {} is installed and is started in place of this program's {}",
            first.version,
            setup.version
        );
    }
    let package = is_package(&setup, &first).await;
    let (now, _) = watch::channel(Now {
        version: first.version.clone(),
        package,
        gateway: gateway_of(&setup, &first),
    });
    let mut told = Told::default();
    told.update.mode = setup.mode(&choice);
    told.update.locked = locked.is_some();
    let token = token().map_err(|e| format!("no randomness for the agent's token: {e}"))?;
    let gateway = start_gateway(&setup, &run, state.as_deref(), &record, &token, &first)
        .map_err(|e| format!("the gateway does not start: {e}"))?;

    let (news, mut heard) = mpsc::channel(8);
    let mut errands = Vec::new();
    let waits = store.is_some() && first.own.is_none();
    if let (Some(store), Some(state)) = (&store, &state) {
        let errand = Errands {
            setup: setup.clone(),
            store: store.clone(),
            state: state.clone(),
            news,
        };
        if waits {
            errands.push(tokio::spawn(errand.clone().own()));
        }
        errands.push(tokio::spawn(errand.look(now.subscribe())));
    }
    let pause = setup.pace.again;
    let due = Instant::now()
        + if waits {
            setup.pace.first_word
        } else {
            Duration::ZERO
        };
    let mut it = Supervisor {
        setup,
        run,
        state,
        store,
        token,
        record,
        told,
        set: first,
        gateway,
        agent: None,
        due,
        pause,
        next: None,
        now,
        swept: None,
    };
    it.row(none);
    tokio::pin!(stop);
    let end = it.watch(&mut heard, stop.as_mut()).await;
    for errand in errands {
        errand.abort();
    }
    let code = match end {
        End::Told => {
            it.stop_gateway().await;
            0
        }
        End::Gateway(code) => code,
    };
    it.stop_agent().await;
    Ok(code)
}

/// The state directory and the store in it, or why this run goes without.
fn ground(setup: &Setup) -> (Option<PathBuf>, Option<Store>, Option<String>) {
    let root = crate::state::is_root();
    if root {
        tracing::warn!("Baylee runs as root; a user of its own for it is safer");
    }
    let fetches = if off(setup.text(PACKAGES_VAR).as_deref()) {
        Err(format!("{PACKAGES_VAR}=off: no package is fetched"))
    } else {
        setup.source.fits()
    };
    let opened = fetches.and_then(|()| {
        let state = crate::state::open(crate::state::place(|name| setup.text(name), root))?;
        let store = Store::open(&state, setup.source.keys().to_vec())
            .map_err(|e| format!("{}: {e}", state.display()))?;
        Ok((state, store))
    });
    match opened {
        Ok((state, store)) => (Some(state), Some(store), None),
        Err(why) => {
            tracing::info!("only what lies beside the gateway is started: {why}");
            (None, None, Some(why))
        }
    }
}

/// The installed release that takes this program's place: a newer one than
/// this, which came up here before. An operator's newer file wins over it.
fn installed(setup: &Setup, store: &Store, record: &Record) -> Option<Held> {
    let current = record.current.as_deref()?;
    let newer = Version::parse(current).ok()? > setup.version;
    let held = newer.then(|| store.held(current))?;
    if held.is_none() {
        tracing::warn!(
            "release {current} was installed here and is not usable any more: this program's {} \
             is started",
            setup.version
        );
    }
    held
}

fn gateway_of(setup: &Setup, set: &Set) -> PathBuf {
    set.gateway.as_ref().map_or_else(
        || setup.gateway.clone(),
        |held| held.program("baylee-gateway"),
    )
}

/// Whether the running gateway is a package's own program, unchanged: by its
/// bytes, since a marker could be forgotten or forged.
async fn is_package(setup: &Setup, set: &Set) -> bool {
    if set.gateway.is_some() {
        return true;
    }
    let Some(digest) = set
        .own
        .as_ref()
        .and_then(|held| held.digest("baylee-gateway").map(str::to_owned))
    else {
        return false;
    };
    let own = setup.gateway.clone();
    blocking(move || baylee_package::file_id(&own).is_ok_and(|(sha, _)| sha == digest)).await
}

/// 32 bytes of the system's, as hex; only ever in memory and in the two
/// children's own environment.
fn token() -> Result<String, getrandom::Error> {
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes)?;
    Ok(baylee_package::hex(&bytes))
}

/// A directory of this run's own, 0700, for the socket and the gateway's
/// word: in the state directory where the path is short enough for a socket,
/// else where the user's sockets lie. One that a killed supervisor left is
/// cleared away.
fn run_directory(setup: &Setup, state: Option<&Path>) -> std::io::Result<tempfile::TempDir> {
    const LONGEST: usize = 70;
    const LEFT: Duration = Duration::from_hours(24);
    let dir = |name: &str| {
        setup
            .text(name)
            .and_then(|dirs| dirs.split(':').next().map(PathBuf::from))
            .filter(|dir| dir.is_absolute())
    };
    let parent = state
        .map(Path::to_owned)
        .into_iter()
        .chain(dir("RUNTIME_DIRECTORY"))
        .chain(dir("XDG_RUNTIME_DIR"))
        .find(|dir| dir.as_os_str().len() <= LONGEST && dir.is_dir())
        .unwrap_or_else(std::env::temp_dir);
    for entry in std::fs::read_dir(&parent)?.flatten() {
        let says = entry.path().join(Says::FILE);
        let old = std::fs::metadata(says)
            .and_then(|about| about.modified())
            .is_ok_and(|at| at.elapsed().is_ok_and(|age| age > LEFT));
        if old && entry.file_name().to_string_lossy().starts_with(RUN) {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
    let mut builder = tempfile::Builder::new();
    builder.prefix(RUN);
    #[cfg(unix)]
    builder.permissions(std::os::unix::fs::PermissionsExt::from_mode(0o700));
    builder.tempdir_in(parent)
}

const RUN: &str = "baylee-run-";

fn socket_of(setup: &Setup, run: &Path) -> OsString {
    setup
        .var("BAYLEE_UNIX_SOCKET")
        .map_or_else(|| socket(run).into(), OsStr::to_owned)
}

fn start_gateway(
    setup: &Setup,
    run: &tempfile::TempDir,
    state: Option<&Path>,
    record: &Record,
    token: &str,
    set: &Set,
) -> std::io::Result<Running> {
    // The last gateway's word is not this one's.
    match std::fs::remove_file(run.path().join(Says::FILE)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    let mut env: Vec<(OsString, OsString)> = setup
        .env
        .iter()
        .filter(|(name, _)| {
            ![SUPERVISED_VAR, SUPERVISED_STATE_VAR, LATER_SCHEMA_VAR]
                .iter()
                .any(|own| name == own)
        })
        .cloned()
        .collect();
    let mut set_to = |name: &str, value: &OsStr| env.push((name.into(), value.to_owned()));
    set_to(SUPERVISED_VAR, run.path().as_os_str());
    set_to(AGENT.secret, OsStr::new(token));
    if cfg!(unix) {
        set_to("BAYLEE_UNIX_SOCKET", &socket_of(setup, run.path()));
    }
    if let Some(state) = state {
        set_to(SUPERVISED_STATE_VAR, state.as_os_str());
    }
    if record.reads_later(&set.version) {
        set_to(LATER_SCHEMA_VAR, OsStr::new("1"));
    }
    Start {
        name: "gateway",
        program: gateway_of(setup, set),
        env,
        part: false,
    }
    .spawn()
}

async fn blocking<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> T {
    tokio::task::spawn_blocking(work)
        .await
        .expect("the supervisor's own work does not panic")
}

impl Supervisor {
    async fn watch(
        &mut self,
        heard: &mut mpsc::Receiver<News>,
        mut stop: std::pin::Pin<&mut impl Future<Output = ()>>,
    ) -> End {
        self.tell().await;
        let mut tick = tokio::time::interval(self.setup.pace.tick);
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            let agent = async {
                match &mut self.agent {
                    Some(agent) => agent.ended().await,
                    None => std::future::pending().await,
                }
            };
            let end = tokio::select! {
                biased;
                () = stop.as_mut() => Some(End::Told),
                why = self.gateway.ended() => self.gateway_ended(&why).await,
                why = agent => {
                    self.agent_ended(&why).await;
                    None
                }
                Some(news) = heard.recv() => {
                    self.hear(news).await;
                    None
                }
                _ = tick.tick() => self.tick(stop.as_mut()).await,
            };
            if let Some(end) = end {
                return end;
            }
        }
    }

    /// Started again where it asked for that; else everything ends.
    async fn gateway_ended(&mut self, why: &str) -> Option<End> {
        let code = self.gateway.code();
        if code == EXIT_AGAIN {
            tracing::warn!("the gateway asks to be started again");
            // It asks because something outside it failed: a breath for it.
            tokio::time::sleep(self.setup.pace.again).await;
            match self.start_gateway() {
                Ok(()) => {
                    self.tell().await;
                    return None;
                }
                Err(e) => tracing::error!("the gateway does not start again: {e}"),
            }
        }
        if code != 0 {
            tracing::error!("the gateway ended ({why}), and everything with it");
        }
        Some(End::Gateway(code))
    }

    fn start_gateway(&mut self) -> std::io::Result<()> {
        self.gateway = start_gateway(
            &self.setup,
            &self.run,
            self.state.as_deref(),
            &self.record,
            &self.token,
            &self.set,
        )?;
        tracing::debug!(pid = self.gateway.id(), "the gateway is started");
        Ok(())
    }

    async fn agent_ended(&mut self, why: &str) {
        let steady = self
            .agent
            .take()
            .is_some_and(|agent| agent.since.elapsed() >= self.setup.pace.steady);
        if steady {
            self.pause = self.setup.pace.again;
        }
        tracing::warn!(
            "the agent ended ({why}); it is started again in {} s",
            self.pause.as_secs()
        );
        self.due = Instant::now() + self.pause;
        self.pause = (self.pause * 2).min(self.setup.pace.again_most);
        self.row(None);
        self.tell().await;
    }

    async fn hear(&mut self, news: News) {
        match news {
            News::Own => {
                self.due = self.due.min(Instant::now());
                let set = self.assembled(self.set.gateway.clone()).await;
                if self.agent.is_some() {
                    // Whether this is a package's program is known now, and an
                    // update need not wait for the restart below.
                    let package = is_package(&self.setup, &set).await;
                    self.now.send_if_modified(|now| {
                        let new = now.package != package;
                        now.package = package;
                        new
                    });
                    // Only what is new about the engines is worth a restart,
                    // and that waits until it costs nobody a game; a newer
                    // release that waits already brings its own.
                    if set.release != self.set.release && self.next.is_none() {
                        self.next = Some(Next {
                            set,
                            update: false,
                            bars: None,
                        });
                    }
                } else {
                    self.take(set).await;
                }
                self.row(None);
            }
            News::NoOwn(why) => {
                self.due = self.due.min(Instant::now());
                tracing::warn!("release {}: {why}", self.set.version);
                self.row(Some(why));
            }
            News::Looked {
                available,
                fetching,
                result,
                trouble,
            } => {
                let update = &mut self.told.update;
                if update.result.as_ref() != Some(&result) {
                    tracing::info!("updates: {result}");
                }
                update.looked_at = Some(unix_now());
                update.available = available;
                update.result = Some(result);
                update.trouble = trouble;
                if fetching {
                    update.stage = Stage::Fetching;
                } else if self.next.as_ref().is_none_or(|next| !next.update) {
                    update.stage = Stage::Idle;
                }
            }
            News::Ready { held, bars } => {
                let version = held.version.clone();
                let set = self.assembled(Some(held)).await;
                self.told.update.available = Some(version.to_string());
                self.told.update.result = Some(format!("release {version} is here and checked"));
                self.told.update.trouble = false;
                tracing::info!("release {version} is here and checked");
                self.next = Some(Next {
                    set,
                    update: true,
                    bars,
                });
                self.judge();
            }
        }
        self.tell().await;
    }

    async fn assembled(&self, gateway: Option<Arc<Held>>) -> Set {
        let (setup, store) = (self.setup.clone(), self.store.clone());
        blocking(move || assemble(&setup, store.as_ref(), gateway)).await
    }

    async fn take(&mut self, set: Set) {
        let package = is_package(&self.setup, &set).await;
        self.now.send_replace(Now {
            version: set.version.clone(),
            package,
            gateway: gateway_of(&self.setup, &set),
        });
        self.set = set;
    }

    /// How far the waiting release is, by what the administrator says now;
    /// whether it may be installed.
    fn judge(&mut self) -> bool {
        let choice = self
            .state
            .as_deref()
            .map_or_else(Default::default, Choice::read);
        self.told.update.mode = self.setup.mode(&choice);
        let Some(next) = &self.next else {
            return false;
        };
        if !next.update {
            return true;
        }
        self.told.update.stage = if self.told.update.mode != Mode::Install {
            Stage::Idle
        } else if next.bars.is_some() && choice.yes != Some(next.set.version.to_string()) {
            Stage::Asks
        } else {
            Stage::Ready
        };
        self.told.update.stage == Stage::Ready
    }

    async fn tick(&mut self, stop: std::pin::Pin<&mut impl Future<Output = ()>>) -> Option<End> {
        let before = self.told.clone();
        let says = Says::read(self.run.path());
        if self.agent.is_none()
            && self.set.whole()
            && Instant::now() >= self.due
            && let Some(says) = &says
        {
            self.start_agent(says);
        }
        let may = self.judge();
        self.row_state(says.as_ref());
        if self.told != before {
            self.tell().await;
        }
        let says = says?;
        if may && says.ok && says.holds.is_none() {
            // What it says of its games is as old as the last tick at most.
            let next = self.next.take()?;
            return self.switch(next, stop).await;
        }
        self.sweep(&says).await;
        None
    }

    fn start_agent(&mut self, says: &Says) {
        let Some((program, _)) = self.set.agent.clone() else {
            return;
        };
        let mut env: Vec<(OsString, OsString)> = self
            .setup
            .env
            .iter()
            .filter(|(name, _)| {
                name.to_str()
                    .is_some_and(|name| EVERY_CHILD.contains(&name) || AGENT.passes.contains(&name))
            })
            .cloned()
            .collect();
        let gateway = if cfg!(unix) {
            let mut address = OsString::from("unix:");
            address.push(socket_of(&self.setup, self.run.path()));
            address
        } else {
            format!("http://127.0.0.1:{}", says.port).into()
        };
        let (first, rest) = self.set.engines.split_first().expect("a whole set");
        let rest = std::env::join_paths(rest).unwrap_or_else(|_| {
            tracing::warn!("a path holds the list's separator: only one engine is offered");
            OsString::new()
        });
        env.push((SUPERVISED_VAR.into(), "1".into()));
        env.push((AGENT.secret.into(), self.token.clone().into()));
        env.push(("BAYLEE_GATEWAY".into(), gateway));
        env.push(("BAYLEE_ENGINE_BIN".into(), first.into()));
        env.push(("BAYLEE_ENGINE_BINS".into(), rest));
        let started = Start {
            name: AGENT.name,
            program,
            env,
            part: true,
        }
        .spawn();
        match started {
            Ok(agent) => {
                tracing::info!(pid = agent.id(), "the agent is started");
                self.agent = Some(agent);
                // Whose engines they are goes with the agent that has them.
                self.told.release.clone_from(&self.set.release);
            }
            Err(e) => {
                tracing::error!("the agent does not start: {e}");
                self.due = Instant::now() + self.pause;
                self.pause = (self.pause * 2).min(self.setup.pace.again_most);
            }
        }
    }

    async fn stop_gateway(&mut self) {
        let within = self.setup.pace.gateway_stops;
        self.gateway.stop(within).await;
    }

    async fn stop_agent(&mut self) {
        if let Some(mut agent) = self.agent.take() {
            agent.stop(self.setup.pace.part_stops).await;
        }
    }

    /// Puts `next` in the place of what runs: the gateway stops first, which
    /// stores its games, then the agent with its engines. The new ones have
    /// to come up, or the old ones are started again.
    async fn switch(
        &mut self,
        next: Next,
        mut stop: std::pin::Pin<&mut impl Future<Output = ()>>,
    ) -> Option<End> {
        let version = next.set.version.clone();
        if next.update {
            tracing::info!("release {version} takes the place of {}", self.set.version);
            self.record.newest = Some(version.to_string());
            if next.bars.is_some() {
                // No way back: from here on it is what runs, whatever comes.
                self.record.oldest = Some(version.to_string());
                self.record_installed(&version);
            } else if !self.write_record() {
                // Without this note a crash now would leave a database the
                // old gateway refuses.
                self.told.update.stage = Stage::Idle;
                self.told.update.result = Some("the state directory takes no file".into());
                self.told.update.trouble = true;
                return None;
            }
        }
        self.stop_gateway().await;
        self.stop_agent().await;
        self.pause = self.setup.pace.again;
        self.due = Instant::now();
        let old = std::mem::replace(&mut self.set, next.set);
        let came = tokio::select! {
            came = self.come_up() => came,
            () = stop.as_mut() => return Some(End::Told),
        };
        let Err(why) = came else {
            if next.update {
                if next.bars.is_none() {
                    self.record_installed(&version);
                }
                tracing::info!("release {version} is installed");
                self.told.update.result = Some(format!("release {version} was installed"));
                self.told.update.trouble = false;
                self.told.update.available = None;
            }
            self.told.update.stage = Stage::Idle;
            let set = std::mem::replace(&mut self.set, old);
            self.take(set).await;
            self.swept = None;
            self.row(None);
            self.tell().await;
            return None;
        };
        if next.bars.is_some() {
            tracing::error!(
                "release {version} does not come up ({why}), and the database has changed so \
                 that no older one can read it: restore the backup, or start again"
            );
            self.stop_gateway().await;
            return Some(End::Gateway(1));
        }
        tracing::error!(
            "release {version} does not come up ({why}): back to {}",
            old.version
        );
        self.stop_gateway().await;
        self.stop_agent().await;
        self.set = old;
        if next.update {
            self.record.bad.push(version.to_string());
            self.write_record();
            self.told.update.result = Some(format!(
                "release {version} did not come up here ({why}); {} runs again",
                self.set.version
            ));
            self.told.update.trouble = true;
        }
        self.told.update.stage = Stage::Idle;
        self.due = Instant::now();
        if let Err(e) = self.start_gateway() {
            tracing::error!("the gateway does not start again: {e}");
            return Some(End::Gateway(1));
        }
        self.row(None);
        self.tell().await;
        None
    }

    /// Starts the set and waits until its gateway answers and has its agent.
    async fn come_up(&mut self) -> Result<(), String> {
        self.start_gateway().map_err(|e| e.to_string())?;
        self.tell().await;
        let until = Instant::now() + self.setup.pace.healthy;
        loop {
            tokio::select! {
                why = self.gateway.ended() => return Err(format!("its gateway ended: {why}")),
                () = tokio::time::sleep(self.setup.pace.tick) => {}
            }
            if let Some(says) = Says::read(self.run.path()) {
                if self.agent.is_none() && Instant::now() >= self.due {
                    self.start_agent(&says);
                }
                if says.ok && says.agents > 0 {
                    return Ok(());
                }
            }
            if let Some(agent) = &mut self.agent
                && tokio::time::timeout(Duration::ZERO, agent.ended())
                    .await
                    .is_ok()
            {
                return Err("its agent ended".into());
            }
            if Instant::now() > until {
                return Err("it did not answer in time".into());
            }
        }
    }

    fn record_installed(&mut self, version: &Version) {
        self.record.previous = Some(self.now.borrow().version.to_string());
        self.record.current = Some(version.to_string());
        self.write_record();
    }

    fn write_record(&self) -> bool {
        let Some(state) = &self.state else {
            return false;
        };
        let written = self.record.write(state);
        if let Err(e) = &written {
            tracing::error!("{}: {e}", state.display());
        }
        written.is_ok()
    }

    /// Removes the packages nothing needs: not the running version's, not the
    /// one before it, not one a game was begun on.
    async fn sweep(&mut self, says: &Says) {
        const EVERY: Duration = Duration::from_mins(10);
        // The gateway has said more than once how it stands: its kept games
        // are back.
        if says.beat < 3 || self.swept.is_some_and(|at| at.elapsed() < EVERY) {
            return;
        }
        self.swept = Some(Instant::now());
        let Some(store) = self.store.clone() else {
            return;
        };
        let mut versions = vec![self.set.version.to_string(), self.setup.version.to_string()];
        versions.extend(self.record.previous.clone());
        versions.extend(self.record.current.clone());
        versions.extend(self.next.as_ref().map(|next| next.set.version.to_string()));
        let revisions = says.engine_revisions.clone();
        let keep = move |version: &str, commit: &str| {
            versions.iter().any(|v| v == version)
                || (!commit.is_empty() && revisions.iter().any(|r| r.starts_with(commit)))
        };
        self.set
            .others
            .retain(|held| keep(&held.version.to_string(), &held.manifest.commit[..12]));
        blocking(move || store.sweep(keep)).await;
        // The next agent is not handed a program that is gone.
        self.set.engines.retain(|engine| engine.is_file());
    }

    /// The agent's row, with why something is missing where it is.
    fn row(&mut self, why: Option<String>) {
        let source = self
            .set
            .agent
            .as_ref()
            .map_or_else(String::new, |(_, source)| source.clone());
        let had = self.told.parts.first().and_then(|row| row.say.clone());
        let missing = !self.set.whole();
        let say = self.set.note.clone().or(why).or_else(|| {
            missing.then(|| {
                had.unwrap_or_else(|| {
                    format!(
                        "no {} and engines beside the gateway: the release's are being fetched \
                         (BAYLEE_AGENT_TOKEN names your own agent, {COMPANIONS_VAR}=off none)",
                        AGENT.program
                    )
                })
            })
        });
        self.told.parts = vec![Row {
            part: AGENT.name.into(),
            state: State::Starting,
            source,
            say,
        }];
        self.told.update.installed = self.set.version.to_string();
        self.told.update.package = self.now.borrow().package;
        self.row_state(Says::read(self.run.path()).as_ref());
    }

    fn row_state(&mut self, says: Option<&Says>) {
        let up = self.agent.is_some() && says.is_some_and(|says| says.agents > 0);
        let whole = self.set.whole();
        if let Some(row) = self.told.parts.first_mut() {
            row.state = match (up, whole) {
                (true, _) => State::Running,
                (false, true) => State::Starting,
                (false, false) => State::Missing,
            };
        }
        if self.agent.is_none() {
            self.told.release = None;
        }
    }

    async fn tell(&mut self) {
        let line = self.told.line();
        self.gateway.tell(&line).await;
    }
}

#[cfg(all(test, unix))]
mod tests;
