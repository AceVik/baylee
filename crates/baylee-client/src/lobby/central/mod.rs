//! Baylee Central sign-in, for a gateway that takes it (`central` in its
//! `GET /auth/config`): choosing one turns the account form into Central's,
//! and the sign-in admits the player to that gateway. Every other gateway
//! signs people in itself. Account secrets live on one bounded worker.
#![forbid(unsafe_code)]

use super::{
    Field, LeftCentral, Lobby, LobbyEvent, LobbyState, Mailbox, Registration, Reply,
    advent_table::cache::Cache as Cosmetics, http,
};
use baylee_account::{Account, Endpoint, Error, clerk::Clerk};
use baylee_client_core::refusal::{UPDATES_ITSELF, update_required};
use baylee_client_core::{
    Phrase, i18n::Lang, lobby::gateway_list, prefs::Preferences, social::presence,
};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, AtomicU64, Ordering},
    mpsc,
};

mod challenge_session;
pub(super) mod decks;
pub(crate) mod pairing;

/// A piece of account work. It asks through the [`Clerk`] and runs on the
/// account's thread, one at a time and to its end.
pub(crate) type Job = Box<dyn for<'a> FnOnce(&'a mut Clerk) -> Working<'a> + Send>;
/// A job under way.
type Working<'a> = std::pin::Pin<Box<dyn Future<Output = ()> + 'a>>;

fn job(operation: impl AsyncFnOnce(&mut Clerk) + Send + 'static) -> Job {
    Box::new(move |clerk| Box::pin(operation(clerk)))
}

type SaveResult = Arc<Mutex<Option<Result<(), Error>>>>;

/// How often the account worker renews its Central session: well inside the
/// 30 minutes one renewal grants.
const RENEW_EVERY: std::time::Duration = std::time::Duration::from_mins(10);
/// How soon a failed renewal is tried again (a Central restarting, or not
/// renewing yet).
const RENEW_RETRY: std::time::Duration = std::time::Duration::from_mins(1);
/// How soon Central's `/v1/ws` push socket is dialled again after a dial
/// that failed or a socket that closed; each failure in a row doubles it.
const REDIAL_FIRST: std::time::Duration = std::time::Duration::from_secs(2);
/// The longest wait between two dials of the push socket: a Central that is
/// down costs one thread and handshake a minute, not one every 2 s.
const REDIAL_MAX: std::time::Duration = std::time::Duration::from_mins(1);
/// How long a push socket must have stood live for its close to start the
/// redials over at [`REDIAL_FIRST`]. Saying "ready" is not enough: a Central
/// that accepts and closes again at once is backed off like one that refuses.
const REDIAL_SETTLED: std::time::Duration = std::time::Duration::from_secs(30);

/// The pace of the push socket's redials.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Redial {
    /// The wait the next failure gets.
    wait: std::time::Duration,
    /// Since when the socket standing now has said it is live.
    live_since: Option<std::time::Instant>,
}

impl Default for Redial {
    fn default() -> Self {
        Self {
            wait: REDIAL_FIRST,
            live_since: None,
        }
    }
}

impl Redial {
    /// The socket standing says it is live (its first saying counts).
    fn live(&mut self, now: std::time::Instant) {
        self.live_since.get_or_insert(now);
    }

    /// When to dial next, after a dial that failed or a socket that closed
    /// at `now`: the wait doubles each time, unless the socket that closed
    /// stood live for [`REDIAL_SETTLED`].
    fn next_dial(&mut self, now: std::time::Instant) -> std::time::Instant {
        let stood = self
            .live_since
            .take()
            .map_or(std::time::Duration::ZERO, |at| {
                now.saturating_duration_since(at)
            });
        if stood >= REDIAL_SETTLED {
            self.wait = REDIAL_FIRST;
        }
        let wait = self.wait;
        self.wait = (self.wait * 2).min(REDIAL_MAX);
        now + wait
    }
}

struct PendingSave {
    gateways: Vec<String>,
    result: SaveResult,
}

/// Handle to a serial worker; the UI cannot read or print its tokens or keys.
#[derive(Clone)]
pub(crate) struct Handle {
    pub(crate) public_id: Option<baylee_account::ranked::Id>,
    pub(super) cosmetics: Cosmetics,
    draft_store: Option<crate::buildui::draft::private::Private>,
    library: Arc<Mutex<decks::Versions>>,
    listed: decks::Listed,
    library_epoch: u64,
    send: mpsc::SyncSender<Job>,
    active: Arc<AtomicBool>,
    /// The worker leaves the Central session open when it stops.
    stays: Arc<AtomicBool>,
    /// Whether the Central `/v1/ws` push stream is currently connected.
    ws_live: Arc<AtomicBool>,
    /// Incremented whenever Central pushes a `chat` or `social` event over `/v1/ws`.
    chat_seq: Arc<AtomicU64>,
    /// Incremented whenever Central pushes a `social` event over `/v1/ws`.
    social_seq: Arc<AtomicU64>,
    /// Incremented whenever Central pushes a `presence` event over `/v1/ws`.
    presence_seq: Arc<AtomicU64>,
    /// Incremented whenever the push socket says `ready`: Central forgets
    /// what a client reported with its socket, so the report goes again.
    ready_seq: Arc<AtomicU64>,
    /// What the push socket last said of presence.
    seen: Arc<Mutex<Seen>>,
}

/// What Central's push socket last said of presence (`docs/client.md`
/// §"The contact status").
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Seen {
    /// The caller's accepted Central friends that are shown, by public tag,
    /// each with what Central says of it; a friend who chose offline is not
    /// among them.
    pub(crate) friends: std::collections::BTreeMap<String, presence::Shown>,
    /// The account's own choice, as Central keeps it. `None` before the
    /// socket's first `presence` frame, and from a Central that keeps none.
    pub(crate) me: Option<presence::Choice>,
    /// Whether the socket has said `presence` since it opened.
    pub(crate) told: bool,
    /// The tables friends share, by tag, as `table` frames said them and
    /// within Central's bounds (`presence::Table::valid`): kept until a frame
    /// clears one, a `presence` frame no longer lists the friend, or the
    /// socket goes. Used only while the friend is shown playing or at a table.
    pub(crate) tables: std::collections::BTreeMap<String, presence::Table>,
    /// Whether this socket's `ready` said Central takes a table with a
    /// report (`"tables":true`): an older Central refuses a report that
    /// carries one, so none is sent to it.
    pub(crate) takes_tables: bool,
}

/// The most friends' tables kept at once: as many friends as Central lets an
/// account have (`central_api::social::MAX_CONTACTS`), so a Central that names
/// tags it never lists cannot grow the map.
const MAX_TABLES: usize = 300;

#[derive(serde::Deserialize)]
struct CentralWsPush {
    event: String,
    #[serde(default)]
    online: Vec<String>,
    /// One letter per tag of `online`; absent from a Central before the status.
    #[serde(default)]
    states: Option<String>,
    /// The account's own choice; absent from a Central before the status.
    #[serde(default)]
    me: Option<String>,
    /// `ready`'s announcement that Central takes a table with a report; any
    /// value is read, and only `true` counts, so a later shape of it never
    /// costs the `ready` frame.
    #[serde(default)]
    tables: Option<serde_json::Value>,
    /// The friend a `table` frame is about.
    #[serde(default)]
    tag: Option<String>,
    /// The table it shares, read leniently: one that does not decode, or is
    /// absent, clears the friend's.
    #[serde(default, deserialize_with = "presence::Table::lenient")]
    table: Option<presence::Table>,
}

/// The worker keeps the account's preferences at Central for [`crate::prefs::Prefs`].
impl crate::prefs::CentralPrefs for Handle {
    fn save_preferences(
        &self,
        preferences: serde_json::Value,
        done: Box<dyn FnOnce(Result<(), Error>) + Send>,
    ) -> bool {
        self.save(Some(preferences), None, done)
    }
}

