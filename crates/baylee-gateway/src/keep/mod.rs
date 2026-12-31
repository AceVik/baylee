//! The running games this gateway keeps in PostgreSQL, so that a restart of
//! the gateway (a deploy, a reboot, a crash) does not end them
//! (`docs/history/2026-12-30-proposals/games-survive-restarts.md` §"Step
//! 3b: the gateway keeps its running games").
//!
//! One task writes every row ([`Keeper`]), always the state the lobby holds
//! when it writes, so a later state is never overwritten by an earlier one.
//! It writes a game when it is asked to ([`Keeper::touch`], and awaited,
//! [`Keeper::sync`]) and every [`SWEEP`] whatever changed, so no change
//! is left out for long because nobody asked. A change to what opens a chair
//! is awaited before its route answers: restoring an older seat token
//! would reopen a chair that was taken back.
//!
//! A game is kept from its record's first stored piece (`record.rs` asks)
//! until it ends; the last piece takes its row in the same statement
//! (`baylee_db::records::append`). A stop writes every game once more and
//! then nothing ([`Keeper::settle`]): the links that close as the process
//! ends must not end the games the stop is keeping.
//!
//! [`restore`] reads the rows back as the gateway starts.

mod restore;
mod row;
#[cfg(test)]
mod tests;

pub(crate) use restore::{order_restored, restore};

/// Whether a restart of the gateway now brings `game` back: one that is kept
/// ([`row::keepable`]) and whose engine attached or that waits to be resumed.
/// A stop stores every such game's record and writes its row
/// ([`Keeper::settle`]); a game whose engine never attached has no record to
/// go on from. What a deploy that keeps games asks (`GET /health`).
pub(crate) fn resumable(game: &crate::lobby::LobbyGame) -> bool {
    row::keepable(game) && (game.engine.is_some() || game.restored())
}

/// Whether the ranked match `game` goes on at its other host while this
/// gateway restarts, and is taken up again from Central's journal afterwards;
/// `None` for a game no other host plays.
fn mirrored(game: &crate::lobby::LobbyGame) -> Option<bool> {
    let partner = game.ranked?.partner_is_here()?;
    Some(partner && game.engine.is_some())
}

/// What a restart of the gateway would do to the running games, as `GET
/// /health` says it to a deploy that keeps them
/// (`docs/release/deploy-hooks.md`).
pub(crate) struct Restart {
    /// How many are running.
    pub(crate) running: usize,
    /// How many it brings back ([`resumable`]), or go on at their other host
    /// meanwhile ([`mirrored`]).
    pub(crate) kept: usize,
    /// How many ranked matches this host plays while their other one is away:
    /// a restart now would leave nobody at them. They wait, they are not lost.
    pub(crate) alone: usize,
    /// How many ranked matches no other host plays. A restart brings them
    /// back, but in the middle of a match that counts.
    pub(crate) single: usize,
    /// What else a restart waits for (`ranked/turn.rs`).
    pub(crate) waits: Option<&'static str>,
    /// How many have a chair a seat bridge or a hosted model sits in: a
    /// bridge is replaced with a release and speaks its protocol, so at a
    /// table an older build goes on with it is refused.
    pub(crate) bridged: usize,
    /// How many a restart waits for, whichever of these it is for.
    held_up: usize,
    /// The source revisions of the engine builds they play on, sorted.
    pub(crate) engine_revisions: Vec<String>,
}

impl Restart {
    /// The running games of this gateway.
    pub(crate) fn now(state: &Shared) -> Self {
        let waits = crate::ranked::restart_waits(state);
        Self::of(&state.lobby.lock(), waits)
    }

    /// The running games of `lobby`; `waits` is what else there is.
    fn of(lobby: &crate::lobby::Lobby, waits: Option<&'static str>) -> Self {
        let revisions: std::collections::BTreeSet<String> = lobby
            .running()
            .filter_map(|game| game.execution.as_ref())
            .filter_map(|identity| identity.cards.strip_prefix("registry@"))
            .map(str::to_owned)
            .collect();
        Self {
            running: lobby.running().count(),
            kept: lobby
                .running()
                .filter(|game| resumable(game) || mirrored(game) == Some(true))
                .count(),
            alone: lobby
                .running()
                .filter(|game| mirrored(game) == Some(false))
                .count(),
            single: lobby
                .running()
                .filter(|game| game.ranked.is_some_and(|b| b.replica.is_none()))
                .count(),
            waits,
            bridged: lobby.running().filter(|game| bridged(game)).count(),
            held_up: lobby
                .running()
                .filter(|game| {
                    let kept = resumable(game) || mirrored(game) == Some(true);
                    !kept || bridged(game) || game.ranked.is_some_and(|b| b.replica.is_none())
                })
                .count(),
            engine_revisions: revisions.into_iter().collect(),
        }
    }

