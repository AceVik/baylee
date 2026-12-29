//! The jobs that open the chat, beside the frames.

use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
    mpsc,
};

use super::{Access, LobbyState, SocialHost, Zeroizing, social};
use crate::social::{ChatHome, InfoState, Me, OsEntropy, Session, Social, now_ms};
pub(crate) use baylee_client_core::social::vault::password::Error;
use baylee_client_core::social::vault::{SecretStore, password::Scope};

static WORKER_BUSY: AtomicBool = AtomicBool::new(false);

pub(crate) mod central;
#[cfg(not(target_arch = "wasm32"))]
mod password;
mod standing;

pub(crate) struct Ready {
    machine: Social,
    effects: Vec<social::Effect>,
    disk: ChatHome,
    store: Box<dyn SecretStore>,
    sync: Option<Arc<central::SyncState>>,
}

pub(crate) struct Job {
    receiver: Mutex<mpsc::Receiver<Result<Ready, Error>>>,
    cancelled: Arc<AtomicBool>,
}

impl Drop for Job {
    fn drop(&mut self) {
        self.cancelled.store(true, Ordering::Release);
    }
}

/// Creation is an explicit user choice, never a load fallback.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Choice {
    Unlock,
    Create,
}

/// The first wait after a restore came back busy, in milliseconds.
const BUSY_WAIT_FIRST_MS: u64 = 2_000;
/// The longest: Central answering 429 is asked once a minute, not each frame.
const BUSY_WAIT_MAX_MS: u64 = 60_000;
/// The longest for anything else: an archive that cannot be read, a session
/// that ended. It may heal (another sign-in, a repaired file), and nothing
/// else would ever open the chat again.
const FAILED_WAIT_MAX_MS: u64 = 300_000;

impl Access {
    /// The player asks for the next try at once.
    pub(crate) fn try_now(&mut self) {
        self.busy_until = 0;
    }

    pub(crate) fn busy(&self) -> bool {
        self.job.is_some()
    }

    /// Whether an error may be cleared so the restore starts again: the local
    /// worker is free and the wait the last one earned has passed. An account
    /// at Central is opened again after any error; a vault behind a password
    /// waits for its player to type it.
    fn busy_retry_due(&self, worker_busy: bool, now: u64) -> bool {
        self.job.is_none()
            && self
                .error
                .is_some_and(|error| error == Error::Busy || self.central.is_some())
            && !worker_busy
            && now >= self.busy_until
    }

    /// A restore came back without a chat: the next waits, longer each time in
    /// a row. Only the timing changes; nothing about keys or the job.
    pub(super) fn came_back(&mut self, error: Error, now: u64) {
        self.error = Some(error);
        let most = if matches!(error, Error::Busy | Error::Offline | Error::Terms) {
            BUSY_WAIT_MAX_MS
        } else {
            FAILED_WAIT_MAX_MS
        };
        self.busy_wait = (self.busy_wait * 2).clamp(BUSY_WAIT_FIRST_MS, most);
        self.busy_until = now.saturating_add(self.busy_wait);
    }
}

pub(crate) fn follow(host: &mut SocialHost, lobby: &mut LobbyState) {
    if let Some(sync) = &host.vault.sync {
        sync.queue(false);
    }
    host.vault.central = lobby.central_handle();
    // Central's terms waiting end the chat session (`driver::wanted_session`),
    // and with it this wait: their acceptance starts afresh at once.
    if host
        .vault
        .busy_retry_due(WORKER_BUSY.load(Ordering::Acquire), now_ms())
    {
        host.vault.error = None;
        host.vault.attempted = false;
    }
    let central_start = host.vault.central.is_some()
        && !host.vault.attempted
        && host.machine.is_none()
        && host.session.as_ref().is_some_and(|session| !session.guest);
    follow_with(host, lobby, |host, login| {
        begin(host, Choice::Unlock, login.password, login.previous, None);
    });
    if central_start && !host.vault.busy() && host.machine.is_none() && host.vault.error.is_none() {
        begin(
            host,
            Choice::Unlock,
            Zeroizing::new(String::new()),
            None,
            None,
        );
    }
}