impl Handle {
    fn from_sender(send: mpsc::SyncSender<Job>) -> Self {
        let listed = decks::Listed::default();
        Self {
            public_id: None,
            cosmetics: Cosmetics::default(),
            draft_store: None,
            library: Arc::new(Mutex::new(decks::Versions::new(listed.clone()))),
            listed,
            library_epoch: decks::new_epoch(),
            send,
            active: Arc::new(AtomicBool::new(true)),
            stays: Arc::new(AtomicBool::new(false)),
            ws_live: Arc::new(AtomicBool::new(false)),
            chat_seq: Arc::new(AtomicU64::new(0)),
            social_seq: Arc::new(AtomicU64::new(0)),
            presence_seq: Arc::new(AtomicU64::new(0)),
            ready_seq: Arc::new(AtomicU64::new(0)),
            seen: Arc::new(Mutex::new(Seen::default())),
        }
    }
    #[cfg(test)]
    pub(crate) fn unavailable_for_test() -> Self {
        let (send, receive) = mpsc::sync_channel(1);
        drop(receive);
        Self::from_sender(send)
    }
    /// Give the passive fixture a live session lifetime. Its sink drops each
    /// job without running it, owns no account, and exits with the last handle.
    #[cfg(feature = "dev-control")]
    pub(in crate::lobby) fn inert_fixture_handle() -> Self {
        let (send, receive) = mpsc::sync_channel(8);
        std::thread::spawn(move || {
            for job in receive {
                drop(job);
            }
        });
        let mut handle = Self::from_sender(send);
        handle.public_id = Some([0; 16]);
        handle
    }
    /// A handle whose jobs the test receives, instead of a worker.
    #[cfg(test)]
    pub(crate) fn queued_for_test() -> (Self, mpsc::Receiver<Job>) {
        let (send, receive) = mpsc::sync_channel(4);
        (Self::from_sender(send), receive)
    }
    pub(crate) fn is_active(&self) -> bool {
        self.active.load(Ordering::Acquire)
    }
    pub(crate) fn ws_live(&self) -> bool {
        self.ws_live.load(Ordering::Acquire)
    }
    pub(crate) fn chat_seq(&self) -> u64 {
        self.chat_seq.load(Ordering::Acquire)
    }
    pub(crate) fn social_seq(&self) -> u64 {
        self.social_seq.load(Ordering::Acquire)
    }
    pub(crate) fn presence_seq(&self) -> u64 {
        self.presence_seq.load(Ordering::Acquire)
    }
    pub(crate) fn ready_seq(&self) -> u64 {
        self.ready_seq.load(Ordering::Acquire)
    }
    pub(crate) fn seen(&self) -> Seen {
        self.seen.lock().map_or_default(|seen| seen.clone())
    }
    /// Whether the push socket standing now said that Central takes a table
    /// with a report ([`Seen::takes_tables`]).
    pub(crate) fn takes_tables(&self) -> bool {
        self.seen.lock().is_ok_and(|seen| seen.takes_tables)
    }
    #[cfg(test)]
    pub(crate) fn set_ws_live_for_test(&self, live: bool) {
        self.ws_live.store(live, Ordering::Release);
    }
    #[cfg(test)]
    pub(crate) fn push_social_for_test(&self) {
        self.social_seq.fetch_add(1, Ordering::AcqRel);
        self.chat_seq.fetch_add(1, Ordering::AcqRel);
    }
    #[cfg(test)]
    pub(crate) fn set_seen_for_test(&self, seen: Seen) {
        if let Ok(mut held) = self.seen.lock() {
            *held = seen;
        }
        self.presence_seq.fetch_add(1, Ordering::AcqRel);
    }
    #[cfg(test)]
    pub(crate) fn say_ready_for_test(&self) {
        self.ready_seq.fetch_add(1, Ordering::AcqRel);
    }
    /// A client restarting into an update stays signed in: signing out at Central
    /// ends the gateway's session too, and the next client takes that one up.
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    pub(crate) fn stay_signed_in(&self) {
        self.stays.store(true, Ordering::Release);
    }
    /// Enqueue bounded account work without exposing SDK keys or tokens to the UI.
    pub(crate) fn submit(&self, operation: impl AsyncFnOnce(&mut Clerk) + Send + 'static) -> bool {
        self.active.load(Ordering::Acquire) && self.send.try_send(job(operation)).is_ok()
    }

    pub(crate) fn chat_identity(&self) -> Result<baylee_account::chat::DeviceKey, Error> {
        self.call(async |account| account.chat_identity().await)
    }

    pub(crate) fn chat_history(
        &self,
        device: baylee_account::chat::ChatDevice,
    ) -> Result<std::collections::BTreeMap<String, Vec<u8>>, Error> {
        self.call(async move |account| account.read_chat_history(device).await)
    }
    /// Blocking adapter for an existing background job; never called by a render system.
    /// The live gateway's records are filed under the address its keys are
    /// bound to (`gateway_list::keyed`), by every client before and after its move.
    pub(crate) fn chat_devices(
        &self,
        gateway: String,
        tag: String,
    ) -> Result<Vec<baylee_account::chat::ChatDevice>, Error> {
        let (origin, alias) = gateway_list::chat_origins(&gateway);
        let (origin, alias) = (origin.to_owned(), alias.map(str::to_owned));
        self.call(async move |account| account.chat_devices(origin, alias, tag).await)
    }

    pub(crate) fn archive_chat_device(
        &self,
        device: baylee_account::chat::ChatDevice,
    ) -> Result<(), Error> {
        self.call(async move |account| account.archive_chat_device(device).await)
    }

    pub(crate) fn retire_chat_device(
        &self,
        device: baylee_account::chat::ChatDevice,
    ) -> Result<(), Error> {
        self.call(async move |account| account.retire_chat_device(device).await)
    }

    pub(crate) fn remember_chat_installation(
        &self,
        device: baylee_account::chat::ChatDevice,
        installation: String,
    ) -> Result<(), Error> {
        self.call(async move |account| {
            account
                .remember_chat_installation(device, installation)
                .await
        })
    }

    pub(crate) fn upload_chat_history(
        &self,
        device: baylee_account::chat::ChatDevice,
        files: std::collections::BTreeMap<String, Vec<u8>>,
    ) -> Result<(), Error> {
        self.call(async move |account| account.upload_chat_history(device, files).await)
    }

    pub(super) fn call<T: Send + 'static>(
        &self,
        operation: impl AsyncFnOnce(&mut Clerk) -> Result<T, Error> + Send + 'static,
    ) -> Result<T, Error> {
        let (send, receive) = mpsc::sync_channel(1);
        if !self.active.load(Ordering::Acquire) {
            return Err(Error::Rejected);
        }
        self.send
            .try_send(job(async move |account| {
                let _ = send.send(operation(account).await);
            }))
            .map_err(|_| Error::Busy)?;
        receive.recv().map_err(|_| Error::Unavailable)?
    }

    fn start(account: Account) -> Result<Self, Error> {
        let public_id = account.public_id();
        let draft_store = crate::buildui::draft::private::Private::for_account(&account)?;
        let (send, receive) = mpsc::sync_channel::<Job>(64);
        let handle = Self {
            public_id: Some(public_id),
            cosmetics: Cosmetics::for_account(&account),
            draft_store: Some(draft_store),
            ..Self::from_sender(send)
        };
        let worker_active = handle.active.clone();
        let worker_stays = handle.stays.clone();
        let worker_ws_live = handle.ws_live.clone();
        let worker_chat_seq = handle.chat_seq.clone();
        let worker_social_seq = handle.social_seq.clone();
        let worker_presence_seq = handle.presence_seq.clone();
        let worker_ready_seq = handle.ready_seq.clone();
        let worker_seen = handle.seen.clone();
        std::thread::Builder::new()
            .name("central-account".into())
            .spawn(move || {
                let mut clerk = Clerk::new(account);
                let fallback_interval = std::time::Duration::from_secs(10);
                let mut redial = Redial::default();
                let mut checked = std::time::Instant::now();
                let mut renew_at = std::time::Instant::now() + RENEW_EVERY;
                let mut ws = None;
                let mut next_dial = std::time::Instant::now();
                loop {
                    if ws.is_none() && std::time::Instant::now() >= next_dial {
                        ws = dial_central_ws(clerk.account());
                        if ws.is_none() {
                            next_dial = redial.next_dial(std::time::Instant::now());
                        }
                    }
                    if let Some((_, rx)) = &ws {
                        let (disconnected, revoked) = drain_central_ws(
                            rx,
                            &worker_ws_live,
                            &worker_chat_seq,
                            &worker_social_seq,
                            &worker_presence_seq,
                            &worker_ready_seq,
                            &worker_seen,
                        );
                        if revoked {
                            worker_ws_live.store(false, Ordering::Release);
                            worker_active.store(false, Ordering::Release);
                            break;
                        }
                        if disconnected {
                            worker_ws_live.store(false, Ordering::Release);
                            forget_seen(&worker_seen, &worker_presence_seq);
                            ws = None;
                            next_dial = redial.next_dial(std::time::Instant::now());
                        } else if worker_ws_live.load(Ordering::Acquire) {
                            redial.live(std::time::Instant::now());
                        }
                    }
                    if !worker_ws_live.load(Ordering::Acquire)
                        && checked.elapsed() >= fallback_interval
                    {
                        if matches!(clerk.account().check_active(), Err(Error::Rejected)) {
                            worker_active.store(false, Ordering::Release);
                            break;
                        }
                        checked = std::time::Instant::now();
                    }
                    if std::time::Instant::now() >= renew_at {
                        let next = if clerk.account().renew().is_ok() {
                            RENEW_EVERY
                        } else {
                            RENEW_RETRY
                        };
                        renew_at = std::time::Instant::now() + next;
                    }
                    match receive.recv_timeout(std::time::Duration::from_millis(50)) {
                        Ok(job) => bevy::tasks::block_on(job(&mut clerk)),
                        Err(mpsc::RecvTimeoutError::Timeout) => {}
                        Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    }
                }
                worker_ws_live.store(false, Ordering::Release);
                drop(ws);
                if !worker_stays.load(Ordering::Acquire) {
                    let _ = clerk.into_account().logout();
                }
            })
            .map_err(|_| Error::Unavailable)?;
        Ok(handle)
    }

    pub(crate) fn save(
        &self,
        preferences: Option<serde_json::Value>,
        gateways: Option<Vec<String>>,
        done: impl FnOnce(Result<(), Error>) + Send + 'static,
    ) -> bool {
        if !self.active.load(Ordering::Acquire) {
            return false;
        }
        self.send
            .try_send(job(async move |account| {
                done(account.save(preferences, gateways).await);
            }))
            .is_ok()
    }
}

/// A push socket that went no longer speaks for Central: what it said of
/// presence is forgotten, and until the next one has spoken a game gateway's
/// word of a friend stands again (`docs/client.md` §"The contact status").
fn forget_seen(seen: &Mutex<Seen>, presence_seq: &AtomicU64) {
    if let Ok(mut seen) = seen.lock()
        && *seen != Seen::default()
    {
        *seen = Seen::default();
        presence_seq.fetch_add(1, Ordering::AcqRel);
    }
}

