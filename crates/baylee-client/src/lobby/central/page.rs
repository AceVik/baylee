//! The account's program in Baylee's own page: a worker that `web/boot.js` has
//! started before the game was there (`docs/central-login.md` §"The account's
//! worker in a page"). The names are those of `program.rs`, which runs the
//! account on a thread of its own.
//!
//! Nobody types a password here. The press on "sign in" sends the browser to
//! the website, and whoever comes back, or loads the page again, is signed in
//! by the worker.
use super::{
    Error, Handle, Job, LobbyState, Mailbox, Reply, Restored, SignInStep,
    line::{Line, Push},
};
use crate::{DuelPhase, buildui::draft::private::Private};
use baylee_account::clerk::{
    errand::Errands,
    far::{Far, Knock, Opened},
};
use baylee_account_page::AccountWorker;
use baylee_client_core::{Phrase, deeplink::PairLink};
use bevy::input::{
    keyboard::KeyboardInput,
    mouse::{MouseButtonInput, MouseWheel},
    touch::TouchInput,
};
use bevy::prelude::{CursorMoved, Local, MessageReader, Res, ResMut, State};
use std::time::Duration;
use std::{
    cell::RefCell,
    sync::{Arc, atomic::Ordering, mpsc},
};
use wasm_bindgen::{JsCast as _, JsValue};
use web_sys::js_sys::{Array, Reflect};
use web_time::Instant;

/// Where `web/boot.js` leaves the worker, what it said until then and where
/// its script is.
const LEFT: &str = "bayleeAccount";

/// Where `web/boot.js` keeps the `baylee:` link that opened the page. It stays
/// in this tab until it is followed: a sign-in on the website comes between.
const LINK: &str = "baylee.link";

fn kept() -> Option<web_sys::Storage> {
    web_sys::window()?.session_storage().ok()?
}

/// Hands the link that opened the page to [`crate::links`].
fn follow_the_link() {
    if let Some(link) = kept().and_then(|kept| kept.get_item(LINK).ok()?) {
        crate::links::arrived(link);
    }
}

/// The link was followed, or could not be: the tab forgets it.
pub(in crate::lobby) fn link_followed() {
    if let Some(kept) = kept() {
        let _ = kept.remove_item(LINK);
    }
}

/// A page signs in by itself and is never paired: such a link ends here.
pub(in crate::lobby) fn pair(_: &mut LobbyState, _: &Mailbox, link: PairLink) {
    drop(link);
}

thread_local! {
    static HERE: Option<Here> = Here::left();
}

/// What a page that holds the account has of it.
struct Here {
    script: String,
    /// The worker nobody has signed in with yet.
    door: RefCell<Option<AccountWorker>>,
    /// A second one, which is never told who comes: it asks what anybody may
    /// ask, and a long answer keeps no one from their account.
    errands: RefCell<Option<AccountWorker>>,
    /// The account that is signed in.
    account: RefCell<Option<Far>>,
}

impl Here {
    fn left() -> Option<Self> {
        let window = web_sys::window()?;
        let key = JsValue::from_str(LEFT);
        let left = Reflect::get(&window, &key).ok()?;
        let get = |name: &str| Reflect::get(&left, &JsValue::from_str(name)).ok();
        let worker = get("worker")?.dyn_into().ok()?;
        let heard: Array = get("heard")?.dyn_into().ok()?;
        let script = get("script")?.as_string()?;
        let _ = Reflect::delete_property(&window, &key);
        Some(Self {
            script,
            door: RefCell::new(Some(AccountWorker::adopt(worker, &heard))),
            errands: RefCell::default(),
            account: RefCell::default(),
        })
    }
}

/// Whether this page holds the account. A page that a gateway serves does not:
/// its player signs in at that gateway (`websign`).
pub(crate) fn here() -> bool {
    HERE.with(Option::is_some)
}

/// Whether a gateway is administered from here: never from a page.
pub(crate) const ADMINISTERS: bool = false;

/// Where the sign-in stands.
#[derive(Default)]
pub(super) struct Door {
    /// The worker was asked who is there.
    asked: bool,
}

pub(super) fn door() -> Door {
    Door::default()
}

/// Nobody types a password in a page: the form has no field for one, and one
/// that came all the same goes nowhere.
pub(in crate::lobby) fn login(
    state: &mut LobbyState,
    _: &Mailbox,
    _username: String,
    password: String,
) {
    drop(zeroize::Zeroizing::new(password));
    state.lobby.clear_credentials();
    let said = super::sign_in_refusal(state.lobby.lang(), Error::Rejected);
    state
        .lobby
        .apply(baylee_client_core::lobby::LobbyEvent::Failed(said.into()));
}