    /// Why a restart now would end somebody's game, or `None`: the one answer
    /// a supervisor with a newer release waits for (`supervised.rs`), by the
    /// rule a deploy that keeps games goes by. `on_agents` is how many games
    /// the agents run, one this gateway stands by for another among them.
    pub(crate) fn holds(&self, on_agents: usize) -> Option<String> {
        self.ends(on_agents)
            .or_else(|| {
                (self.bridged > 0).then(|| {
                    format!(
                        "{} running games have a language model at the table",
                        self.bridged
                    )
                })
            })
            .or_else(|| {
                (self.alone > 0)
                    .then(|| format!("{} ranked matches wait for their other host", self.alone))
            })
            .or_else(|| self.waits.map(str::to_owned))
    }

    /// How many games a restart waits for: those of [`Restart::holds`], one of
    /// another gateway on this one's agents among them.
    pub(crate) fn waited_for(&self, on_agents: usize) -> usize {
        self.held_up + on_agents.saturating_sub(self.running)
    }

    /// Why a restart would end somebody's game however long it waited for a
    /// better moment.
    fn ends(&self, on_agents: usize) -> Option<String> {
        let lost = on_agents
            .max(self.running)
            .saturating_sub(self.kept + self.alone);
        if lost > 0 {
            return Some(format!("{lost} running games would end"));
        }
        (self.single > 0).then(|| {
            format!(
                "{} ranked matches are played on this gateway alone",
                self.single
            )
        })
    }
}

/// Whether a newer release is here and waits for a game this gateway cannot
/// bring back ([`Restart::ends`]): then it takes no new ranked match that
/// could begin on the newer one a little later. Where every game is kept, nobody
/// is refused, and a match both hosts of which update goes on being offered. A
/// table with a language model is no reason either: a match begun beside it is
/// waited for no longer than it is.
pub(crate) fn blocks_an_update(state: &Shared) -> bool {
    let ready = state.supervised.as_ref().is_some_and(|supervised| {
        supervised.told().borrow().update.stage == baylee_companions::wire::Stage::Ready
    });
    ready && {
        let on_agents = state.agents.lock().games();
        Restart::now(state).ends(on_agents).is_some()
    }
}

/// A chair of `game` is a seat bridge's or a hosted model's.
fn bridged(game: &crate::lobby::LobbyGame) -> bool {
    game.seats
        .iter()
        .any(|chair| chair.delegate.is_some() || chair.hosted.is_some())
}

/// Whether a table of `game`'s kind holds a newer release up: one a restart
/// would end, or whose language models the next release does not answer. A
/// ranked match is Central's to give away, and [`blocks_an_update`] says no
/// to that.
pub(crate) fn holds_an_update_up(game: &crate::lobby::LobbyGame) -> bool {
    game.ranked.is_none() && (bridged(game) || !row::kept_kind(game))
}

/// Whether a newer release has waited so long that no new table of the kind
/// [`holds_an_update_up`] names is opened.
pub(crate) fn closed_to_new(state: &Shared) -> bool {
    state
        .supervised
        .as_ref()
        .is_some_and(|supervised| supervised.told().borrow().update.closed)
}

/// How long before a release is installed whatever is played, the tables it
/// touches are told (`baylee_companions::supervisor::Pace::said_before`).
const SAID_BEFORE: u64 = 15 * 60;

/// What a table reads whose game the restart ends.
const ENDS: &str = "This server installs an update in about 15 minutes, and this game ends then.";
/// What one reads whose game goes on after it.
const PAUSES: &str = "This server installs an update in about 15 minutes. This game stops then and \
                      goes on a few minutes later.";