/// What a `ready`, `presence` or `table` frame changes of what the socket
/// said (`docs/client.md` §"The contact status"); any other event changes
/// nothing of it. `ready` says whether Central takes a table with a report; a
/// `presence` frame replaces the friends shown and the choice, and forgets
/// the tables of friends it no longer lists; a `table` frame sets or clears
/// one friend's table, keeping one only within Central's bounds. A tag not
/// yet held is taken only while fewer than [`MAX_TABLES`] are: the frame
/// comes before the `presence` frame that lists the friend, so it cannot wait
/// for that list.
fn take_frame(held: &mut Seen, parsed: CentralWsPush) {
    match parsed.event.as_str() {
        "ready" => {
            held.takes_tables =
                parsed.tables.as_ref().and_then(serde_json::Value::as_bool) == Some(true);
        }
        "presence" => {
            // A frame that says less (an older Central, a letter not known)
            // shows its friends online.
            let friends: std::collections::BTreeMap<String, presence::Shown> =
                presence::Shown::read(&parsed.online, parsed.states.as_deref())
                    .into_iter()
                    .map(|(tag, shown)| (tag.to_owned(), shown))
                    .collect();
            held.tables.retain(|tag, _| friends.contains_key(tag));
            held.friends = friends;
            held.me = parsed.me.as_deref().and_then(presence::Choice::named);
            held.told = true;
        }
        "table" => {
            let Some(tag) = parsed
                .tag
                .filter(|tag| baylee_protocol::social::valid_tag(tag))
            else {
                return;
            };
            match parsed.table.filter(presence::Table::valid) {
                Some(table) if held.tables.len() < MAX_TABLES || held.tables.contains_key(&tag) => {
                    held.tables.insert(tag, table);
                }
                Some(_) => {}
                None => {
                    held.tables.remove(&tag);
                }
            }
        }
        _ => {}
    }
}

fn drain_central_ws(
    rx: &crate::transport::WsReceiver,
    ws_live: &AtomicBool,
    chat_seq: &AtomicU64,
    social_seq: &AtomicU64,
    presence_seq: &AtomicU64,
    ready_seq: &AtomicU64,
    seen: &Mutex<Seen>,
) -> (bool, bool) {
    let mut disconnected = false;
    let mut revoked = false;
    for event in crate::transport::drain_socket(rx) {
        match event {
            ewebsock::WsEvent::Message(ewebsock::WsMessage::Text(text)) => {
                if let Ok(parsed) = serde_json::from_str::<CentralWsPush>(&text) {
                    let event = parsed.event.clone();
                    if matches!(event.as_str(), "ready" | "presence" | "table")
                        && let Ok(mut held) = seen.lock()
                    {
                        take_frame(&mut held, parsed);
                    }
                    match event.as_str() {
                        "ready" => {
                            ws_live.store(true, Ordering::Release);
                            chat_seq.fetch_add(1, Ordering::AcqRel);
                            social_seq.fetch_add(1, Ordering::AcqRel);
                            ready_seq.fetch_add(1, Ordering::AcqRel);
                        }
                        "chat" => {
                            chat_seq.fetch_add(1, Ordering::AcqRel);
                        }
                        "social" => {
                            social_seq.fetch_add(1, Ordering::AcqRel);
                            chat_seq.fetch_add(1, Ordering::AcqRel);
                        }
                        "presence" | "table" => {
                            presence_seq.fetch_add(1, Ordering::AcqRel);
                        }
                        "revoked" => {
                            revoked = true;
                            break;
                        }
                        _ => {}
                    }
                }
            }
            ewebsock::WsEvent::Opened | ewebsock::WsEvent::Message(_) => {}
            ewebsock::WsEvent::Closed | ewebsock::WsEvent::Error(_) => {
                disconnected = true;
                break;
            }
        }
    }
    (disconnected, revoked)
}

fn dial_central_ws(
    account: &Account,
) -> Option<(crate::transport::WsSender, crate::transport::WsReceiver)> {
    let bearer = account.bearer_header()?;
    let origin = account.endpoint_origin().trim_end_matches('/');
    let ws_origin = if let Some(rest) = origin.strip_prefix("https://") {
        format!("wss://{rest}")
    } else {
        let rest = origin.strip_prefix("http://")?;
        format!("ws://{rest}")
    };
    let url = format!("{ws_origin}/v1/ws");
    let options = ewebsock::Options {
        max_incoming_frame_size: 4096,
        ..ewebsock::Options::default()
    };
    crate::transport::ws_connect_with_bearer(url, bearer, options).ok()
}

#[allow(clippy::struct_excessive_bools)]
pub(crate) struct State {
    endpoint: Result<Endpoint, Error>,
    pub(super) local_gateways: Vec<String>,
    pub(super) handle: Option<Handle>,
    saved_gateways: Vec<String>,
    saving: Option<PendingSave>,
    sync_failed: bool,
    /// The gateway that asked for Central sign-in, admitted to once it is
    /// done; `None` when Central was turned on without one.
    bound: Option<String>,
    /// That gateway's own guest door, and who it lets in new, when it takes
    /// guests too (`auth_mode` `mixed`): Central's form offers it beside the
    /// sign-in ([`guest_instead`]).
    guest_door: Option<Registration>,
    /// A `baylee:` link opened this sign-in (`lobby::links`): `‹` goes back
    /// to the device's gateways, as from a gateway that asked for it.
    linked: bool,
    /// A sign-in from baylee.app under way over this form ([`pairing`]).
    /// Kept here so that whatever ends the form ends the pairing: its
    /// worker reads the dropped channel as a no.
    pub(crate) pairing: Option<pairing::Pairing>,
    /// Central's own terms wait for the signed-in account: their sheet is
    /// up before any gateway, nothing is admitted or synced (Central
    /// refuses tickets and writes until they are accepted).
    pub(super) terms_pending: bool,
    /// A Central ticket is being exchanged with the chosen gateway.
    pub(super) admitting: bool,
    /// The last admission asked for was refused ([`guest_door_open`]).
    turned_away: bool,
    /// The chosen gateway's `GET /auth/config` says it takes no Central
    /// sign-in ([`guest_door_open`]).
    pub(super) no_central_here: bool,
    /// The Central account's `DisplayName#Tag` (or username), shown in the
    /// Lobby profile pill even before a gateway is selected.
    pub(crate) profile_handle: Option<String>,
}

pub(super) struct Restored {
    handle: Handle,
    gateways: Vec<String>,
    preferences: Preferences,
    /// The sign-in found Central's terms in force unaccepted (and a gateway
    /// account's move, if any, waiting for them).
    terms_pending: bool,
    profile_handle: Option<String>,
}

pub(super) fn enable(state: &mut LobbyState) {
    let endpoint = endpoint();
    state.central = Some(State {
        endpoint,
        local_gateways: std::mem::take(&mut state.gateways),
        handle: None,
        saved_gateways: Vec::new(),
        saving: None,
        sync_failed: false,
        bound: None,
        guest_door: None,
        linked: false,
        pairing: None,
        terms_pending: false,
        admitting: false,
        turned_away: false,
        no_central_here: false,
        profile_handle: None,
    });
    state.gateway_selected = false;
    state.left_central = LeftCentral::No;
    state.gateway_cursor = None;
    state.probes.clear();
    state.lobby.set_gateway_ready(true);
    state.lobby.set_registration(Registration::Off);
    state.lobby.set_guests_enabled(false);
}

/// [`enable`] from the device's list: what its addresses said of themselves
/// stays true, and is there again when the list comes back.
fn enable_over_the_list(state: &mut LobbyState) {
    let probes = std::mem::take(&mut state.probes);
    enable(state);
    state.probes = probes;
}

impl State {
    /// Whether `‹` leads back from this sign-in to the device's gateways:
    /// a gateway asked for it, or a link opened it.
    pub(super) fn has_way_back(&self) -> bool {
        self.bound.is_some() || self.linked
    }
}

/// A `baylee:` link asks for Central's sign-in (`lobby::links`): the form
/// the official gateway would open, with `‹` back to the device's own
/// gateways and no gateway entered afterwards; the account's list is shown
/// instead. Nothing when Central is on already.
pub(super) fn from_link(state: &mut LobbyState) {
    if state.central.is_some() {
        return;
    }
    enable_over_the_list(state);
    if let Some(central) = &mut state.central {
        central.linked = true;
    }
}

/// The chosen gateway takes Central sign-ins: the account form becomes
/// Central's, and the sign-in admits the player to that gateway. A gateway
/// that takes guests too keeps its guest door on that form. Nothing when
/// Central is on already, or a session on the gateway is.
/// Records `gateway` so a subsequent Central sign-in enters it once ready.
pub(super) fn bind_gateway(state: &mut LobbyState, gateway: String) {
    if let Some(central) = &mut state.central {
        central.bound = Some(gateway);
    }
}

pub(super) fn bound(state: &mut LobbyState) {
    if state.central.is_some() || !state.gateway_selected || state.lobby.token().is_some() {
        return;
    }
    let gateway = state.gateway.clone();
    let guest_door = state
        .lobby
        .guests_enabled()
        .then(|| state.lobby.registration());
    enable_over_the_list(state);
    if let Some(central) = &mut state.central {
        central.bound = Some(gateway);
        central.guest_door = guest_door;
    }
    if guest_door.is_some() {
        state.lobby.set_guests_enabled(true);
    }
}

/// Play as guest from Central's form that a gateway taking guests too
/// asked for: Central is off again, the device's own gateways are back, and
/// that gateway stays chosen with its guest door as it offered it, so the
/// guest comes in as on any gateway that takes guests. `false`, and nothing
/// changed, when the form offers no guest door.
pub(super) fn guest_instead(state: &mut LobbyState) -> bool {
    let Some(registration) = state
        .central
        .as_ref()
        .filter(|central| central.handle.is_none() && central.bound.is_some())
        .and_then(|central| central.guest_door)
    else {
        return false;
    };
    let Some(central) = state.central.take() else {
        return false;
    };
    state.gateways = central.local_gateways;
    state.gateway_selected = true;
    state.lobby.set_gateway_ready(true);
    state.lobby.set_registration(registration);
    state.lobby.set_guests_enabled(true);
    true
}

