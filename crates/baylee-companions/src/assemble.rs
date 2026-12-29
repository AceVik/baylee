//! Which programs run together: the gateway, an agent of the same build and
//! every engine a new or a kept game may need.

use crate::parts::{PARTS, Part};
use crate::store::{Held, Store};
use crate::supervisor::Setup;
use crate::wire::{Release, Schema};
use baylee_protocol::execution::{Identity, MAX_CAPABILITIES, Variant};
use serde::Deserialize;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::Duration;

/// How long a program has to say what it is: the first start of a large one
/// off a slow disk included.
const ANSWER: Duration = Duration::from_secs(20);

/// The programs that run beside this one.
#[derive(Debug)]
pub(crate) struct Set {
    /// The agent, and where it is from.
    pub(crate) agent: Option<(PathBuf, String)>,
    /// The engines it is handed, this run's own first.
    pub(crate) engines: Vec<PathBuf>,
    /// The checked release among them.
    pub(crate) release: Option<Release>,
    /// Why there is no agent or no engine, or what is odd about them.
    pub(crate) note: Option<String>,
    /// The package of this version, held so that nobody removes it.
    pub(crate) own: Option<Arc<Held>>,
    /// Packages of other versions, for the games begun on them.
    pub(crate) others: Vec<Arc<Held>>,
}

impl Set {
    /// Whether an agent can be started.
    pub(crate) fn whole(&self) -> bool {
        self.agent.is_some() && !self.engines.is_empty()
    }
}

/// What `baylee-agent --metadata` prints.
#[derive(Debug, Deserialize)]
struct AgentSays {
    build: String,
    protocol: u32,
}

/// Puts the programs of a run together. It asks every one of them what it is,
/// so it belongs on a blocking thread.
pub(crate) fn assemble(setup: &Setup, store: Option<&Store>) -> Set {
    let part: &Part = &PARTS[0];
    let version = &setup.version;
    let mut packages: Vec<Arc<Held>> = store
        .map_or_else(Vec::new, Store::all)
        .into_iter()
        .map(Arc::new)
        .collect();
    let own = packages
        .iter()
        .position(|held| held.version == *version)
        .map(|at| packages.remove(at));
    let mut note = None;

    let from = |held: &Held| {
        (
            held.program(part.program),
            format!("release {}", held.version),
        )
    };
    let agent = {
        let beside = beside(setup, part.program);
        let says = beside.as_deref().and_then(agent_says);
        let same = says.is_some_and(|says| says.build == setup.build);
        if let Some(held) = own.as_deref().filter(|held| setup.is_of(held)) {
            Some(from(held))
        } else if same {
            beside.map(|path| (path, "beside the gateway".to_owned()))
        } else {
            if beside.is_some() {
                note = Some(format!(
                    "the {} beside the gateway is of another build: build both together",
                    part.program
                ));
            }
            own.as_deref()
                .filter(|held| {
                    agent_says(&held.program(part.program))
                        .is_some_and(|says| says.protocol == baylee_protocol::PROTOCOL_VERSION)
                })
                .map(from)
        }
    };

    let mut engines: Vec<(Identity, PathBuf)> = Vec::new();
    let mut take = |path: PathBuf| -> Option<Identity> {
        let identity = engine_says(&path)?;
        if engines.len() < MAX_CAPABILITIES && engines.iter().all(|(had, _)| *had != identity) {
            engines.push((identity.clone(), path));
        }
        Some(identity)
    };
    // The release's first: under its identity nothing else is offered.
    let release = own.as_deref().and_then(|held| {
        let engines: Option<Vec<Identity>> = part
            .engines
            .iter()
            .map(|name| take(held.program(name)))
            .collect();
        let engines = engines?;
        // Of another protocol than a gateway somebody built: of no use to it.
        engines.iter().all(Identity::valid).then(|| Release {
            version: held.version.to_string(),
            commit: held.manifest.commit.clone(),
            engines,
        })
    });
    for name in part.engines {
        if let Some(path) = beside(setup, name) {
            take(path);
        }
    }
    for held in &packages {
        for name in part.engines {
            take(held.program(name));
        }
    }
    if own.is_some() && release.is_none() {
        note = Some(format!(
            "your source is newer than release {version}: its engines cannot play here"
        ));
    }
    if note.is_none() && !engines.is_empty() {
        note = missing_variant(engines.iter().map(|(identity, _)| identity.variant));
    }
    // It explains whatever else is missing.
    if let Some(why) = refused(setup) {
        tracing::warn!("{why}");
        note = Some(why);
    }
    Set {
        agent,
        engines: engines.into_iter().map(|(_, path)| path).collect(),
        release,
        note,
        own,
        others: packages,
    }
}

