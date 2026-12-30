//! The parent of a whole Baylee: it starts the serving gateway, which is this
//! same program, and then the parts, keeps the parts running, and fetches a
//! newer release, which `launch` puts in their place.
//!
//! It listens on nothing, opens no database and talks to nobody but GitHub.
//! When the gateway ends by itself, so does everything: a person or systemd
//! sees what they would see without it. Only a release on trial is started
//! again, by whoever judges it.

use crate::assemble::{Set, assemble};
use crate::child::{Running, Start};
use crate::fetch::Source;
use crate::launch::Ground;
use crate::lines::Lines;
use crate::parts::{COMPANIONS_VAR, EVERY_CHILD, PACKAGES_VAR, PARTS, Part, UPDATES_VAR, Whose};
use crate::parts::{off, plan};
use crate::record::Record;
use crate::store::{Held, Store};
use crate::update::{Errands, News, Now, siblings, unix_now};
use crate::wire::{
    Choice, EXIT_AGAIN, LATER_SCHEMA_VAR, LAUNCHED_VAR, LAUNCHER_KEYS_VAR, LAUNCHER_VERSION_VAR,
    Mode, Row, SUPERVISED_STATE_VAR, SUPERVISED_VAR, Says, Stage, State, Told, Update, socket,
};
use ed25519_dalek::VerifyingKey;
use semver::Version;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::{mpsc, watch};

mod orders;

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
    /// How often it is written down how long a release on trial has been up.
    pub notes: Duration,
    /// How long it has to be up once it carried a game.
    pub trial_with_a_game: Duration,
    /// How long where nobody played.
    pub trial: Duration,
    /// How long a newer release waits before no new table is opened that a
    /// restart would end.
    pub closes: Duration,
    /// How long it waits in all, whatever is played then.
    pub waits_most: Duration,
    /// How long before that end the gateway says so at the tables it ends
    /// (its own `SAID_BEFORE`): the least there is between the two.
    pub said_before: Duration,
    /// How long the gateway has to read the answer to an order before what was
    /// ordered stops it.
    pub heard: Duration,
    /// How long a restart an administrator ordered waits for games before
    /// nothing comes of it.
    pub restart_waits: Duration,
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
            notes: secs(5 * 60),
            trial_with_a_game: Duration::from_hours(4),
            trial: Duration::from_hours(24),
            closes: Duration::from_hours(2),
            waits_most: Duration::from_hours(24),
            said_before: Duration::from_mins(15),
            heard: secs(1),
            restart_waits: Duration::from_hours(1),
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