/// Back from Central's sign-in that a gateway (or a link) asked for:
/// Central is off again and the device's own gateways are back. Central
/// turned on without either has no way back: `‹` and Esc stay put, and the
/// way past it is the player's own press ([`without_account`]).
pub(super) fn leave(state: &mut LobbyState) {
    if state.central.as_ref().is_some_and(State::has_way_back) {
        close(state);
    }
}

/// Past the sign-in without an account, from the form a launch opens: nobody
/// without an account, and nobody at all while Central is down, stands before
/// a closed door. Central is off, the device's own gateways are back, and
/// nothing typed for Central stays behind them. A gateway reached from there
/// asks for what it asks for, its terms on their own sheet. Nothing while a
/// sign-in is out, or once one stands.
pub(super) fn without_account(state: &mut LobbyState) {
    if state.central_pending() && !state.lobby.busy() {
        state.lobby.clear_credentials();
        state.lobby.clear_status();
        close(state);
    }
}

/// From the device's own gateways to Central's sign-in, the form a launch
/// opens. Nothing when Central is on already.
pub(super) fn back_to_sign_in(state: &mut LobbyState) {
    if state.central.is_none() {
        state.lobby.clear_status();
        enable_over_the_list(state);
    }
}

/// Central off, the device's own gateways back, the gateway form shown.
fn close(state: &mut LobbyState) {
    let Some(central) = state.central.take() else {
        return;
    };
    state.drafts.bind(0, None);
    state.gateway_epoch = state.gateway_epoch.wrapping_add(1);
    state.left_central = if central.has_way_back() {
        LeftCentral::WayBack
    } else {
        LeftCentral::Door
    };
    state.gateways = central.local_gateways;
    state.gateway_selected = false;
    state.gateway_cursor = (!state.gateways.is_empty()).then_some(0);
    state.lobby.set_gateway_ready(false);
}

#[cfg_attr(
    not(all(
        not(target_arch = "wasm32"),
        any(debug_assertions, feature = "dev-control")
    )),
    allow(clippy::unnecessary_wraps)
)] // The dev override can fail.
pub(crate) fn endpoint() -> Result<Endpoint, Error> {
    // A unit test never reaches the live Central: a sign-in or a pairing it
    // starts meets a loopback port nobody answers on.
    if cfg!(test) {
        return Endpoint::development("http://127.0.0.1:9");
    }
    // Development is explicit and loopback-only; a bad override never falls back to live.
    #[cfg(all(
        not(target_arch = "wasm32"),
        any(debug_assertions, feature = "dev-control")
    ))]
    if let Some(origin) = std::env::var_os("BAYLEE_CENTRAL_DEV_ENDPOINT") {
        return Endpoint::development(origin.to_str().ok_or(Error::Rejected)?);
    }
    Ok(Endpoint::live())
}

/// The next sign-in goes to `endpoint`: the chat's test between real clients
/// (`crate::social::live`) has a Central of its own on loopback.
#[cfg(all(
    test,
    not(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))
))]
pub(super) fn meet(state: &mut LobbyState, endpoint: Endpoint) {
    if let Some(central) = &mut state.central {
        central.endpoint = Ok(endpoint);
    }
}

pub(super) fn login(state: &mut LobbyState, mailbox: &Mailbox, username: String, password: String) {
    state.lobby.clear_credentials();
    let Some(central) = &state.central else {
        return;
    };
    let endpoint = central.endpoint.clone();
    let gateways = gateway_list::filed(&central.local_gateways);
    let target = mailbox.clone();
    let epoch = state.gateway_epoch;
    let already_signed_in = central.handle.is_some();
    let password = zeroize::Zeroizing::new(password);
    let launched = std::thread::Builder::new()
        .name("central-login".into())
        .spawn(move || {
            let result = (|| {
                if already_signed_in {
                    return Err(Error::Rejected);
                }
                let username = baylee_protocol::names::username(&username)
                    .map_err(|_| Error::Rejected)?
                    .key;
                let endpoint = endpoint?;
                let account = Account::login(
                    endpoint.clone(),
                    username.clone(),
                    password.to_string(),
                    gateways,
                )?;
                drop(password);
                let profile_handle = account.profile_handle().unwrap_or(username);
                restored(account, profile_handle)
            })();
            if let Ok(mut messages) = target.0.lock() {
                messages.push(Reply::Remote(
                    epoch,
                    Box::new(Reply::Central(result.map(Box::new))),
                ));
            }
        });
    if launched.is_err() {
        state
            .lobby
            .apply(LobbyEvent::Failed(message(state.lobby.lang()).into()));
    }
}

/// What a signed-in account brings to the lobby, its worker started: a
/// password's sign-in or a pairing's, with its `Name#tag` (or username) for
/// the header.
fn restored(mut account: Account, profile_handle: String) -> Result<Restored, Error> {
    // Neither is worth a refused sign-in: a setting that does not read takes
    // its default, and an older name that could not be removed now goes with
    // the next save.
    let _ = account.retire_old_names();
    let preferences = Preferences::from_account(account.data().preferences.clone());
    let gateways = account.data().gateways.clone();
    // Central's own terms come before any gateway: a sign-in that finds them
    // unaccepted shows them first.
    let terms_pending = account.central_terms_open();
    Ok(Restored {
        handle: Handle::start(account)?,
        gateways,
        preferences,
        terms_pending,
        profile_handle: Some(profile_handle),
    })
}

pub(super) fn receive(
    state: &mut LobbyState,
    prefs: &mut crate::prefs::Prefs,
    mailbox: &Mailbox,
    result: Result<Box<Restored>, Error>,
) {
    match result {
        Ok(restored) => {
            let restored = *restored;
            let Some(central) = &mut state.central else {
                return;
            };
            central.saved_gateways.clone_from(&restored.gateways);
            central.handle = Some(restored.handle.clone());
            state.drafts.bind(
                restored.handle.library_epoch(),
                restored.handle.draft_store(),
            );
            central.terms_pending = restored.terms_pending;
            central.profile_handle.clone_from(&restored.profile_handle);
            prefs.attach_central(restored.handle, restored.preferences);
            state.decks.filing = super::decks::organizer::Filing::default();
            let lang = state.lobby.lang();
            let username = state.lobby.field(Field::Username).to_string();
            let me_handle = restored.profile_handle.or_else(|| {
                let trimmed = username.trim();
                (!trimmed.is_empty()).then(|| trimmed.to_string())
            });
            state.lobby = Lobby::new();
            state.lobby.set_lang(lang);
            state.lobby.set_field(Field::Username, &username);
            if let Some(handle) = me_handle {
                state.lobby.set_me(baylee_client_core::lobby::strips::Me {
                    handle,
                    guest: false,
                });
            }
            state.lobby.set_gateway_ready(false);
            state.lobby.set_registration(Registration::Off);
            state.lobby.set_guests_enabled(false);
            state.gateway_selected = false;
            state.left_central = LeftCentral::No;
            state.gateway_filter = baylee_client_core::lobby::gateway_list::GatewayFilter::All;
            state.gateway_sort = baylee_client_core::lobby::gateway_list::GatewaySort::LastUsed;
            state.gateway_collapsed = [false, true, true];
            // The document names the live gateway by its first address
            // (`gateway_list::filed`); this client shows it by today's.
            state.gateways = gateway_list::renamed(restored.gateways);
            // The gateway that asked for this sign-in (or came with a pairing
            // link) is where the player was going: it joins the account's list
            // (synced back to Central by `sync_gateways`) and is entered, after
            // Central's own terms where they wait (`front::terms`).
            let bound = state
                .central
                .as_ref()
                .and_then(|central| central.bound.clone());
            let mut bound_saved = true;
            if let Some(gateway) = &bound
                && !state.gateways.contains(gateway)
            {
                if state.gateways.len() < super::links::ACCOUNT_GATEWAYS {
                    state.gateways.push(gateway.clone());
                } else {
                    bound_saved = false;
                    state.lobby.tell_refusal(Phrase::LinkGatewayListFull, &[]);
                }
            }
            let visible = state.visible_gateway_indices();
            state.gateway_cursor = visible.first().copied();
            for url in state.unasked_gateways() {
                http::probe_gateway(url, mailbox);
            }
            if bound_saved
                && let Some(gateway) = bound
                && let Some(index) = state.gateways.iter().position(|g| g == &gateway)
                && state.select_gateway(index)
            {
                http::probe_registration(state, mailbox);
                if !restored.terms_pending {
                    admit(state, mailbox);
                }
            }
        }
        Err(error) => {
            let said = sign_in_refusal(state.lobby.lang(), error);
            state.lobby.apply(LobbyEvent::Failed(said.into()));
        }
    }
}

/// Why a sign-in failed: a client too old for Central says so, in its own
/// words, and everything else is the one sentence that names no reason.
fn sign_in_refusal(lang: Lang, error: Error) -> &'static str {
    match error {
        Error::UpdateRequired => update_required(UPDATES_ITSELF).text(lang),
        _ => message(lang),
    }
}

/// Asks Central for a ticket to the chosen gateway and redeems it there.
///
/// Whatever goes wrong is said to the player ([`admission_answered`]). It is
/// never answered by trying something else in their name: a guest is the
/// player's own choice ([`guest_door_open`]), and a gateway's terms are
/// accepted on their sheet and nowhere else (`front::terms`).
pub(super) fn admit(state: &mut LobbyState, mailbox: &Mailbox) {
    let Some(handle) = state.central.as_ref().and_then(|s| s.handle.clone()) else {
        return;
    };
    if let Some(central) = &mut state.central {
        central.admitting = true;
        central.turned_away = false;
    }
    let gateway = state.gateway.clone();
    let epoch = state.gateway_epoch;
    let target = mailbox.clone();
    let lang = state.lobby.lang();
    state.lobby.tell(Phrase::GatewayConnecting, &[]);
    let asked = handle
        .send
        .try_send(job(async move |account| {
            let admission = account.admit_saying(gateway).await;
            admission_answered(admission, lang, epoch, &target);
        }))
        .is_ok();
    if !asked {
        admission_answered(Err(Error::Busy.into()), lang, epoch, mailbox);
    }
}

