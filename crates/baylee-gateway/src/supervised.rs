//! The gateway as the child of its own supervisor (`baylee-companions`):
//! what it is told, what it says of itself, and that it stops when its
//! supervisor is gone.
//!
//! Without `BAYLEE_SUPERVISED` there is none of this: a gateway whose agent
//! is the operator's own serves as it always did. Where nobody set one up, the
//! program that was started is that supervisor ([`bring_along`]).

use crate::Shared;
use baylee_companions::lines::Heard;
use baylee_companions::wire::{SUPERVISED_STATE_VAR, SUPERVISED_VAR, Says, Stage, Told};
use parking_lot::Mutex;
use std::io::{BufRead as _, Read as _};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::watch;

/// Where a part is to be brought along, this process becomes the supervisor,
/// or the parent of a newer release's, and never returns; otherwise it serves,
/// as the caller goes on to do.
pub(crate) async fn bring_along() {
    use baylee_companions::{launch::run, supervisor::Setup};
    if std::env::var_os(SUPERVISED_VAR).is_some_and(|v| !v.is_empty()) {
        // Until this process is gone nobody starts another beside it, not even
        // where its supervisor was killed and it still stores its games.
        let state = std::env::var_os(SUPERVISED_STATE_VAR).map(PathBuf::from);
        std::mem::forget(state.as_deref().and_then(baylee_companions::locks::at_work));
        return;
    }
    let setup = match Setup::here() {
        Ok(setup) if setup.supervises() => setup,
        Ok(_) => return,
        Err(e) => crate::launch::refuse(&format!("its own program is not found: {e}")),
    };
    // An operator who asked for no particular log reads what is fetched and
    // installed on their machine all the same.
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| "baylee_companions=info,error".into());
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        // A terminal that was closed takes no line, which is no reason to end
        // in the middle of stopping.
        .log_internal_errors(false)
        .init();
    let code = run(setup, crate::record::stopped())
        .await
        .unwrap_or_else(|why| {
            eprintln!("baylee-gateway: {why}");
            2
        });
    std::process::exit(code);
}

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
    /// Since when it has said that a newer release is ready.
    ready: Arc<Mutex<Option<Instant>>>,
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
        let ready = Arc::new(Mutex::new(None));
        let since = ready.clone();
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
                            let said = std::str::from_utf8(&line).ok().and_then(Told::read);
                            if let Some(said) = said {
                                // First, for whoever reads that it is ready
                                // asks since when.
                                if said.update.stage == Stage::Ready {
                                    since.lock().get_or_insert_with(Instant::now);
                                } else {
                                    *since.lock() = None;
                                }
                                tell.send_replace(said);
                            } else {
                                tracing::warn!("the supervisor said something unreadable");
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
        let run = PathBuf::from(run);
        listen(&run);
        Some(Self {
            run,
            told,
            ready,
            ended,
        })
    }

    /// The directory only this gateway and its supervisor enter.
    pub(crate) fn run(&self) -> &std::path::Path {
        &self.run
    }

    /// Since when a newer release waits to be installed, if one does.
    pub(crate) fn ready_since(&self) -> Option<Instant> {
        *self.ready.lock()
    }

    /// What the supervisor said last; changes are waited for on it.
    pub(crate) fn told(&self) -> watch::Receiver<Told> {
        self.told.clone()
    }
}

/// Takes the agent's and its engines' own lines into the log this gateway shows
/// its administrators, on a thread of its own. Without them it does its work
/// all the same: the supervisor's output has them.
fn listen(run: &Path) {
    let run = run.to_owned();
    let listens = std::thread::Builder::new()
        .name("lines".into())
        .spawn(move || {
            let mut trouble = 0;
            loop {
                let why = match Heard::at(&run) {
                    Ok(lines) => loop {
                        match lines.next() {
                            Ok((_, line)) => {
                                trouble = 0;
                                crate::logring::heard(&line);
                            }
                            Err(why) => break why,
                        }
                    },
                    Err(why) => why,
                };
                if trouble == 0 {
                    tracing::info!("the agent's log is in the supervisor's output alone: {why}");
                }
                if why.kind() == std::io::ErrorKind::Unsupported {
                    return;
                }
                trouble += 1;
                std::thread::sleep(again_in(trouble));
            }
        });
    if let Err(why) = listens {
        tracing::warn!("nobody listens to the agent's log: {why}");
    }
}

/// How long after the `trouble`th failure in a row the agent's log is listened to
/// anew: a tenth of a second at first, and half a minute at last.
fn again_in(trouble: u32) -> Duration {
    Duration::from_millis(50_u64 << trouble.min(10)).min(Duration::from_secs(30))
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
        let mut newer = None;
        let mut said_the_end = None;
        loop {
            beat += 1;
            let says = says(&state, port, beat).await;
            if let Err(e) = says.write(&run) {
                tracing::warn!("the supervisor cannot be told how this gateway stands: {e}");
            }
            let _ = tokio::time::timeout(SAYS_EVERY, told.changed()).await;
            let (now, available, ends_at) = {
                let told = told.borrow_and_update();
                let update = &told.update;
                (
                    told.release.clone(),
                    update.available.clone(),
                    update.ends_at,
                )
            };
            crate::keep::say_the_end(&state, ends_at, &mut said_the_end);
            if available != newer {
                // Every client reads it in the listing (`routes::listing`).
                newer = available;
                state.lobby_moved();
            }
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
    // Before anything is counted: the answer is one to this question.
    let ready = state
        .supervised
        .as_ref()
        .is_some_and(|supervised| supervised.ready_since().is_some());
    let ok = matches!(
        tokio::time::timeout(PROBE, state.db.ping()).await,
        Ok(Ok(()))
    );
    let (agents, on_agents, broken) = {
        let agents = state.agents.lock();
        (
            agents.connected.len(),
            agents.games(),
            agents.broken.len() as u64,
        )
    };
    let restart = crate::keep::Restart::now(state);
    Says {
        build: baylee_build::short().into(),
        port,
        ok,
        agents,
        holds: restart.holds(on_agents),
        ready,
        engine_revisions: restart.engine_revisions,
        broken,
        beat,
    }
}