/// The release's, and in a build for tests what `BAYLEE_TEST_PACE` shortens of
/// it, in seconds: `closes=30,waits_most=120,said_before=5`.
fn chosen_pace() -> Pace {
    #[allow(unused_mut)]
    let mut pace = Pace::default();
    #[cfg(feature = "test-source")]
    if let Ok(said) = std::env::var("BAYLEE_TEST_PACE") {
        for part in said.split(',') {
            let (name, secs) = part.split_once('=').expect("name=seconds");
            let secs = Duration::from_secs(secs.parse().expect("seconds"));
            match name {
                "closes" => pace.closes = secs,
                "waits_most" => pace.waits_most = secs,
                "said_before" => pace.said_before = secs,
                other => panic!("BAYLEE_TEST_PACE: {other}"),
            }
        }
    }
    pace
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
            pace: chosen_pace(),
        })
    }

    fn var(&self, name: &str) -> Option<&OsStr> {
        self.env
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_os_str())
            .filter(|v| !v.is_empty())
    }

    pub(crate) fn text(&self, name: &str) -> Option<String> {
        self.var(name).map(|v| v.to_string_lossy().into_owned())
    }

    /// The keys of the program that started this one, where one did and says
    /// them.
    pub(crate) fn launcher_keys(&self) -> Option<Vec<VerifyingKey>> {
        self.text(LAUNCHED_VAR)?;
        let keys = self.text(LAUNCHER_KEYS_VAR)?;
        Some(
            keys.split(',')
                .filter_map(baylee_package::public_key)
                .collect(),
        )
    }

    /// The version of the program that started this one, where one did and says
    /// it.
    pub(crate) fn launcher(&self) -> Option<Version> {
        self.text(LAUNCHED_VAR)?;
        Version::parse(&self.text(LAUNCHER_VERSION_VAR)?).ok()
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

    /// Puts what was chosen into what the page shows.
    fn heed(&self, choice: &Choice, update: &mut Update) {
        update.mode = self.mode(choice);
        update.locked = self.fixed_mode().is_some();
        let remedy = (choice.unread && self.fixed_mode().is_none()).then(|| {
            "what was chosen here cannot be read, so a newer release is only named and not \
             installed: choose again"
                .to_owned()
        });
        if let Some(remedy) = remedy.as_ref().filter(|_| update.remedy.is_none()) {
            tracing::warn!("updates, {}: {remedy}", Choice::FILE);
        }
        update.remedy = remedy;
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

/// What waits for a moment without a game that would mind.
#[derive(Debug)]
enum Next {
    /// The checked engines of this very release.
    Engines(Box<Set>),
    /// A newer release.
    Release {
        /// Its package, held so that nobody removes it.
        held: Arc<Held>,
        /// The database change that leaves no way back.
        bars: Option<String>,
    },
}

impl Next {
    fn release(&self) -> Option<&Version> {
        match self {
            Self::Release { held, .. } => Some(&held.version),
            Self::Engines(_) => None,
        }
    }
}

/// The first pause after a package that was in use when it was to be removed.
const SWEEPS_AGAIN: Duration = Duration::from_secs(1);

/// How long the release that waits still does.
#[derive(Clone, Copy, Debug)]
struct Patience {
    /// From when no new table is opened that it would end.
    closes: Instant,
    /// When it is installed all the same.
    ends: Instant,
    /// The same as the page and the tables read it, in Unix seconds.
    ends_at: u64,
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
    /// The package of this version is being fetched.
    comes: bool,
    /// What fetches it, where this run keeps packages.
    errand: Option<Errands>,
    /// What the agent is started from has to be looked at anew before.
    stale: bool,
    gateway: Running,
    agent: Option<Running>,
    /// When the agent may be started, and the pause after the next fault.
    due: Instant,
    pause: Duration,
    next: Option<Next>,
    patience: Option<Patience>,
    now: watch::Sender<Now>,
    /// When packages nothing needs are removed next, and the pause after that
    /// where one was in use.
    sweeps: Instant,
    sweeps_again: Duration,
    /// Until when this release, on trial, has to come up; `None` once it has.
    rises: Option<Instant>,
    /// When it was last written down how long it has been up; `None` until its
    /// gateway has answered and had its agent.
    noted: Option<Instant>,
    /// Says to whoever judges this release that it came up.
    held: Vec<std::fs::File>,
    /// The record holds something the disk did not take yet.
    unwritten: bool,
    /// When a part of this release on trial ended by itself lately.
    ends: Vec<Instant>,
    /// How many games had lost their engine at the gateway's last word.
    broken: u64,
    /// What an administrator ordered.
    orders: orders::Orders,
}

/// So often may the parts of a release on trial end by themselves within
/// [`Pace::steady`]; then that is one end of the release.
const MOST_ENDS: usize = 3;

/// Why a supervisor ended.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum End {
    /// The order to stop.
    Told,
    /// The gateway ended, with this code, or did not come up.
    Gateway(i32),
    /// The parts have stopped, and what the record names is to be started.
    Next,
}

/// Runs this program's own release until `stop`, until its gateway ends, or
/// until another release is to take its place.
pub(crate) async fn supervise(
    setup: &Arc<Setup>,
    ground: &Ground,
    stop: impl Future<Output = ()>,
) -> Result<End, String> {
    let setup = setup.clone();
    let Ground { state, store, none } = ground;
    let run = run_directory(&setup, state.as_deref())
        .map_err(|e| format!("no private directory for the parts' socket: {e}"))?;
    let record = state.as_deref().map_or_else(Default::default, Record::read);
    let choice = state.as_deref().map_or_else(Default::default, Choice::read);
    let first = {
        let (setup, store) = (setup.clone(), store.clone());
        blocking(move || assemble(&setup, store.as_ref())).await
    };
    let package = is_package(&setup, &first).await;
    let (now, _) = watch::channel(Now {
        version: setup.version.clone(),
        package,
        gateway: setup.gateway.clone(),
    });
    let mut told = Told::default();
    setup.heed(&choice, &mut told.update);
    told.update.result = given_up(&setup, &record);
    told.update.failed = told.update.result.is_some();
    let token = token().map_err(|e| format!("no randomness for the agent's token: {e}"))?;
    let gateway = start_gateway(&setup, &run, state.as_deref(), &record, &token)
        .map_err(|e| format!("the gateway does not start: {e}"))?;

    let (news, mut heard) = mpsc::channel(8);
    let mut errands = Vec::new();
    let mut fetches = None;
    let waits = store.is_some() && first.own.is_none();
    if let (Some(store), Some(state)) = (store, state) {
        let errand = Errands {
            setup: setup.clone(),
            store: store.clone(),
            state: state.clone(),
            news,
            wake: Arc::default(),
        };
        if waits {
            errands.push(tokio::spawn(errand.clone().own()));
        }
        fetches = Some(errand.clone());
        errands.push(tokio::spawn(errand.look(now.subscribe())));
    }
    let pause = setup.pace.again;
    let began = Instant::now();
    let due = began
        + if waits {
            setup.pace.first_word
        } else {
            Duration::ZERO
        };
    let on_trial = record
        .trial
        .as_ref()
        .is_some_and(|trial| trial.version == setup.version.to_string());
    let rises = on_trial.then(|| began + setup.pace.healthy);
    let mut it = Supervisor {
        setup,
        run,
        state: state.clone(),
        store: store.clone(),
        token,
        record,
        told,
        set: first,
        comes: waits,
        errand: fetches,
        stale: false,
        gateway,
        agent: None,
        due,
        pause,
        next: None,
        patience: None,
        now,
        sweeps: Instant::now(),
        sweeps_again: SWEEPS_AGAIN,
        rises,
        noted: None,
        held: Vec::new(),
        unwritten: false,
        ends: Vec::new(),
        broken: 0,
        orders: orders::Orders::default(),
    };
    it.row(none.clone());
    tokio::pin!(stop);
    let end = it.watch(&mut heard, stop.as_mut()).await;
    for errand in errands {
        errand.abort();
    }
    if end == End::Told {
        if on_trial && it.record.trial.is_some() {
            // First, for whoever stops it may not wait for the rest.
            it.record.excused();
            it.write_record();
        }
        it.stop_gateway().await;
    }
    it.stop_agent().await;
    Ok(end)
}

/// What became of the release that was given up for this one, where there is
/// one: the page says it from the start. One that is held back was not.
pub(crate) fn given_up(setup: &Setup, record: &Record) -> Option<String> {
    let bad = record.bad.last()?;
    let newer = Version::parse(bad).is_ok_and(|bad| bad > setup.version);
    (newer && !record.held.contains_key(bad)).then(|| {
        format!(
            "release {bad} {}: {} runs again, and that one is not tried again",
            record.why_bad(bad),
            setup.version
        )
    })
}

/// The state directory and the store in it, or why this run goes without.
pub(crate) fn ground(setup: &Setup) -> Ground {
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
        Ok((state, store)) => Ground {
            state: Some(state),
            store: Some(store),
            none: None,
        },
        Err(why) => {
            tracing::info!("only what lies beside the gateway is started: {why}");
            Ground {
                state: None,
                store: None,
                none: Some(why),
            }
        }
    }
}