/// Leaves what an admission answered in the mailbox: the session with the
/// news about terms it brought, or the refusal in words, and nothing else.
fn admission_answered(
    admission: Result<baylee_account::Admission, baylee_account::Turned>,
    lang: Lang,
    epoch: u64,
    mailbox: &Mailbox,
) {
    if admission
        .as_ref()
        .is_err_and(|turned| turned.error == Error::TermsRequired)
    {
        post_terms_required(mailbox, epoch);
        return;
    }
    let stale = admission.as_ref().ok().and_then(|value| value.terms_stale);
    let renewal = admission
        .as_ref()
        .ok()
        .and_then(|value| Some((value.token.clone(), value.renew_in?)));
    let event = match admission {
        Ok(mut value) => LobbyEvent::LoggedIn {
            token: std::mem::take(&mut value.token),
            username: value.username.take(),
        },
        Err(turned) => LobbyEvent::Failed(refusal(lang, turned)),
    };
    if let Ok(mut messages) = mailbox.0.lock() {
        if let Some(stale) = stale {
            messages.push(Reply::Remote(
                epoch,
                Box::new(Reply::Terms(super::front::terms::TermsReply::Stale(stale))),
            ));
        }
        let central_bound = matches!(event, LobbyEvent::LoggedIn { .. });
        messages.push(Reply::Remote(epoch, Box::new(Reply::Event(event))));
        if let Some((token, renew_in)) = renewal {
            let renewed = LobbyEvent::BearerRenewed { token, renew_in };
            messages.push(Reply::Remote(epoch, Box::new(Reply::Event(renewed))));
        }
        if central_bound {
            messages.push(Reply::Remote(
                epoch,
                Box::new(Reply::Terms(super::front::terms::TermsReply::CentralBound)),
            ));
        }
    }
}

fn post_terms_required(mailbox: &Mailbox, epoch: u64) {
    if let Ok(mut messages) = mailbox.0.lock() {
        let terms = super::front::terms::TermsReply::CentralStale;
        messages.push(Reply::Remote(epoch, Box::new(Reply::Terms(terms))));
    }
}

/// Why an admission failed: what the gateway said (`docs/protocol.md`
/// §"Refusals"), or as far as the status alone says, where a bare `403` is a
/// gateway that takes no Central account.
fn refusal(lang: Lang, turned: baylee_account::Turned) -> String {
    if let Some(said) = baylee_protocol::refusal::Refusal::read(&turned.said) {
        return baylee_client_core::refusal::say(&said, lang);
    }
    match turned.error {
        Error::UpdateRequired => update_required(UPDATES_ITSELF).text(lang),
        Error::Unavailable | Error::Busy => Phrase::CentralAdmissionUnavailable.text(lang),
        _ => Phrase::CentralAdmissionRefused.text(lang),
    }
    .to_string()
}

/// A session that a later token could not carry on has really gone: this is what
/// the player reads, and it ends the session here.
fn session_gone(lang: Lang, turned: &baylee_account::Turned) -> Reply {
    let said = baylee_protocol::refusal::Refusal::read(&turned.said).map_or_else(
        || Phrase::RefusalSessionEnded.text(lang).to_string(),
        |said| baylee_client_core::refusal::say(&said, lang),
    );
    Reply::ClosedSaying(said)
}

/// Seconds to the next renewal when a gateway named none: soon, and harmless.
const RENEW_SOON: u64 = 30;

/// Carries the gateway's session on with a fresh gateway token, quietly: on a
/// timer, and when the bearer was lost. Central stays out of every request
/// between these. A gateway that no longer holds the session, as after its
/// restart, is signed in to again, and a failure here ends nothing: a signed
/// `401` says when a session has really gone.
pub(super) fn refresh_gateway(state: &LobbyState, mailbox: &Mailbox) {
    let Some(handle) = state.central.as_ref().and_then(|s| s.handle.clone()) else {
        return;
    };
    let gateway = state.gateway.clone();
    let epoch = state.gateway_epoch;
    let target = mailbox.clone();
    let lang = state.lobby.lang();
    let _ = handle.send.try_send(job(async move |account| {
        match account.refresh_gateway(gateway.clone()).await {
            Ok(mut fresh) => {
                let stale = fresh.terms_stale;
                let renewed = LobbyEvent::BearerRenewed {
                    token: std::mem::take(&mut fresh.token),
                    renew_in: fresh.renew_in.unwrap_or(RENEW_SOON),
                };
                if let Ok(mut messages) = target.0.lock() {
                    messages.push(Reply::Remote(epoch, Box::new(Reply::Event(renewed))));
                    if let Some(stale) = stale {
                        let terms = super::front::terms::TermsReply::Stale(stale);
                        messages.push(Reply::Remote(epoch, Box::new(Reply::Terms(terms))));
                    }
                }
            }
            Err(Error::Rejected) => match account.admit_saying(gateway).await {
                // Central or the gateway said no: only a failure to ask leaves
                // the session standing.
                Err(turned)
                    if !matches!(
                        turned.error,
                        Error::Unavailable | Error::Busy | Error::TermsRequired
                    ) =>
                {
                    if let Ok(mut messages) = target.0.lock() {
                        let gone = Box::new(session_gone(lang, &turned));
                        messages.push(Reply::Remote(epoch, gone));
                    }
                }
                admission => admission_answered(admission, lang, epoch, &target),
            },
            // Central put new terms in force: it gives out no token until they
            // are accepted, and the session must not just run out on the player.
            Err(Error::TermsRequired) => post_terms_required(&target, epoch),
            Err(_) => {}
        }
    }));
}

/// The chosen gateway did not admit the account: its refusal stands over the
/// account's list, and the gateway keeps its address for [`guest_here`].
pub(super) fn turned_away(state: &mut LobbyState) {
    if let Some(central) = &mut state.central {
        central.turned_away = true;
    }
    back_to_list(state);
}

/// Whether the gateway that just turned this account away offers its own
/// guest door: it said it takes guests and no Central sign-in, so no
/// admission will ever enter it. A gateway that takes Central's accounts
/// offers none here, because a refusal from it may be a ban.
pub(super) fn guest_door_open(state: &LobbyState) -> bool {
    state
        .central
        .as_ref()
        .is_some_and(|c| c.turned_away && c.no_central_here && !c.admitting)
        && state.lobby.guests_enabled()
        && state.lobby.token().is_none()
}

/// The player pressed that door: the gateway is chosen again, as any gateway
/// is, with the doors it named, and the guest comes in as on any gateway,
/// through its own guest face and terms sheet. Central stays signed in.
/// Nothing when no such door stands.
pub(super) fn guest_here(state: &mut LobbyState) {
    if !guest_door_open(state) {
        return;
    }
    let registration = state.lobby.registration();
    let row = state
        .displayed_gateways()
        .iter()
        .position(|gateway| *gateway == state.gateway);
    if row.is_some_and(|row| state.select_gateway(row)) {
        state.lobby.set_registration(registration);
        state.lobby.set_guests_enabled(true);
    }
}

pub(super) fn sync_gateways(
    mut state: bevy::prelude::ResMut<LobbyState>,
    mut prefs: bevy::prelude::ResMut<crate::prefs::Prefs>,
) {
    if state
        .central_handle()
        .is_some_and(|handle| !handle.active.load(Ordering::Acquire))
    {
        logout(&mut state, &mut prefs);
        return;
    }
    let Some(central) = &state.central else {
        return;
    };
    let Some(handle) = &central.handle else {
        return;
    };
    // Central refuses writes until its own terms are accepted.
    if central.sync_failed || central.terms_pending {
        return;
    }
    if prefs.central_save_failed {
        if let Some(central) = &mut state.central {
            central.sync_failed = true;
        }
        let message = sync_message(state.lobby.lang());
        state.lobby.say(message);
        return;
    }
    if let Some(pending) = &central.saving {
        let result = pending
            .result
            .lock()
            .ok()
            .and_then(|mut result| result.take());
        if let Some(result) = result {
            let Some(central) = &mut state.central else {
                return;
            };
            let pending = central.saving.take();
            if result.is_err() {
                central.sync_failed = true;
                let message = sync_message(state.lobby.lang());
                state.lobby.say(message);
            } else if let Some(pending) = pending {
                central.saved_gateways = pending.gateways;
            }
        }
        return;
    }
    let gateways = gateway_list::filed(&state.gateways);
    if central.saved_gateways == gateways {
        return;
    }
    let result = Arc::new(Mutex::new(None));
    let done = result.clone();
    if handle.save(None, Some(gateways.clone()), move |reply| {
        if let Ok(mut value) = done.lock() {
            *value = Some(reply);
        }
    }) && let Some(central) = &mut state.central
    {
        central.saving = Some(PendingSave { gateways, result });
    }
}

fn message(lang: Lang) -> &'static str {
    Phrase::CentralSignInFailed.text(lang)
}

fn sync_message(lang: Lang) -> &'static str {
    Phrase::CentralSyncFailed.text(lang)
}

/// Whether Central's own terms wait for the signed-in account, before any
/// gateway: their sheet stands until they are accepted or put off.
pub(super) fn terms_pending(state: &LobbyState) -> bool {
    state
        .central
        .as_ref()
        .is_some_and(|central| central.terms_pending)
}

/// Central refused a signed-in account operation until its current terms are accepted.
pub(super) fn require_terms(state: &mut LobbyState) {
    if let Some(central) = &mut state.central
        && central.handle.is_some()
    {
        central.admitting = false;
        central.terms_pending = true;
    }
}

