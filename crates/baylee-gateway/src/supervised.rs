//! The gateway as the child of its own supervisor (`baylee-companions`):
//! what it is told, what it says of itself, and that it stops when its
//! supervisor is gone.
//!
//! Without `BAYLEE_SUPERVISED` there is none of this: a gateway whose agent
//! is the operator's own serves as it always did.

use crate::Shared;
use baylee_companions::wire::{SUPERVISED_VAR, Says, Told};
use std::io::{BufRead as _, Read as _};
use std::path::PathBuf;
use std::time::Duration;
use tokio::sync::watch;

/// How often the gateway says how it stands.
const SAYS_EVERY: Duration = Duration::from_secs(2);

/// How long the database has to answer for it to count as well.
const PROBE: Duration = Duration::from_secs(5);

/// The supervisor's end, as the gateway holds it.
pub(crate) struct Supervised {
    /// The private directory both share.
    run: PathBuf,
    /// The newest line. Whoever shows the parts or picks an engine reads it.
    told: watch::Receiver<Told>,
    /// Becomes true when the supervisor closed its pipe, or is gone.
    ended: watch::Receiver<bool>,
}

impl Supervised {
    /// The supervisor's child, if this is one: reads its lines from standard
    /// input on a thread of its own from now on.
    pub(crate) fn from_env() -> Option<Self> {
        let run = std::env::var_os(SUPERVISED_VAR).filter(|v| !v.is_empty())?;
        let (tell, told) = watch::channel(Told::default());
        let (end, ended) = watch::channel(false);
        std::thread::Builder::new()
            .name("supervisor".into())
            .spawn(move || {
                let mut pipe = std::io::stdin().lock();
                let mut line = Vec::new();
                loop {
                    line.clear();
                    let most = baylee_companions::wire::MOST_BYTES;
                    match (&mut pipe).take(most).read_until(b'\n', &mut line) {
                        Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                        Ok(n) if n > 0 => {
                            match std::str::from_utf8(&line).ok().and_then(Told::read) {
                                Some(told) => drop(tell.send(told)),
                                None => tracing::warn!("the supervisor said something unreadable"),
                            }
                        }
                        // The end of the pipe, or of the wits: either way
                        // nobody is there any more.
                        _ => break,
                    }
                }
                let _ = end.send(true);
            })
            .expect("a thread for the supervisor's lines");
        Some(Self {
            run: PathBuf::from(run),
            told,
            ended,
        })
    }

    /// What the supervisor said last; changes are waited for on it.
    pub(crate) fn told(&self) -> watch::Receiver<Told> {
        self.told.clone()
    }
}

/// Resolves when the supervisor wants this gateway to stop, or is gone;
/// never where there is none.
pub(crate) async fn ended(state: &Shared) {
    if let Some(supervised) = &state.supervised {
        let mut ended = supervised.ended.clone();
        // A thread that is gone without a word is an end too.
        let _ = ended.wait_for(|ended| *ended).await;
    } else {
        std::future::pending::<()>().await;
    }
}

/// Says every few seconds how this gateway stands ([`Says`]), from when it
/// serves on `port`.
pub(crate) fn start(state: &Shared, port: u16) {
    let Some(supervised) = &state.supervised else {
        return;
    };
    let run = supervised.run.clone();
    let mut told = supervised.told();
    let state = state.clone();
    tokio::spawn(async move {
        let mut beat = 0;
        let mut release = None;
        loop {
            beat += 1;
            let says = says(&state, port, beat).await;
            if let Err(e) = says.write(&run) {
                tracing::warn!("the supervisor cannot be told how this gateway stands: {e}");
            }
            let _ = tokio::time::timeout(SAYS_EVERY, told.changed()).await;
            let now = told.borrow_and_update().release.clone();
            if now != release {
                if let Some(now) = &now {
                    tracing::info!(
                        version = now.version,
                        commit = now.commit,
                        engines = now.engines.len(),
                        "the release's engines are here, checked"
                    );
                }
                release = now;
            }
            if told.has_changed().is_err() {
                tokio::time::sleep(SAYS_EVERY).await;
            }
        }
    });
}

async fn says(state: &Shared, port: u16, beat: u64) -> Says {
    let ok = matches!(
        tokio::time::timeout(PROBE, state.db.ping()).await,
        Ok(Ok(()))
    );
    let (agents, on_agents) = {
        let agents = state.agents.lock();
        (
            agents.connected.len(),
            agents.connected.values().map(|a| a.games.len()).sum(),
        )
    };
    let restart = crate::keep::Restart::of(&state.lobby.lock());
    Says {
        build: baylee_build::short().into(),
        port,
        ok,
        agents,
        holds: restart.holds(on_agents),
        engine_revisions: restart.engine_revisions,
        beat,
    }
}