/// Says at the tables a release waited for that it waits no longer, once, when
/// that is [`SAID_BEFORE`] away: `said` is the end they were told of last.
pub(crate) fn say_the_end(state: &Shared, ends_at: Option<u64>, said: &mut Option<u64>) {
    let Some(end) = ends_at.filter(|end| crate::auth::now_secs() + SAID_BEFORE >= *end) else {
        return;
    };
    if said.replace(end) == Some(end) {
        return;
    }
    let mut told = 0;
    {
        let lobby = state.lobby.lock();
        for game in lobby.running() {
            let text = if !(resumable(game) || mirrored(game).is_some()) {
                ENDS
            } else if bridged(game) || game.ranked.is_some_and(|b| b.replica.is_none()) {
                PAUSES
            } else {
                continue;
            };
            state.board.tell(game, text.to_owned());
            told += 1;
        }
    }
    if told > 0 {
        tracing::info!(
            told,
            "the tables hear that the newer release waits no longer"
        );
        state.lobby_moved();
    }
}

use crate::Shared;
use parking_lot::Mutex;
use std::collections::HashMap;
use std::hash::{Hash as _, Hasher as _};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tokio::sync::{mpsc, oneshot};

/// How often every running game is written whatever asked: the bound on how
/// long a change nobody announced waits to be kept.
const SWEEP: Duration = Duration::from_secs(5);

/// How long an awaited write is tried before its route is told it failed.
const SYNC_WITHIN: Duration = Duration::from_secs(5);

/// What the writer is asked.
enum Ask {
    /// Write this game now.
    Touch(String),
    /// Write this game now and say whether it is kept as it stands.
    Sync(String, oneshot::Sender<Result<(), String>>),
    /// Write every game as it stands, then nothing more: the gateway stops.
    Settle(oneshot::Sender<()>),
}

/// The gateway's end of the writer.
pub(crate) struct Keeper {
    tx: mpsc::UnboundedSender<Ask>,
    rx: Mutex<Option<mpsc::UnboundedReceiver<Ask>>>,
    frozen: AtomicBool,
    /// Every row the start read, resumed or not: the writer has each, and
    /// its first sweep forgets those whose game is not in the lobby.
    found: Mutex<Vec<String>>,
}

impl Default for Keeper {
    fn default() -> Self {
        let (tx, rx) = mpsc::unbounded_channel();
        Self {
            tx,
            rx: Mutex::new(Some(rx)),
            frozen: AtomicBool::new(false),
            found: Mutex::new(Vec::new()),
        }
    }
}

impl Keeper {
    /// Asks for `game_id` to be written as it stands now, without waiting.
    pub(crate) fn touch(&self, game_id: &str) {
        let _ = self.tx.send(Ask::Touch(game_id.to_owned()));
    }

    /// Writes `game_id` as it stands now and waits until it is: what a route
    /// that changed who may open a chair calls before it answers.
    ///
    /// # Errors
    ///
    /// When the write did not go through within [`SYNC_WITHIN`]. The game
    /// is then written again at every later sweep until it does.
    pub(crate) async fn sync(&self, game_id: &str) -> Result<(), String> {
        let (done, written) = oneshot::channel();
        self.tx
            .send(Ask::Sync(game_id.to_owned(), done))
            .map_err(|_| "the writer of running games is gone".to_owned())?;
        match tokio::time::timeout(SYNC_WITHIN, written).await {
            Ok(Ok(outcome)) => outcome,
            Ok(Err(_)) => Err("the writer of running games is gone".to_owned()),
            Err(_) => Err("keeping the game took too long".to_owned()),
        }
    }

    /// Writes every game as it stands and then nothing more: the gateway is
    /// stopping, and what is kept then is what the next start resumes. At
    /// most [`SYNC_WITHIN`]; nothing is written after it either way.
    pub(crate) async fn settle(&self) {
        let (done, settled) = oneshot::channel();
        if self.tx.send(Ask::Settle(done)).is_ok() {
            let _ = tokio::time::timeout(SYNC_WITHIN, settled).await;
        }
        self.freeze();
    }

    /// The rows the start read ([`restore`]), for the writer to own.
    fn found(&self, ids: impl IntoIterator<Item = String>) {
        self.found.lock().extend(ids);
    }

    /// Writes nothing more.
    fn freeze(&self) {
        self.frozen.store(true, Ordering::Release);
    }

