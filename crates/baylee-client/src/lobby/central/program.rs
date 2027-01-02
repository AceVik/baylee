//! The account's program on a desktop or a phone: the thread `central-account`
//! of the client itself. A page has a worker of its own instead (`page.rs`,
//! which has the same names).
pub(in crate::lobby) use super::pairing::follow as pair;
use super::{
    Error, Handle, Job, LobbyEvent, LobbyState, Mailbox, Reply, Restored, SignInStep, failed_at,
    line::{Line, Push},
};
use crate::buildui::draft::private::Private;
mod security;
use baylee_account::{
    Account, Endpoint,
    clerk::{
        Clerk,
        errand::Errands,
        far::{CHECK_EVERY, RENEW_EVERY, RENEW_RETRY},
    },
};
use baylee_client_core::deployment;
#[cfg(any(debug_assertions, feature = "dev-control"))]
use baylee_client_core::deployment::Deployment;
use baylee_client_core::lobby::gateway_list;
#[cfg(feature = "dev-control")]
pub(crate) use security::device_scene;
pub(in crate::lobby) use security::install_security;
use std::{
    sync::{Arc, atomic::Ordering, mpsc},
    time::{Duration, Instant},
};

/// Where Central is, or that this client was told nonsense about it.
pub(super) type Door = Result<Endpoint, Error>;

/// Whether this client holds the account: an installed one always does.
pub(crate) const fn here() -> bool {
    true
}

/// Whether a gateway is administered from here, by those who may.
pub(crate) const ADMINISTERS: bool = true;

impl Handle {
    /// Has `ring` called, on the account's thread, whenever Central may hold
    /// something a friend's client said about a call. It must not wait.
    pub(crate) fn on_call(&self, ring: Option<Box<dyn Fn() + Send>>) {
        if let Ok(mut caller) = self.line.caller.lock() {
            *caller = ring;
        }
    }
}

pub(super) fn door() -> Door {
    endpoint()
}

#[cfg_attr(
    not(any(debug_assertions, feature = "dev-control")),
    allow(clippy::unnecessary_wraps)
)] // The dev override can fail.
pub(crate) fn endpoint() -> Door {
    // A unit test never reaches the live Central: a sign-in or a pairing it
    // starts meets a loopback port nobody answers on.
    if cfg!(test) {
        return Endpoint::development("http://127.0.0.1:9");
    }
    let here = deployment::current();
    // Development is explicit and loopback-only; a bad override never falls back to
    // live. A staging client was told where it belongs already.
    #[cfg(any(debug_assertions, feature = "dev-control"))]
    if here == Deployment::Live
        && let Some(origin) = std::env::var_os("BAYLEE_CENTRAL_DEV_ENDPOINT")
    {
        return Endpoint::development(origin.to_str().ok_or(Error::Rejected)?);
    }
    Ok(here.into())
}

/// What Central tells anybody, asked on the caller's thread.
pub(crate) fn errands() -> Result<Errands, Error> {
    endpoint().map(Errands::here)
}

pub(in crate::lobby) fn login(
    state: &mut LobbyState,
    mailbox: &Mailbox,
    username: String,
    password: String,
) {
    state.lobby.clear_credentials();
    let Some(central) = &state.central else {
        return;
    };
    let endpoint = central.door.clone();
    let gateways = gateway_list::filed(&central.local_gateways);
    let target = mailbox.clone();
    let epoch = state.gateway_epoch;
    let already_signed_in = central.handle.is_some();
    let lang = state.lobby.lang();
    let password = zeroize::Zeroizing::new(password);
    let launched = std::thread::Builder::new()
        .name("central-login".into())
        .spawn(move || {
            let mut step = SignInStep::Authenticate;
            let result = (|| {
                if already_signed_in {
                    return Err(Error::Rejected);
                }
                let username = baylee_protocol::names::username(&username)
                    .map_err(|_| Error::Rejected)?
                    .key;
                step = SignInStep::Discover;
                let account = Account::login_at(
                    endpoint?,
                    username.clone(),
                    password.to_string(),
                    gateways,
                    &mut step,
                )?;
                drop(password);
                step = SignInStep::Start;
                let profile_handle = account.profile_handle().unwrap_or(username);
                restored(account, profile_handle)
            })();
            if let Ok(mut messages) = target.0.lock() {
                let reply = match result {
                    Ok(account) => Reply::Central(Ok(Box::new(account))),
                    Err(error) => {
                        Reply::Event(LobbyEvent::Failed(failed_at(lang, step, error).into()))
                    }
                };
                messages.push(Reply::Remote(epoch, Box::new(reply)));
            }
        });
    if launched.is_err() {
        state.lobby.apply(LobbyEvent::Failed(
            failed_at(lang, SignInStep::Start, Error::Unavailable).into(),
        ));
    }
}