/// Central's own terms accepted (and a move that waited for them done):
/// nothing waits any more, and the account's list syncs again.
pub(super) fn terms_accepted(state: &mut LobbyState) {
    if let Some(central) = &mut state.central {
        central.terms_pending = false;
    }
}

/// Terms accepted at Central, its own or a gateway's: the chosen gateway is
/// signed in to afresh, which finds them accepted. Nothing to enter when no
/// gateway is chosen yet.
pub(super) fn readmit(state: &mut LobbyState, mailbox: &Mailbox) {
    if state.gateway_selected {
        admit(state, mailbox);
    }
}

/// A gateway account's move, held for Central's terms, failed once they
/// were accepted: signed out of Central as a failed sign-in is, and said
/// so. Signing in again resumes the move.
pub(super) fn migration_failed(state: &mut LobbyState, prefs: &mut crate::prefs::Prefs) {
    logout(state, prefs);
    state
        .lobby
        .apply(LobbyEvent::Failed(message(state.lobby.lang()).into()));
}

/// No gateway entered, signed in at Central: the account's list stands, with
/// the caret in it.
pub(super) fn back_to_list(state: &mut LobbyState) {
    state.hub = super::Hub::Gateways;
    state.gateway_selected = false;
    state.lobby.set_gateway_ready(false);
}

/// What follows the end of a gateway's session (`clicks::to_the_gateways`)
/// for a player still signed in at Central: the Play tab's list again, under
/// the account's own name. An admission still under way is dropped with it.
pub(super) fn back_from_a_session(state: &mut LobbyState) {
    state.gateway_epoch = state.gateway_epoch.wrapping_add(1);
    if let Some(central) = &mut state.central {
        central.admitting = false;
    }
    state.left_central = LeftCentral::No;
    state.hub = super::Hub::Gateways;
    back_to_list(state);
    state.lobby.set_registration(Registration::Off);
    state.lobby.set_guests_enabled(false);
    if let Some(handle) = state
        .central
        .as_ref()
        .and_then(|c| c.profile_handle.clone())
        .or_else(|| {
            let u = state.lobby.field(Field::Username).trim();
            (!u.is_empty()).then(|| u.to_string())
        })
    {
        state.lobby.set_me(baylee_client_core::lobby::strips::Me {
            handle,
            guest: false,
        });
    }
    let visible = state.visible_gateway_indices();
    state.gateway_cursor = visible.first().copied();
}

pub(super) fn logout(state: &mut LobbyState, prefs: &mut crate::prefs::Prefs) {
    crate::buildui::draft::Drafts::bind_private_owner(state);
    let builder = state.lobby.builder();
    if state.has_central_account() && builder.dirty() && !state.lobby.scoped_builder() {
        let draft = builder.draft();
        if !draft.is_empty() {
            let visit = state.lobby.builder().visit();
            state.drafts.keep_visit(visit, &draft);
        }
    }
    state.gateway_epoch = state.gateway_epoch.wrapping_add(1);
    let lang = state.lobby.lang();
    state.lobby = Lobby::new();
    state.lobby.set_lang(lang);
    state.offline = None;
    state.local_decks = None;
    state.decks.filing = super::decks::organizer::Filing::default();
    prefs.detach_central();
    close(state);
}

/// Central signed in with `gateways` as the account's list, as a restore
/// leaves it, for tests of what follows a sign-in.
#[cfg(test)]
pub(crate) fn restored_for_test(state: &mut LobbyState, gateways: Vec<String>) {
    if state.central.is_none() {
        enable(state);
    }
    let (send, _receive) = mpsc::sync_channel::<Job>(4);
    let restored = Restored {
        handle: Handle::from_sender(send),
        gateways,
        preferences: Preferences::default(),
        terms_pending: false,
        profile_handle: None,
    };
    receive(
        state,
        &mut crate::prefs::Prefs::default(),
        &Mailbox::default(),
        Ok(Box::new(restored)),
    );
}

/// Signed in as [`restored_for_test`] leaves it, with the questions to the
/// account worker for the test to hold.
#[cfg(test)]
pub(crate) fn queued_for_test(state: &mut LobbyState) -> mpsc::Receiver<Job> {
    restored_for_test(state, Vec::new());
    let (handle, jobs) = Handle::queued_for_test();
    state.central.as_mut().expect("signed in").handle = Some(handle);
    jobs
}

/// Dev-control helper to inspect the post-sign-in Central Lobby & Gateway Hub
/// without requiring live Central credentials.
#[cfg(feature = "dev-control")]
pub(crate) fn demo_central_lobby(state: &mut LobbyState) {
    use baylee_client_core::lobby::gateway_info::{GatewayInfo, Probe};
    if state.central.is_none() {
        enable(state);
    }
    let urls = vec![
        "http://127.0.0.1:28766".to_string(),
        "https://sanctuary.baylee.app".to_string(),
        "https://legacy.community.example".to_string(),
    ];
    state.probes.insert(
        "http://127.0.0.1:28766".into(),
        Probe::Known(GatewayInfo {
            name: Some("Local Dev Gateway".into()),
            version: "0.1.0-beta.9c".into(),
            protocol_version: baylee_protocol::PROTOCOL_VERSION,
            view_version: baylee_view::VIEW_VERSION,
            games_running: Some(0),
            rooms_waiting: Some(1),
            players_online: Some(3),
            ..GatewayInfo::default()
        }),
    );
    state.probes.insert(
        "https://sanctuary.baylee.app".into(),
        Probe::Known(GatewayInfo {
            name: Some("Baylee Sanctuary".into()),
            version: "0.1.0-beta.9c".into(),
            protocol_version: baylee_protocol::PROTOCOL_VERSION,
            view_version: baylee_view::VIEW_VERSION,
            games_running: Some(5),
            rooms_waiting: Some(3),
            players_online: Some(14),
            ..GatewayInfo::default()
        }),
    );
    state.probes.insert(
        "https://legacy.community.example".into(),
        Probe::Known(GatewayInfo {
            name: Some("Old Guard Arena".into()),
            version: "0.1.0-beta.3b".into(),
            protocol_version: baylee_protocol::PROTOCOL_VERSION.saturating_sub(1),
            view_version: baylee_view::VIEW_VERSION.saturating_sub(1),
            games_running: Some(2),
            rooms_waiting: Some(1),
            players_online: Some(4),
            ..GatewayInfo::default()
        }),
    );
    let (send, _receive) = mpsc::sync_channel::<Job>(4);
    let restored = Restored {
        handle: Handle::from_sender(send),
        gateways: urls,
        preferences: Preferences::default(),
        terms_pending: false,
        profile_handle: Some("Robin#0007".to_string()),
    };
    receive(
        state,
        &mut crate::prefs::Prefs::default(),
        &Mailbox::default(),
        Ok(Box::new(restored)),
    );
}