    fn frozen(&self) -> bool {
        self.frozen.load(Ordering::Acquire)
    }
}

/// Starts the writer. Once; a second call finds nothing to start.
pub(crate) fn spawn(state: Shared) {
    let Some(rx) = state.keeper.rx.lock().take() else {
        return;
    };
    tokio::spawn(run(state, rx));
}

/// What the writer last wrote of each game it keeps: a digest of the row,
/// and the games it could not write yet.
#[derive(Default)]
struct Written {
    rows: HashMap<String, u64>,
}

async fn run(state: Shared, mut rx: mpsc::UnboundedReceiver<Ask>) {
    let mut written = Written::default();
    // Every row the start read is the writer's: a game restored is kept
    // already, and the row of one that was not (it did not read, or the
    // start could not check its accounts) goes at the first sweep, which
    // runs at once, rather than coming back at the next restart.
    let found = std::mem::take(&mut *state.keeper.found.lock());
    for id in found.into_iter().chain(restore::restored_ids(&state)) {
        written.rows.insert(id, 0);
    }
    let mut sweep = tokio::time::interval(SWEEP);
    sweep.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        tokio::select! {
            ask = rx.recv() => {
                let Some(ask) = ask else { return };
                match ask {
                    Ask::Touch(id) => {
                        if !state.keeper.frozen() {
                            let _ = write(&state, &mut written, &id).await;
                        }
                    }
                    Ask::Sync(id, done) => {
                        let outcome = if state.keeper.frozen() {
                            Ok(())
                        } else {
                            write(&state, &mut written, &id).await
                        };
                        let _ = done.send(outcome);
                    }
                    Ask::Settle(done) => {
                        if !state.keeper.frozen() {
                            sweep_all(&state, &mut written).await;
                        }
                        state.keeper.freeze();
                        let _ = done.send(());
                    }
                }
            }
            _ = sweep.tick() => {
                if !state.keeper.frozen() {
                    sweep_all(&state, &mut written).await;
                    // A restored game an agent could not take before (no
                    // room, or no agent yet) is asked for again.
                    restore::order_restored(&state);
                }
            }
        }
    }
}

/// Writes every game that changed since it was last written, and forgets
/// every game that is no longer kept.
async fn sweep_all(state: &Shared, written: &mut Written) {
    let mut ids: Vec<String> = {
        let lobby = state.lobby.lock();
        lobby
            .games
            .values()
            .filter(|game| row::keepable(game))
            .map(|game| game.id.clone())
            .collect()
    };
    ids.extend(written.rows.keys().cloned());
    ids.sort();
    ids.dedup();
    for id in ids {
        let _ = write(state, written, &id).await;
    }
}

/// Writes `id` as the lobby holds it now: its row when it is kept, none
/// when it is not (over, gone, or never one to keep).
async fn write(state: &Shared, written: &mut Written, id: &str) -> Result<(), String> {
    let row = {
        let lobby = state.lobby.lock();
        lobby.games.get(id).and_then(row::Row::of)
    };
    let Some(mut row) = row else {
        if written.rows.contains_key(id) {
            baylee_db::running::forget(&state.db, id)
                .await
                .map_err(|e| failed(id, &e.to_string()))?;
            written.rows.remove(id);
        }
        return Ok(());
    };
    let digest = row.digest().map_err(|e| failed(id, &e.to_string()))?;
    if written.rows.get(id) == Some(&digest) {
        return Ok(());
    }
    let body = serde_json::to_string(&row).map_err(|e| failed(id, &e.to_string()))?;
    let kept = baylee_db::running::keep(&state.db, id, row::VERSION, &body)
        .await
        .map_err(|e| failed(id, &e.to_string()))?;
    // A game whose record has no piece yet has nothing to resume from: it
    // is written once its first piece is stored, which asks again.
    if kept {
        written.rows.insert(id.to_owned(), digest);
    }
    Ok(())
}

fn failed(id: &str, why: &str) -> String {
    tracing::warn!(game_id = id, "keeping a running game: {why}");
    "the running game could not be kept".to_owned()
}

/// A digest of a text, to skip writing a row that is already written. Not
/// stored, and only compared within this process.
pub(crate) fn digest(body: &str) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    body.hash(&mut hasher);
    // 0 marks a row restored at the start, never written by this process.
    hasher.finish().max(1)
}