/// Asks the worker once who is there. The form waits for as long as that
/// takes.
pub(in crate::lobby) fn attend(mut state: ResMut<LobbyState>, mailbox: Res<Mailbox>) {
    // Only looked at, because this runs in every frame: a lobby that is said to have
    // changed is drawn anew, and what is new in every frame never gets its picture and
    // loses the press that began on it.
    let waits = |central: &super::State| central.handle.is_none() && !central.door.asked;
    if !state.central.as_ref().is_some_and(waits) {
        return;
    }
    if let Some(central) = &mut state.central {
        central.door.asked = true;
    }
    follow_the_link();
    knock(&mut state, &mailbox, Knock::Who);
}

/// The press that signs in: off to the website, in this tab.
pub(in crate::lobby) fn leave_for_the_website(state: &mut LobbyState, mailbox: &Mailbox) {
    if state.central_pending() && !state.lobby.busy() {
        knock(state, mailbox, Knock::Begin);
    }
}

fn knock(state: &mut LobbyState, mailbox: &Mailbox, knock: Knock) {
    // Who is asked after a session has ended leaves the word that it has.
    if matches!(knock, Knock::Begin) {
        state.lobby.clear_status();
    }
    state.lobby.wait();
    let epoch = state.gateway_epoch;
    let target = mailbox.clone();
    wasm_bindgen_futures::spawn_local(async move {
        let reply = answered(knock).await;
        if let Ok(mut messages) = target.0.lock() {
            messages.push(Reply::Remote(epoch, Box::new(reply)));
        }
    });
}

async fn answered(knock: Knock) -> Reply {
    let Some(worker) = take_the_door() else {
        return Reply::CentralDoor(Outside::Unavailable(SignInStep::Start));
    };
    let mut opened = None;
    let far = worker.far().clone();
    let lives = far
        .work(async { opened = Some(worker.far().knock(knock).await) })
        .await;
    // A worker that failed is followed by a new one at the next press.
    let Some(opened) = opened.filter(|_| lives) else {
        return Reply::CentralDoor(Outside::Unavailable(SignInStep::Discover));
    };
    let answer = match opened {
        Opened::Signed(arrival) => {
            let (send, jobs) = mpsc::sync_channel(64);
            let mut handle = Handle::over(&arrival, send);
            let mut drafts = None;
            let asked = far.work(async {
                drafts = far.clerk().local_vault_key(Private::scope()).await.ok();
            });
            if !asked.await {
                return Reply::CentralDoor(Outside::Unavailable(SignInStep::Restore));
            }
            handle.draft_store = drafts.map(Private::new);
            let line = Arc::clone(&handle.line);
            HERE.with(|here| {
                if let Some(here) = here {
                    here.account.replace(Some(worker.far().clone()));
                }
            });
            wasm_bindgen_futures::spawn_local(run(worker, jobs, line));
            return Reply::Central(Ok(Box::new(Restored::of(handle, *arrival))));
        }
        Opened::Nobody => Reply::CentralDoor(Outside::Nobody),
        // The browser leaves the page; nothing stands here after that.
        Opened::Website(address) => match baylee_account_page::leave::for_the_website(&address) {
            Ok(()) => Reply::CentralDoor(Outside::Nobody),
            Err(_) => Reply::CentralDoor(Outside::Unavailable(SignInStep::Authenticate)),
        },
        Opened::Refused(why) => Reply::CentralDoor(Outside::Failed(why)),
        Opened::NotYours => Reply::CentralDoor(Outside::NotYours),
    };
    HERE.with(|here| {
        if let Some(here) = here {
            here.door.replace(Some(worker));
        }
    });
    answer
}

/// The worker at the door, or a new one after a sign-out.
fn take_the_door() -> Option<AccountWorker> {
    HERE.with(|here| {
        let here = here.as_ref()?;
        here.door
            .take()
            .filter(|worker| worker.far().lives())
            .or_else(|| AccountWorker::start(&here.script).ok())
    })
}

/// Why nobody is signed in.
pub(crate) enum Outside {
    Nobody,
    Unavailable(SignInStep),
    Failed(Error),
    /// The page was opened with an answer to a sign-in begun elsewhere.
    NotYours,
}