#[cfg(test)]
mod older_documents;
#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::lobby::{LobbyRequest, gateway_info::Probe};

    #[test]
    fn the_push_socket_backs_off_while_it_fails_and_starts_over_once_it_stood() {
        use std::time::{Duration, Instant};
        let t = Instant::now();
        let mut redial = Redial::default();
        let waits: Vec<Duration> = (0..8).map(|_| redial.next_dial(t) - t).collect();
        assert_eq!(waits[0], REDIAL_FIRST);
        assert_eq!(waits[1], REDIAL_FIRST * 2);
        assert!(waits.windows(2).all(|w| w[0] <= w[1]));
        assert_eq!(waits[7], REDIAL_MAX, "capped, never every 2 s for ever");
        // Live, said ready, closed a second later: still backed off.
        redial.live(t);
        let closed = t + Duration::from_secs(1);
        assert_eq!(redial.next_dial(closed) - closed, REDIAL_MAX);
        // A socket that stood starts the redials over; only its first
        // saying it is live counts.
        redial.live(t);
        redial.live(t + REDIAL_SETTLED);
        let closed = t + REDIAL_SETTLED;
        assert_eq!(redial.next_dial(closed) - closed, REDIAL_FIRST);
        assert_eq!(redial.next_dial(closed) - closed, REDIAL_FIRST * 2);
    }

    #[test]
    fn central_account_deletion_never_sends_a_password_to_the_gateway() {
        let sink = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        sink.set_nonblocking(true).unwrap();
        let mut state = LobbyState::from_settings(crate::settings::ClientSettings::default());
        enable(&mut state);
        state.gateway = format!("http://{}", sink.local_addr().unwrap());
        let mailbox = Mailbox::default();
        http::dispatch(
            &mut state,
            &mailbox,
            Some(LobbyRequest::DeleteAccount {
                password: Some("synthetic central-only password".into()),
            }),
        );
        assert!(
            matches!(sink.accept(), Err(error) if error.kind() == std::io::ErrorKind::WouldBlock)
        );
        assert!(mailbox.0.lock().unwrap().is_empty());
        assert!(state.central_pending());
        assert!(state.lobby.status().contains("Central verification"));
    }

    #[test]
    fn central_login_hides_and_never_probes_device_gateways_before_restore() {
        let mut state = LobbyState::from_settings(crate::settings::ClientSettings::default());
        state.gateways = vec!["https://private-device-gateway.invalid".into()];
        enable(&mut state);
        assert!(state.central_pending());
        assert_eq!(state.gateways, Vec::<String>::new());
        assert_eq!(state.unasked_gateways(), Vec::<String>::new());
        assert!(!state.select_gateway(0));
        state.leave_gateway();
        assert!(
            state.lobby.gateway_chosen(),
            "back must not bypass central authentication"
        );
        state.lobby.set_field(Field::Username, "synthetic");
        state.lobby.set_field(Field::Password, "synthetic password");
        assert!(matches!(
            state.lobby.submit(),
            Some(LobbyRequest::LogIn { .. })
        ));
    }

    #[test]
    fn restored_gateways_replace_local_defaults_and_signout_closes_account_access() {
        let mut state = LobbyState::from_settings(crate::settings::ClientSettings::default());
        let device = state.gateways.clone();
        enable(&mut state);
        let source = "http://127.0.0.1:28766".to_string();
        // No real HTTP work: this synthetic public probe has already completed.
        state.probes.insert(source.clone(), Probe::Older);
        let (send, _receive) = mpsc::sync_channel::<Job>(4);
        let mut prefs = crate::prefs::Prefs::default();
        let restored = Restored {
            handle: Handle::from_sender(send),
            gateways: vec![source.clone()],
            preferences: Preferences::default(),
            terms_pending: false,
            profile_handle: None,
        };
        receive(
            &mut state,
            &mut prefs,
            &Mailbox::default(),
            Ok(Box::new(restored)),
        );
        assert!(state.central_ready());
        assert!(!state.lobby.gateway_chosen());
        assert_eq!(state.gateways, vec![source]);
        let previous = state.gateway_epoch;
        state.decks.filing.editing = Some("private".into());
        logout(&mut state, &mut prefs);
        assert!(state.decks.filing.editing.is_none());
        assert!(
            state.central.is_none(),
            "Central is off once its session ends"
        );
        assert!(!state.lobby.gateway_chosen());
        assert!(
            state.gateway_epoch > previous,
            "late gateway replies must be invalidated"
        );
        assert_eq!(
            state.gateways, device,
            "the device's own gateways, not the account's"
        );
    }

    #[test]
    fn a_central_sign_in_a_gateway_asked_for_enters_that_gateway() {
        let mut state = LobbyState::from_settings(crate::settings::ClientSettings::default());
        // An address no request can be built from, as the lobby's headless
        // tests use: entering the gateway asks its `/auth/config`.
        state.gateway.clear();
        state.gateway_selected = true;
        bound(&mut state);
        assert!(state.central_bound());
        let (send, jobs) = mpsc::sync_channel::<Job>(4);
        let mut prefs = crate::prefs::Prefs::default();
        let other = "http://127.0.0.1:28766".to_string();
        state.probes.insert(other.clone(), Probe::Older);
        let restored = Restored {
            handle: Handle::from_sender(send),
            gateways: vec![other.clone()],
            preferences: Preferences::default(),
            terms_pending: false,
            profile_handle: None,
        };
        receive(
            &mut state,
            &mut prefs,
            &Mailbox::default(),
            Ok(Box::new(restored)),
        );
        assert!(state.central_ready());
        assert!(state.lobby.gateway_chosen(), "the gateway is entered");
        assert_eq!(state.gateway, "");
        assert_eq!(state.gateways, vec![other, String::new()]);
        assert!(jobs.try_recv().is_ok(), "and admitted to");
    }

    /// Central's own terms wait for the account (the owner's sign-in,
    /// 22.10.2026): the gateway is chosen but not entered, the account's
    /// list is not written while Central refuses writes, and accepting the
    /// terms enters the gateway.
    #[test]
    fn central_terms_that_wait_come_before_the_gateway() {
        use bevy::ecs::system::RunSystemOnce as _;
        let mut state = LobbyState::from_settings(crate::settings::ClientSettings::default());
        state.gateway.clear();
        state.gateway_selected = true;
        bound(&mut state);
        let (send, jobs) = mpsc::sync_channel::<Job>(4);
        let restored = Restored {
            handle: Handle::from_sender(send),
            gateways: Vec::new(),
            preferences: Preferences::default(),
            terms_pending: true,
            profile_handle: None,
        };
        let mailbox = Mailbox::default();
        let mut prefs = crate::prefs::Prefs::default();
        receive(&mut state, &mut prefs, &mailbox, Ok(Box::new(restored)));
        assert!(state.lobby.gateway_chosen(), "the gateway is chosen");
        assert!(terms_pending(&state));
        assert!(jobs.try_recv().is_err(), "but not entered");
        assert_ne!(
            state.central.as_ref().unwrap().saved_gateways,
            state.gateways,
            "the gateway joined the account's list"
        );
        let mut world = bevy::prelude::World::new();
        world.insert_resource(state);
        world.insert_resource(prefs);
        world.run_system_once(sync_gateways).unwrap();
        assert!(jobs.try_recv().is_err(), "which is not written yet");
        let mut state = world.resource_mut::<LobbyState>();
        terms_accepted(&mut state);
        assert!(!terms_pending(&state));
        readmit(&mut state, &mailbox);
        assert!(jobs.try_recv().is_ok(), "accepted, the gateway is entered");

        state.lobby.apply(LobbyEvent::LoggedIn {
            token: "test-session".to_owned(),
            username: Some("Test".to_owned()),
        });
        require_terms(&mut state);
        world.insert_resource(mailbox);
        world.init_resource::<crate::lobby::Scrolled>();
        world
            .run_system_once(crate::lobby::front::terms::follow_the_session)
            .unwrap();
        let state = world.resource::<LobbyState>();
        assert!(
            state.lobby.token().is_some(),
            "the gateway bearer is still valid"
        );
        assert_eq!(
            state.terms_subject,
            crate::lobby::front::terms::Subject::Central
        );
        assert!(state.terms.up());
        assert!(
            jobs.try_recv().is_ok(),
            "the current Central terms are fetched"
        );
    }

    /// An account's list from before the live gateway's move (or sealed by
    /// the website, which names its first address) shows the live gateway
    /// by today's address, and is not written back in the new spelling: an
    /// installed client on another device reads the list it always read.
    #[test]
    #[ignore = "the client still pins the old address; runs from the flip on (#402)"]
    fn the_account_s_list_shows_the_live_gateway_by_today_s_address() {
        use bevy::ecs::system::RunSystemOnce as _;
        let mut state = LobbyState::from_settings(crate::settings::ClientSettings::default());
        enable(&mut state);
        let other = "https://other.invalid".to_string();
        // Probed already: the test asks no gateway anything, the live one least.
        for url in [gateway_list::PINNED.to_string(), other.clone()] {
            state.probes.insert(url, Probe::Asking);
        }
        let (send, jobs) = mpsc::sync_channel::<Job>(4);
        let restored = Restored {
            handle: Handle::from_sender(send),
            gateways: vec![gateway_list::KEYED.into(), other.clone()],
            preferences: Preferences::default(),
            terms_pending: false,
            profile_handle: None,
        };
        let mailbox = Mailbox::default();
        let mut prefs = crate::prefs::Prefs::default();
        receive(&mut state, &mut prefs, &mailbox, Ok(Box::new(restored)));
        assert_eq!(
            state.gateways,
            vec![gateway_list::PINNED.to_string(), other]
        );
        assert!(mailbox.0.lock().unwrap().is_empty(), "nothing was probed");
        let mut world = bevy::prelude::World::new();
        world.insert_resource(state);
        world.insert_resource(prefs);
        world.run_system_once(sync_gateways).unwrap();
        assert!(jobs.try_recv().is_err(), "the list is not rewritten");
    }

    /// `426`, at Central or at a gateway: too old is said as too old, at both
    /// doors, and in the player's language. Nothing else reads that way.
    #[test]
    fn a_client_too_old_is_told_to_update_at_sign_in_and_at_admission() {
        for lang in [Lang::En, Lang::De] {
            let update = Phrase::RefusalUpdateRequired.text(lang);
            assert_eq!(sign_in_refusal(lang, Error::UpdateRequired), update);
            assert_eq!(refusal(lang, Error::UpdateRequired.into()), update);
            for other in [Error::Rejected, Error::Unavailable, Error::Busy] {
                assert_ne!(sign_in_refusal(lang, other), update);
                assert_ne!(refusal(lang, other.into()), update);
            }
        }
    }

    /// A gateway that says why is heard: a ban reads as a ban, and not as a
    /// door to try again. A body that is no refusal falls to the status.
    #[test]
    fn an_admission_turned_away_says_what_the_gateway_said() {
        let turned = |said: &[u8]| baylee_account::Turned {
            error: Error::TermsRequired,
            said: said.to_vec(),
        };
        let banned = turned(br#"{"error":"x","refusal":{"code":"banned"}}"#);
        assert_eq!(
            refusal(Lang::En, banned),
            Phrase::RefusalBanned.text(Lang::En)
        );
        assert_eq!(
            refusal(Lang::En, turned(b"not a refusal")),
            Phrase::CentralAdmissionRefused.text(Lang::En)
        );
    }

    /// An admission that cannot even be asked for (the account worker's
    /// queue is full, or the worker is gone) is said to the player. Nothing
    /// is sent to the gateway in its place: no guest is made there, and no
    /// terms are accepted, because the player was asked neither.
    #[test]
    fn an_admission_that_cannot_be_asked_for_asks_the_gateway_nothing() {
        let sink = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        sink.set_nonblocking(true).unwrap();
        let mut state = LobbyState::from_settings(crate::settings::ClientSettings::default());
        restored_for_test(&mut state, Vec::new());
        state.central.as_mut().unwrap().handle = Some(Handle::unavailable_for_test());
        state.gateway = format!("http://{}", sink.local_addr().unwrap());
        state.guests.insert(
            state.gateway.clone(),
            baylee_client_core::lobby::KeptGuest {
                token: "synthetic-guest-token".into(),
                handle: "Casper#0007".into(),
            },
        );
        let mailbox = Mailbox::default();
        admit(&mut state, &mailbox);
        std::thread::sleep(std::time::Duration::from_millis(300));
        assert!(
            matches!(sink.accept(), Err(error) if error.kind() == std::io::ErrorKind::WouldBlock),
            "the gateway was asked something"
        );
        let replies = std::mem::take(&mut *mailbox.0.lock().unwrap());
        assert!(matches!(
            replies.as_slice(),
            [Reply::Remote(_, event)] if matches!(**event, Reply::Event(LobbyEvent::Failed(_)))
        ));
    }

    /// Every way an admission fails, a Central outage, a refused ticket and
    /// a ban among them, is one sentence to the player and nothing more.
    #[test]
    fn a_refused_admission_is_said_and_nothing_follows_it() {
        for error in [
            Error::Rejected,
            Error::Unavailable,
            Error::Conflict,
            Error::Busy,
        ] {
            let mailbox = Mailbox::default();
            admission_answered(Err(error.into()), Lang::En, 7, &mailbox);
            let replies = std::mem::take(&mut *mailbox.0.lock().unwrap());
            assert!(
                matches!(
                    replies.as_slice(),
                    [Reply::Remote(7, event)]
                        if matches!(**event, Reply::Event(LobbyEvent::Failed(_)))
                ),
                "{error}"
            );
        }
    }

    #[test]
    fn a_central_terms_refusal_during_admission_reopens_the_account_sheet() {
        let mailbox = Mailbox::default();
        admission_answered(Err(Error::TermsRequired.into()), Lang::En, 7, &mailbox);
        let replies = std::mem::take(&mut *mailbox.0.lock().unwrap());
        assert!(matches!(
            replies.as_slice(),
            [Reply::Remote(7, reply)]
                if matches!(**reply, Reply::Terms(super::super::front::terms::TermsReply::CentralStale))
        ));
    }

    #[test]
    fn central_turned_on_without_a_gateway_has_no_way_back() {
        let mut state = LobbyState::from_settings(crate::settings::ClientSettings::default());
        enable(&mut state);
        assert!(!state.central_bound());
        leave(&mut state);
        assert!(state.central_pending());
    }

    /// The open betas' defaults at Central's door
    /// (`Preferences::adopt_defaults`). An account's document from before
    /// them takes the round when it is restored, and a save is queued at
    /// once; the document that save carries has the mark and every key this
    /// client does not know; and restoring *that* queues nothing and leaves
    /// the stops as the player set them. Central keeps the document as a
    /// `serde_json::Value` on both sides, which is what is read and written
    /// here.
    #[test]
    fn a_restored_account_takes_the_defaults_once_and_central_is_told() {
        use baylee_client_core::automation::{PhaseOrders, RailPreset, RailRow, RailSide};
        use baylee_client_core::prefs::DEFAULTS_EPOCH;
        use bevy::prelude::{App, Time, Update};
        // As the restore reads the document and as a save submits it.
        let read = |held: &serde_json::Value| Preferences::from_account(held.clone());
        let submitted = |prefs: &crate::prefs::Prefs| {
            serde_json::from_str::<serde_json::Value>(&prefs.all().to_json()).expect("an object")
        };
        let sign_in = |held: &serde_json::Value| {
            let mut state = LobbyState::from_settings(crate::settings::ClientSettings::default());
            enable(&mut state);
            let (send, jobs) = mpsc::sync_channel::<Job>(4);
            let mut app = App::new();
            app.insert_resource(crate::prefs::Prefs::default())
                .init_resource::<Time>()
                .add_systems(Update, crate::prefs::sync);
            let restored = Restored {
                handle: Handle::from_sender(send),
                gateways: Vec::new(),
                preferences: read(held),
                terms_pending: false,
                profile_handle: None,
            };
            receive(
                &mut state,
                &mut app.world_mut().resource_mut::<crate::prefs::Prefs>(),
                &Mailbox::default(),
                Ok(Box::new(restored)),
            );
            app.update();
            (app, jobs)
        };

        // An account from before the open betas: its own rail, a newer
        // client's key, and no mark.
        let mut before = Preferences::default();
        before.orders.set_to(RailPreset::EveryStep);
        let mut held =
            serde_json::from_str::<serde_json::Value>(&before.to_json()).expect("an object");
        let document = held.as_object_mut().expect("an object");
        assert!(document.remove("defaults_epoch").is_some());
        document.insert("watchlist".to_string(), serde_json::json!(["a"]));

        let (app, jobs) = sign_in(&held);
        let prefs = app.world().resource::<crate::prefs::Prefs>();
        assert_eq!(prefs.orders(), &PhaseOrders::default());
        assert!(
            jobs.try_recv().is_ok(),
            "Central was not told the round is taken"
        );
        let held = submitted(prefs);
        assert_eq!(held["defaults_epoch"], DEFAULTS_EPOCH);
        assert_eq!(held["watchlist"], serde_json::json!(["a"]));

        // The player sets a stop of their own, and their next device signs in.
        let mut theirs = read(&held);
        theirs.orders.toggle(RailSide::Mine, RailRow::Upkeep);
        let held = serde_json::from_str::<serde_json::Value>(&theirs.to_json()).expect("an object");
        let (app, jobs) = sign_in(&held);
        let prefs = app.world().resource::<crate::prefs::Prefs>();
        assert_eq!(prefs.all(), &theirs);
        assert!(
            jobs.try_recv().is_err(),
            "a second device wrote over the player's rail"
        );
    }

    /// One frame as the socket reader reads it.
    fn frame(text: &str) -> CentralWsPush {
        serde_json::from_str(text).expect("a frame the reader takes")
    }

    const TABLE: &str = r#"{"origin":"https://gateway.example","game":"01937d4e-7b1c-7000-8000-000000000001","name":"Friday \"draft\"","seats":4,"taken":2}"#;

    fn table_frame(tag: &str, table: &str) -> CentralWsPush {
        frame(&format!(
            r#"{{"event":"table","tag":"{tag}","table":{table}}}"#
        ))
    }

    #[test]
    fn only_a_ready_that_says_tables_lets_a_table_be_sent() {
        let mut seen = Seen::default();
        // an older Central's ready, and every other shape of the field
        for ready in [
            r#"{"event":"ready"}"#,
            r#"{"event":"ready","tables":false}"#,
            r#"{"event":"ready","tables":"true"}"#,
            r#"{"event":"ready","tables":1}"#,
            r#"{"event":"ready","tables":{"v":2}}"#,
        ] {
            take_frame(&mut seen, frame(ready));
            assert!(!seen.takes_tables, "{ready}");
        }
        take_frame(&mut seen, frame(r#"{"event":"ready","tables":true}"#));
        assert!(seen.takes_tables);
        // and the next socket's ready says it anew
        take_frame(&mut seen, frame(r#"{"event":"ready"}"#));
        assert!(!seen.takes_tables);
    }

    #[test]
    fn a_friend_s_table_is_kept_from_before_its_presence_until_it_is_cleared_or_unlisted() {
        let mut seen = Seen::default();
        // the table comes first, then the frame that lists the friend
        take_frame(&mut seen, table_frame("002a", TABLE));
        take_frame(
            &mut seen,
            frame(r#"{"event":"presence","online":["002a","1000"],"states":"to","me":"online"}"#),
        );
        let held = seen.tables.get("002a").expect("kept");
        assert_eq!((held.name.as_str(), held.taken), ("Friday \"draft\"", 2));
        assert_eq!(
            seen.friends.get("002a").and_then(|shown| shown.activity),
            Some(presence::Activity::Table)
        );
        // a seat taken: the table alone changes
        take_frame(
            &mut seen,
            table_frame("002a", &TABLE.replace("\"taken\":2", "\"taken\":3")),
        );
        assert_eq!(seen.tables.get("002a").map(|table| table.taken), Some(3));
        // a clearing frame, a table out of bounds, one that does not decode
        for clearing in [
            frame(r#"{"event":"table","tag":"002a"}"#),
            table_frame("002a", &TABLE.replace("https://", "http://")),
            table_frame("002a", &TABLE.replace("Friday", "Fri\\nday")),
            table_frame("002a", &TABLE.replace("\"seats\":4", "\"seats\":400")),
            table_frame("002a", "null"),
        ] {
            take_frame(&mut seen, table_frame("002a", TABLE));
            take_frame(&mut seen, clearing);
            assert!(seen.tables.is_empty());
        }
        // a frame whose tag is no tag changes nothing
        take_frame(&mut seen, table_frame("002a", TABLE));
        for tag in ["", "2a", "002A", "0000002a", "../x"] {
            take_frame(
                &mut seen,
                frame(&format!(r#"{{"event":"table","tag":"{tag}"}}"#)),
            );
            take_frame(&mut seen, table_frame(tag, TABLE));
        }
        assert_eq!(seen.tables.keys().collect::<Vec<_>>(), ["002a"]);
        // a presence that no longer lists the friend forgets its table
        take_frame(
            &mut seen,
            frame(r#"{"event":"presence","online":["1000"],"states":"o","me":"online"}"#),
        );
        assert!(seen.tables.is_empty());
        // and a frame of no kind it knows changes nothing
        take_frame(&mut seen, table_frame("1000", TABLE));
        let before = seen.clone();
        take_frame(&mut seen, frame(r#"{"event":"pictures","tag":"1000"}"#));
        assert_eq!(seen, before);
    }

    #[test]
    fn tags_central_never_lists_cannot_grow_the_tables_past_a_friend_list() {
        let mut seen = Seen::default();
        for index in 0..=MAX_TABLES {
            take_frame(
                &mut seen,
                table_frame(&format!("{:x}", 0x1000 + index), TABLE),
            );
        }
        assert_eq!(seen.tables.len(), MAX_TABLES);
        // one held already is still changed, and one cleared makes room
        take_frame(
            &mut seen,
            table_frame("1000", &TABLE.replace("\"taken\":2", "\"taken\":4")),
        );
        assert_eq!(seen.tables.get("1000").map(|table| table.taken), Some(4));
        take_frame(&mut seen, frame(r#"{"event":"table","tag":"1000"}"#));
        take_frame(&mut seen, table_frame("ffff", TABLE));
        assert!(seen.tables.contains_key("ffff"));
    }
}