/// A link is kept by nobody here: it waits in [`crate::links::Arrived`] alone.
pub(in crate::lobby) const fn link_followed() {}

/// What a signed-in account brings to the lobby, its thread started: a
/// password's sign-in or a pairing's, with its `Name#tag` (or username) for
/// the header.
pub(super) fn restored(mut account: Account, handle: String) -> Result<Restored, Error> {
    let arrival = account.arrival(Some(handle));
    let (send, jobs) = mpsc::sync_channel(64);
    let mut handle = Handle::over(&arrival, send);
    handle.cosmetics = super::Cosmetics::for_account(&account);
    handle.draft_store = Some(Private::new(account.local_vault_key(&Private::scope())?));
    let line = Arc::clone(&handle.line);
    line.unproven
        .store(account.unproven_device(), Ordering::Release);
    let reply = Arc::clone(&line);
    account.password_dialog(move || security::password(&reply));
    std::thread::Builder::new()
        .name("central-account".into())
        .spawn(move || run(account, &jobs, &line))
        .map_err(|_| Error::Unavailable)?;
    Ok(Restored::of(handle, arrival))
}

/// Works off the jobs, one at a time and to its end, and keeps the session
/// alive between them, until it is revoked or the last handle is gone.
fn run(account: Account, jobs: &mpsc::Receiver<Job>, line: &Line) {
    let mut clerk = Clerk::new(account);
    let mut push = Push::default();
    let mut checked = Instant::now();
    let mut renew_at = Instant::now() + RENEW_EVERY;
    while line.active.load(Ordering::Acquire) {
        if push.due() {
            push.dialled(clerk.account().and_then(dial), None);
        }
        push.hear(line);
        if !line.ws_live.load(Ordering::Acquire) && checked.elapsed() >= CHECK_EVERY {
            if clerk.account().map(Account::check_active) == Some(Err(Error::Rejected)) {
                line.end();
            }
            checked = Instant::now();
        }
        if Instant::now() >= renew_at {
            let renewed = clerk.account().is_some_and(|a| a.renew().is_ok());
            renew_at = Instant::now() + if renewed { RENEW_EVERY } else { RENEW_RETRY };
        }
        match jobs.recv_timeout(Duration::from_millis(50)) {
            Ok(job) if line.active.load(Ordering::Acquire) => {
                let before = clerk.account().map(Account::proof_generation);
                bevy::tasks::block_on(job(&mut clerk));
                if let Some(account) = clerk.account()
                    && before != Some(account.proof_generation())
                {
                    line.unproven
                        .store(account.unproven_device(), Ordering::Release);
                    line.ws_live.store(false, Ordering::Release);
                    push = Push::default();
                    line.refresh.store(true, Ordering::Release);
                }
            }
            Ok(_) | Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
    line.ws_live.store(false, Ordering::Release);
    drop(push);
    if !line.stays.load(Ordering::Acquire)
        && let Some(account) = clerk.into_account()
    {
        let _ = account.logout();
    }
}

fn dial(account: &Account) -> Option<super::line::Socket> {
    let bearer = account.bearer_header()?;
    let origin = account.endpoint_origin().trim_end_matches('/');
    // `http` becomes `ws`, `https` becomes `wss`.
    let url = format!("ws{}/v1/ws", origin.strip_prefix("http")?);
    crate::transport::ws_connect_with_bearer(url, bearer, super::line::options()).ok()
}