/// Says so on the form. A code is good for a minute, and for the browser that
/// asked for it.
pub(in crate::lobby) fn at_the_door(state: &mut LobbyState, mailbox: &Mailbox, why: Outside) {
    state.lobby.stop_waiting();
    if !matches!(why, Outside::Nobody) {
        state.lobby.clear_status();
    }
    match why {
        Outside::Nobody => {}
        Outside::Unavailable(step) => {
            let said = super::failed_at(state.lobby.lang(), step, Error::Unavailable);
            state.lobby.say(said);
        }
        Outside::Failed(Error::Rejected) => {
            bevy::log::warn!("Central refused the website sign-in response");
            state.lobby.tell_refusal(Phrase::WebSignInStale, &[]);
        }
        Outside::Failed(error) => {
            let said = super::sign_in_refusal(state.lobby.lang(), error);
            state.lobby.say(said);
        }
        // Whoever was signed in here before still is, so the worker is asked again.
        Outside::NotYours => {
            bevy::log::warn!("Central sign-in response belongs to another browser");
            knock(state, mailbox, Knock::Who);
            state.lobby.tell_refusal(Phrase::WebSignInNotYours, &[]);
        }
    }
}

/// How often the account's worker hears that somebody is there.
const SAY_EVERY: Duration = Duration::from_mins(1);

/// Tells the worker that somebody uses the page: a key, the pointer, a finger, a
/// game that runs, a search for one, or a chair at a table that waits for others. A
/// session nobody uses is not renewed, so a page left open ends it
/// (`clerk::far::Served`).
pub(in crate::lobby) fn in_use(
    mut said: Local<Option<Instant>>,
    phase: Res<State<DuelPhase>>,
    state: Res<LobbyState>,
    mut keys: MessageReader<KeyboardInput>,
    mut buttons: MessageReader<MouseButtonInput>,
    mut moves: MessageReader<CursorMoved>,
    mut wheel: MessageReader<MouseWheel>,
    mut touches: MessageReader<TouchInput>,
) {
    let hand = keys.read().count()
        + buttons.read().count()
        + moves.read().count()
        + wheel.read().count()
        + touches.read().count();
    let plays = matches!(phase.get(), DuelPhase::Opening | DuelPhase::Playing)
        || state.ranked_net.searching_since().is_some()
        || state.lobby.awaiting().is_some();
    if (hand == 0 && !plays) || said.is_some_and(|at| at.elapsed() < SAY_EVERY) {
        return;
    }
    HERE.with(|here| {
        let account = here.as_ref().map(|here| here.account.borrow());
        if let Some(account) = account.as_deref().and_then(Option::as_ref) {
            account.used();
            *said = Some(Instant::now());
        }
    });
}

/// What Central tells anybody, asked in a worker of its own.
pub(crate) fn errands() -> Result<Errands, Error> {
    HERE.with(|here| {
        let here = here.as_ref().ok_or(Error::Unavailable)?;
        let mut worker = here.errands.borrow_mut();
        if worker.as_ref().is_none_or(|worker| !worker.far().lives()) {
            *worker = AccountWorker::start(&here.script).ok();
        }
        worker
            .as_ref()
            .map(|worker| worker.far().errands())
            .ok_or(Error::Unavailable)
    })
}

/// Opens the push socket with a ticket the worker asks for. Without one the
/// next try comes later.
async fn dial(worker: &AccountWorker, push: &mut Push) {
    let far = worker.far();
    let mut given = None;
    far.work(async { given = far.clerk().push_socket().await.ok() })
        .await;
    match given {
        Some(way) => {
            let socket = crate::transport::ws_connect(way.url, super::line::options());
            push.dialled(socket.ok(), Some(&way.ticket));
        }
        None => push.dialled(None, None),
    }
}

/// How often the lobby's jobs and the push socket are looked after.
const LOOK_EVERY: std::time::Duration = std::time::Duration::from_millis(20);

/// Hands the lobby's jobs to the worker until the account is gone or the last
/// handle is. The worker itself keeps the session alive.
async fn run(worker: AccountWorker, jobs: mpsc::Receiver<Job>, line: Arc<Line>) {
    let mut push = Push::default();
    while worker.far().lives() && line.active.load(Ordering::Acquire) {
        if push.due() {
            dial(&worker, &mut push).await;
        }
        push.hear(&line);
        loop {
            match jobs.try_recv() {
                // One that is not taken is dropped, and whoever waits for it
                // hears that.
                Ok(job) => drop(worker.submit(job)),
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) if line.stays.load(Ordering::Acquire) => {
                    return line.end();
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    worker.far().sign_out();
                    // Its last word comes when the session has ended at
                    // Central and nothing of it is kept.
                    while worker.far().lives() {
                        baylee_client_table::beside::after(LOOK_EVERY).await;
                    }
                    return line.end();
                }
            }
        }
        baylee_client_table::beside::after(LOOK_EVERY).await;
    }
    drop(push);
    let unused = worker.far().went_unused();
    line.unused.store(unused, Ordering::Release);
    line.end();
}
pub(in crate::lobby) fn install_security(_: &mut bevy::prelude::App) {}