/// What to say where only one of the two engines is here: `cargo build` makes
/// one at a time, and a table without the other's rule finds none.
fn missing_variant(here: impl Iterator<Item = Variant>) -> Option<String> {
    let here: Vec<Variant> = here.collect();
    let (tables, how) = if !here.contains(&Variant::Standard) {
        ("without a loop rule", " --no-default-features")
    } else if !here.contains(&Variant::StandardLoops) {
        ("with a loop rule", "")
    } else {
        return None;
    };
    Some(format!(
        "no engine for tables {tables}: `cargo build --release -p baylee-engine-server{how}`, \
         beside the gateway under the other of the two names baylee-engine-server and \
         baylee-engine-standard-loops"
    ))
}

/// A program of ours beside the gateway, where there is one that nobody else
/// can have put there.
pub(crate) fn beside(setup: &Setup, name: &str) -> Option<PathBuf> {
    there(setup, name).filter(|path| crate::state::may_start(path).is_ok())
}

fn there(setup: &Setup, name: &str) -> Option<PathBuf> {
    let path = setup
        .beside
        .join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
    path.is_file().then_some(path)
}

/// Why a program of ours that lies beside the gateway is not started.
fn refused(setup: &Setup) -> Option<String> {
    let part = &PARTS[0];
    std::iter::once(&part.program)
        .chain(part.engines)
        .filter_map(|name| there(setup, name))
        .find_map(|path| crate::state::may_start(&path).err())
        .map(|why| format!("the programs beside the gateway are not started: {why}"))
}

fn agent_says(path: &Path) -> Option<AgentSays> {
    serde_json::from_slice(&ask(path, "--metadata")?).ok()
}

fn engine_says(path: &Path) -> Option<Identity> {
    let identity = ask(path, "--metadata").and_then(|said| Identity::from_hostable_metadata(&said));
    if identity.is_none() {
        tracing::warn!(
            "{} does not say which engine it is: a library may be missing (libsecret-1), or it \
             is not one of ours",
            path.display()
        );
    }
    identity
}

/// The database changes a gateway brings.
pub(crate) fn schema_of(gateway: &Path) -> Option<Schema> {
    serde_json::from_slice(&ask(gateway, "schema")?).ok()
}

/// Whether every program of a package runs here.
pub(crate) fn runs(held: &Held) -> bool {
    let part = &PARTS[0];
    agent_says(&held.program(part.program)).is_some()
        && part
            .engines
            .iter()
            .all(|name| engine_says(&held.program(name)).is_some())
}

/// What `program` prints when it is asked with `argument`: nothing of this
/// process's environment but the search path, a bounded answer in a bounded
/// time.
fn ask(program: &Path, argument: &str) -> Option<Vec<u8>> {
    let mut child = Command::new(program)
        .arg(argument)
        .env_clear()
        .envs(std::env::var_os("PATH").map(|path| ("PATH", path)))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let out = child.stdout.take()?;
    let (send, answer) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut said = Vec::new();
        let read = out
            .take(crate::wire::MOST_BYTES)
            .read_to_end(&mut said)
            .is_ok();
        let _ = send.send(read.then_some(said));
    });
    let said = answer.recv_timeout(ANSWER).ok().flatten();
    if said.is_none() {
        let _ = child.kill();
    }
    let ended = child.wait().ok()?;
    said.filter(|_| ended.success())
}