/// Whether the running gateway is a package's own program, unchanged: by its
/// bytes, since a marker could be forgotten or forged.
async fn is_package(setup: &Setup, set: &Set) -> bool {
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
            ![
                SUPERVISED_VAR,
                SUPERVISED_STATE_VAR,
                LATER_SCHEMA_VAR,
                LAUNCHED_VAR,
                LAUNCHER_KEYS_VAR,
                LAUNCHER_VERSION_VAR,
            ]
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
    if record.reads_later(&setup.version) {
        set_to(LATER_SCHEMA_VAR, OsStr::new("1"));
    }
    Start {
        name: "gateway",
        program: setup.gateway.clone(),
        env,
        part: None,
    }
    .spawn()
}

pub(crate) async fn blocking<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> T {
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
                why = agent => self.agent_ended(&why).await,
                Some(news) = heard.recv() => {
                    self.hear(news).await;
                    None
                }
                _ = tick.tick() => {
                    let end = self.tick(stop.as_mut()).await;
                    if end.is_none() {
                        self.takes_an_order().await;
                    }
                    end
                }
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
            self.fault(format!("its gateway ended: {why}"));
            if self.noted.is_none() && self.record.oldest == Some(self.setup.version.to_string()) {
                tracing::error!(
                    "the database has changed so that no older release can read it: restore the \
                     backup, or start again"
                );
            }
        }
        Some(End::Gateway(code))
    }

    /// Writes down for whoever judges this release why it ends.
    fn fault(&mut self, why: String) {
        if self.on_trial()
            && let Some(trial) = &mut self.record.trial
        {
            trial.fault = Some(why);
            self.write_record();
        }
    }

    fn on_trial(&self) -> bool {
        self.record
            .trial
            .as_ref()
            .is_some_and(|trial| trial.version == self.setup.version.to_string())
    }

    fn start_gateway(&mut self) -> std::io::Result<()> {
        self.gateway = start_gateway(
            &self.setup,
            &self.run,
            self.state.as_deref(),
            &self.record,
            &self.token,
        )?;
        self.broken = 0;
        tracing::debug!(pid = self.gateway.id(), "the gateway is started");
        Ok(())
    }

    async fn agent_ended(&mut self, why: &str) -> Option<End> {
        if self.rises.is_some() {
            return Some(self.stays_down(format!("its agent ended: {why}")).await);
        }
        let steady = self
            .agent
            .take()
            .is_some_and(|agent| agent.since.elapsed() >= self.setup.pace.steady);
        if steady {
            self.pause = self.setup.pace.again;
        }
        if let Some(end) = self.wears(1, &format!("its agent ended ({why})")).await {
            return Some(end);
        }
        tracing::warn!(
            "the agent ended ({why}); it is started again in {} s",
            self.pause.as_secs()
        );
        self.later();
        self.stale = true;
        self.row(None);
        self.tell().await;
        None
    }

    /// Parts of this release ended by themselves, `times` now. On trial that is
    /// held against it once it happens again and again: whoever judges it
    /// counts one end then, and starts it once more.
    async fn wears(&mut self, times: usize, what: &str) -> Option<End> {
        if !self.on_trial() {
            self.ends.clear();
            return None;
        }
        let steady = self.setup.pace.steady;
        self.ends.retain(|at| at.elapsed() < steady);
        self.ends
            .extend(std::iter::repeat_n(Instant::now(), times.min(MOST_ENDS)));
        if self.ends.len() < MOST_ENDS {
            return None;
        }
        let why = format!("{what}, the last of {MOST_ENDS} within a few minutes");
        tracing::error!("release {} is on trial and {why}", self.setup.version);
        self.fault(why);
        self.stop_gateway().await;
        Some(End::Gateway(1))
    }

    fn later(&mut self) {
        self.due = Instant::now() + self.pause;
        self.pause = (self.pause * 2).min(self.setup.pace.again_most);
    }

    /// Puts the set together anew, which checks every package: the agent that
    /// ended was started from what was checked hours ago. One that is not what
    /// was signed any more is fetched again.
    async fn looks_again(&mut self) {
        let had = self.set.own.is_some();
        let set = self.assembled().await;
        self.take(set).await;
        self.stale = !self.set.whole();
        if had
            && self.set.own.is_none()
            && let Some(errand) = &self.errand
        {
            tracing::error!(
                "the package of release {} is not what was signed any more and is fetched again",
                self.setup.version
            );
            self.comes = true;
            tokio::spawn(errand.clone().own());
        }
        self.row(None);
    }

    /// This release, on trial, does not come up.
    async fn stays_down(&mut self, why: String) -> End {
        tracing::error!("release {} does not come up: {why}", self.setup.version);
        self.fault(why);
        self.stop_gateway().await;
        End::Gateway(1)
    }

    /// How a new release does: when it is up, and for how long. The end of
    /// one that is never up.
    async fn proves(&mut self, says: Option<&Says>) -> Option<End> {
        let Some(noted) = self.noted else {
            if !says.is_some_and(|says| says.ok && says.agents > 0) {
                if self.rises.is_some_and(|until| Instant::now() > until) {
                    return Some(self.stays_down("it did not answer in time".into()).await);
                }
                return None;
            }
            self.rises = None;
            self.noted = Some(Instant::now());
            if self.on_trial() {
                self.held
                    .extend(self.state.as_deref().and_then(crate::locks::came_up));
                let first = self.record.current != Some(self.setup.version.to_string());
                self.record.came_up();
                self.write_record();
                if first {
                    let said = format!("release {} was installed", self.setup.version);
                    tracing::info!("{said}");
                    self.told.update.came(said, None, false);
                }
            }
            return None;
        };
        let more = noted.elapsed();
        let pace = &self.setup.pace;
        if self.on_trial() && more >= pace.notes {
            let played = says.is_some_and(|says| !says.engine_revisions.is_empty());
            self.noted = Some(Instant::now());
            if self
                .record
                .ran(more, played, pace.trial_with_a_game, pace.trial)
            {
                tracing::info!("release {} has shown that it runs here", self.setup.version);
            }
            self.write_record();
        }
        None
    }

    async fn hear(&mut self, news: News) {
        match news {
            News::Own => {
                self.due = self.due.min(Instant::now());
                self.comes = false;
                let set = self.assembled().await;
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
                        self.next = Some(Next::Engines(Box::new(set)));
                    }
                } else {
                    self.take(set).await;
                }
                self.row(None);
            }
            News::NoOwn { why, comes } => {
                self.due = self.due.min(Instant::now());
                self.comes = comes;
                tracing::warn!("release {}: {why}", self.setup.version);
                self.row(Some(why));
            }
            News::Looked {
                available,
                fetching,
                result,
                trouble,
                failed,
            } => {
                let update = &mut self.told.update;
                if update.result.as_ref() != Some(&result) {
                    tracing::info!("updates: {result}");
                }
                update.looked_at = Some(unix_now());
                // The one that waits here stays the one that is spoken of: the
                // stage and the yes are about it.
                let waiting = self.next.as_ref().and_then(Next::release);
                let alone = waiting.is_none();
                update.available = waiting.map(ToString::to_string).or(available);
                update.came(result, trouble.filter(|_| alone), failed && alone);
                let none = update.available.is_none() && self.next.is_none();
                if fetching {
                    update.stage = Stage::Fetching;
                } else if self.next.as_ref().and_then(Next::release).is_none() {
                    update.stage = Stage::Idle;
                }
                if none {
                    // The one that waited here is not out any more.
                    self.waits(self.orders.goes_back());
                }
            }
            News::Back { id, to, came } => self.goes_back_to(id, to, came),
            News::Ready { held, bars } => {
                let version = &held.version;
                self.told.update.available = Some(version.to_string());
                let said = format!("release {version} is here and checked");
                self.told.update.came(said, None, false);
                tracing::info!("release {version} is here and checked");
                self.next = Some(Next::Release { held, bars });
                self.judge();
            }
        }
        self.shows_orders();
        self.tell().await;
    }

    async fn assembled(&self) -> Set {
        let (setup, store) = (self.setup.clone(), self.store.clone());
        blocking(move || assemble(&setup, store.as_ref())).await
    }

    async fn take(&mut self, set: Set) {
        let package = is_package(&self.setup, &set).await;
        self.now.send_modify(|now| now.package = package);
        self.set = set;
    }

    /// How far the waiting release is, by what the administrator says now;
    /// whether it may be installed.
    fn judge(&mut self) -> bool {
        let may = self.judges_the_release();
        if may && matches!(self.next, Some(Next::Release { .. })) {
            self.goes_in_instead();
        }
        self.shows_orders();
        may
    }

    fn judges_the_release(&mut self) -> bool {
        let choice = self
            .state
            .as_deref()
            .map_or_else(Default::default, Choice::read);
        self.setup.heed(&choice, &mut self.told.update);
        let back = self.orders.goes_back();
        let mode = self.told.update.mode;
        let Some(Next::Release { held, bars }) = &self.next else {
            if back {
                self.waits(true);
            } else if mode != Mode::Install && self.record.wish.is_none() {
                // One from before this start may be on its way here again.
                self.waits(false);
            }
            return self.next.is_some();
        };
        let version = held.version.to_string();
        let wanted = match mode {
            Mode::Install => true,
            Mode::Tell => self.record.wish.as_ref() == Some(&version),
            Mode::Off => false,
        };
        self.told.update.stage = if !wanted || self.record.held.contains_key(&version) {
            Stage::Idle
        } else if bars.is_some() && choice.yes != Some(version) {
            Stage::Asks
        } else {
            Stage::Ready
        };
        let ready = self.told.update.stage == Stage::Ready;
        self.waits(ready || back);
        ready
    }

    /// Keeps since when a release waits, over a restart and a yet newer one,
    /// and says what follows from it.
    fn waits(&mut self, ready: bool) {
        if !ready {
            self.patience = None;
            self.told.update.closed = false;
            self.told.update.ends_at = None;
            if self.record.waits.take().is_some() {
                self.write_record();
            }
            return;
        }
        let patience = self.patience.unwrap_or_else(|| {
            let now = unix_now();
            // A clock that was set back has not waited at all.
            let since = self.record.waits.filter(|since| *since <= now);
            if since.is_none() {
                self.record.waits = Some(now);
                self.write_record();
            }
            let pace = &self.setup.pace;
            let waited = Duration::from_secs(now - since.unwrap_or(now));
            // However long it was, the tables hear of it before.
            let left = pace.waits_most.saturating_sub(waited).max(pace.said_before);
            Patience {
                closes: Instant::now() + pace.closes.saturating_sub(waited),
                ends: Instant::now() + left,
                ends_at: now + left.as_secs(),
            }
        });
        self.patience = Some(patience);
        let closed = Instant::now() >= patience.closes;
        if closed && !self.told.update.closed {
            tracing::info!("it has waited long: no table a restart would end is opened");
        }
        self.told.update.closed = closed;
        self.told.update.ends_at = Some(patience.ends_at);
    }

    async fn tick(&mut self, stop: std::pin::Pin<&mut impl Future<Output = ()>>) -> Option<End> {
        let before = self.told.clone();
        if self.unwritten {
            self.write_record();
        }
        let says = Says::read(self.run.path());
        if let Some(broken) = says.as_ref().map(|says| says.broken) {
            let more = broken.saturating_sub(std::mem::replace(&mut self.broken, broken));
            if more > 0
                && let Some(end) = self
                    .wears(
                        usize::try_from(more).unwrap_or(MOST_ENDS),
                        "an engine ended in the middle of its game",
                    )
                    .await
            {
                return Some(end);
            }
        }
        if self.agent.is_none()
            && (self.set.whole() || self.stale)
            && Instant::now() >= self.due
            && let Some(says) = &says
        {
            if self.stale {
                self.looks_again().await;
            }
            if self.set.whole() {
                self.start_agent(says);
            } else {
                self.later();
            }
        }
        if let Some(end) = self.proves(says.as_ref()).await {
            return Some(end);
        }
        let may = self.judge() && self.rises.is_none();
        self.row_state(says.as_ref());
        if self.told != before {
            self.tell().await;
        }
        let says = says?;
        if self.orders.waits() {
            return self.has_its_turn(&says, stop).await;
        }
        let release = matches!(self.next, Some(Next::Release { .. }));
        // A word from before it knew that a release waits is no answer.
        let may = may && says.ok && (says.ready || !release);
        let overdue = release && self.patience.is_some_and(|it| Instant::now() >= it.ends);
        if may && (says.holds.is_none() || overdue) {
            if let Some(why) = &says.holds {
                tracing::warn!("the newer release has waited long enough: {why}");
            }
            // What it says of its games is as old as the last tick at most.
            return match self.next.take()? {
                Next::Engines(set) => self.switch(*set, stop).await,
                Next::Release { held, bars } => self.goes_over(&held.version, bars).await,
            };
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
            part: Some(Lines::to(self.run.path())),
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
                self.later();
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

    /// Stops everything for `version`, which is started in this program's
    /// place: the gateway first, which stores its games, then the agent with
    /// its engines.
    async fn goes_over(&mut self, version: &Version, bars: Option<String>) -> Option<End> {
        tracing::info!(
            "release {version} takes the place of {}",
            self.setup.version
        );
        let mut record = self.record.clone();
        record.goes_over(version, &self.setup.version, bars.is_none());
        self.gives_way(record).await
    }

    /// Stops everything for what `record` says is to run.
    async fn gives_way(&mut self, record: Record) -> Option<End> {
        let before = std::mem::replace(&mut self.record, record);
        if !self.write_record() {
            // Without this note nobody would start it, and a crash later would
            // leave a database the old gateway refuses.
            self.record = before;
            self.waits(false);
            self.told.update.stage = Stage::Idle;
            let said = "the state directory takes no file".into();
            self.told.update.came(said, None, true);
            return None;
        }
        self.stop_gateway().await;
        self.stop_agent().await;
        Some(End::Next)
    }

    /// Puts this release's checked engines in the place of what runs. They
    /// have to come up, or what ran is started again.
    async fn switch(
        &mut self,
        set: Set,
        mut stop: std::pin::Pin<&mut impl Future<Output = ()>>,
    ) -> Option<End> {
        self.stop_gateway().await;
        self.stop_agent().await;
        self.pause = self.setup.pace.again;
        self.due = Instant::now();
        let old = std::mem::replace(&mut self.set, set);
        let came = tokio::select! {
            came = self.come_up() => came,
            () = stop.as_mut() => return Some(End::Told),
        };
        if let Err(why) = came {
            tracing::error!("the release's engines do not come up ({why}): back to what ran");
            self.stop_gateway().await;
            self.stop_agent().await;
            self.set = old;
            self.due = Instant::now();
            if let Err(e) = self.start_gateway() {
                tracing::error!("the gateway does not start again: {e}");
                return Some(End::Gateway(1));
            }
        } else {
            let set = std::mem::replace(&mut self.set, old);
            self.take(set).await;
            self.sweeps = Instant::now();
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

    /// Writes the record down, or keeps in mind that it has to be.
    fn write_record(&mut self) -> bool {
        let Some(state) = &self.state else {
            return false;
        };
        let written = self.record.write(state);
        if let Err(e) = &written
            && !self.unwritten
        {
            tracing::error!("{}: {e}", state.display());
        }
        self.unwritten = written.is_err();
        written.is_ok()
    }

    /// Removes the packages nothing needs: not the running version's, not the
    /// one before it, not one a game was begun on, and not a newer one, which
    /// is here to be installed and would be fetched a second time.
    ///
    /// One that is in use is looked at again soon. It may be another gateway's,
    /// or in use for a moment only: a program that is just being started has
    /// this one's locks until the system has closed them for it, which can be
    /// after its start is reported, and the agent is started right before this.
    async fn sweep(&mut self, says: &Says) {
        const EVERY: Duration = Duration::from_mins(10);
        // The gateway has said more than once how it stands: its kept games
        // are back.
        if says.beat < 3 || Instant::now() < self.sweeps {
            return;
        }
        self.sweeps = Instant::now() + EVERY;
        let Some(store) = self.store.clone() else {
            return;
        };
        let mut versions = vec![self.setup.version.to_string()];
        versions.extend(self.record.previous.clone());
        versions.extend(self.record.current.clone());
        versions.extend(self.record.trials().map(|trial| trial.before.clone()));
        let revisions = says.engine_revisions.clone();
        let (own, bad) = (self.setup.version.clone(), self.record.bad.clone());
        let keep = move |version: &str, commit: &str| {
            versions.iter().any(|v| v == version)
                || (Version::parse(version).is_ok_and(|v| v > own)
                    && !bad.iter().any(|bad| bad == version))
                || (!commit.is_empty() && revisions.iter().any(|r| r.starts_with(commit)))
        };
        self.set
            .others
            .retain(|held| keep(&held.version.to_string(), &held.manifest.commit[..12]));
        if blocking(move || store.sweep(keep)).await {
            self.sweeps_again = SWEEPS_AGAIN;
        } else {
            self.sweeps = Instant::now() + self.sweeps_again;
            self.sweeps_again = (self.sweeps_again * 2).min(EVERY);
        }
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
            set: None,
        }];
        self.told.update.installed = self.setup.version.to_string();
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
                // The games of before the start wait for it.
                (false, false) if self.comes => State::Starting,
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