// Inject the I/O boundary so lifecycle tests cannot accidentally use the real
// process configuration directory when another test has opened Settings.
#[allow(clippy::too_many_lines)]
fn follow_with(
    host: &mut SocialHost,
    lobby: &mut LobbyState,
    start: impl FnOnce(&mut SocialHost, super::Login),
) {
    // A password endpoint may retain the same session token. Its accepted
    // credentials still require a fresh unlock/rewrap, even without end().
    if host.machine.is_some()
        && lobby.vault_login.as_ref().is_some_and(|login| {
            host.session.as_ref().is_some_and(|session| {
                login.is_for(&session.gateway) && login.token.as_deref() == Some(&session.token)
            })
        })
    {
        host.flush_save();
        host.socket.hang();
        host.socket = crate::social::Socket::default();
        host.mailbox = crate::social::Mailbox::default();
        host.machine = None;
        host.store = None;
        host.disk = None;
        host.vault.clear_sync();
        host.table = None;
        host.vault.attempted = false;
    }
    if let Some(job) = host.vault.job.as_ref() {
        let result = job.receiver.lock().ok().and_then(|r| match r.try_recv() {
            Ok(result) => Some(result),
            Err(mpsc::TryRecvError::Disconnected) => Some(Err(Error::Io)),
            Err(mpsc::TryRecvError::Empty) => None,
        });
        if let Some(result) = result {
            host.vault.job = None;
            match result {
                Ok(mut ready) => {
                    // Preferences can change while the worker derives the key.
                    // Publish the machine with current settings, not its snapshot.
                    if ready.machine.prefs() != &host.vault.prefs {
                        ready.effects.extend(ready.machine.act(
                            social::Intent::SetPrefs(host.vault.prefs.clone()),
                            now_ms(),
                            &mut OsEntropy,
                        ));
                    }
                    // Only here, from this device's own folder: the history
                    // above was restored on the copy the account's archive is
                    // built from.
                    ready.machine.restore_tables(&*ready.disk);
                    ready.machine.restore_unopened(&*ready.disk, now_ms());
                    bevy::log::info!("chat: opened");
                    host.machine = Some(ready.machine);
                    host.store = Some(ready.store);
                    host.disk = Some(ready.disk);
                    host.vault.sync = ready.sync;
                    host.vault.error = None;
                    host.vault.busy_wait = 0;
                    host.vault.busy_until = 0;
                    crate::social::central::attach(host, host.vault.central.clone());
                    host.carry_out(ready.effects);
                }
                Err(Error::Busy) => {
                    host.vault.attempted = false;
                    host.vault.came_back(Error::Busy, now_ms());
                    bevy::log::info!("chat: opening it has to wait, and is tried again");
                }
                Err(error) => {
                    bevy::log::warn!("chat: it could not be opened: {error:?}");
                    host.vault.came_back(error, now_ms());
                }
            }
        }
    }
    let Some(session) = host.session.as_ref() else {
        return;
    };
    if session.guest {
        lobby.vault_login = None;
        return;
    }
    if host.vault.central.is_none() && matches!(host.info, InfoState::Known(None)) {
        lobby.vault_login = None;
        return;
    }
    if host.vault.central.is_none()
        && !matches!(
            host.info,
            InfoState::Known(Some((baylee_protocol::social::SOCIAL_VERSION, _)))
        )
    {
        return;
    }
    if host.machine.is_some() || host.vault.attempted {
        return;
    }
    host.vault.attempted = true;
    let login = lobby
        .vault_login
        .take()
        .filter(|l| l.is_for(&session.gateway) && l.token.as_deref() == Some(&session.token));
    if let Some(login) = login {
        start(host, login);
    }
}

/// Opens the account's chat: from Central where that is where the account is,
/// and from this device's vault behind `password` otherwise.
pub(crate) fn begin(
    host: &mut SocialHost,
    choice: Choice,
    password: Zeroizing<String>,
    previous: Option<Zeroizing<String>>,
    rewrap: Option<Zeroizing<String>>,
) {
    if let Some(handle) = host.vault.central.clone() {
        central::begin(host, handle);
        return;
    }
    // PLATFORM(browser): a page has no folder to lock a vault in.
    #[cfg(not(target_arch = "wasm32"))]
    password::begin(host, choice, password, previous, rewrap);
    #[cfg(target_arch = "wasm32")]
    drop((choice, password, previous, rewrap));
}

#[cfg(test)]
mod tests;
