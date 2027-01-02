//! Friends, presence and end-to-end encrypted chat (beta.8,
//! `docs/protocol/social.md` §"Friends and chat").
//!
//! The gateway carries sealed messages it cannot open: it checks shapes,
//! sizes, membership and that a send wraps the message key for exactly the
//! recipients' current devices, stores the ciphertext until each device has
//! it, and pushes what changed. It never logs a frame, ticket, ciphertext,
//! key, tag or handle: a log line here carries counts and refusal kinds.
//!
//! - [`socket`]: `/social/ws`, one socket per device.
//! - [`route`]: `Up::Send` and `Up::Ack`.
//! - [`members`]: who a conversation's members are, from the database and
//!   from lobby memory.
//! - [`presence`]: what friends are shown, and the table memberships,
//!   published from lobby memory.
//! - [`invites`]: table invites, in memory.
//! - [`routes`]: the HTTP routes under `/social/…`.
//! - [`report`]: `POST /social/reports`.
//! - [`sweep`]: the expiry sweep.

pub(crate) mod devices;
pub(crate) mod follow;
pub(crate) mod invites;
pub(crate) mod members;
pub(crate) mod presence;
pub(crate) mod report;
pub(crate) mod route;
pub(crate) mod routes;
pub(crate) mod socket;
pub(crate) mod sweep;

use crate::Shared;
use crate::auth::RateLimiter;
use crate::seatrate::Allowance;
use baylee_db::social::Who;
use baylee_protocol::social::{self as wire, Activity, Down, Person, SocialInfo, Status};
use parking_lot::Mutex;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use tokio::sync::mpsc;
use uuid::Uuid;

/// What a socket's writer is handed.
#[derive(Debug)]
pub(crate) enum Out {
    /// A frame to send as it is.
    Frame(Arc<Down>),
    /// A delivery, which the socket sends only while its window has room.
    Deliver {
        /// The slot.
        seq: i64,
        /// The `Down::Msg`.
        frame: Box<Down>,
    },
    /// Close the socket with this code and reason.
    Close(u16, &'static str),
}

/// How many frames wait for one socket's writer before the socket is taken
/// for stuck and dropped.
const OUT_QUEUE: usize = 1024;

/// One open social socket.
struct Conn {
    /// Tells this socket from a later one for the same device.
    id: u64,
    tx: mpsc::Sender<Out>,
}

/// An account with at least one social socket open.
struct Online {
    me: Person,
    status: Status,
    activity: Option<Activity>,
    /// Central's account preferences have to arrive before either switch
    /// can publish a table. A local account starts with its stored pair.
    sharing: Option<(bool, bool)>,
    /// A client of this account asked for its own game to be offered, so it
    /// also answers who may visit it.
    answers_visits: bool,
    /// The home session that confirmed its ranked seat, until it goes offline.
    ranked_offer: Option<follow::RankedOffer>,
    /// Its friends, by account id, kept current by every change to them.
    friends: BTreeMap<String, Person>,
    devices: BTreeSet<String>,
}

impl Online {
    /// What presence reads of `account`.
    fn view(&self, account: &str) -> presence::OnlineView {
        let (share_table, friend_watch) = self.sharing.unwrap_or_default();
        presence::OnlineView {
            account: account.to_owned(),
            me: self.me.clone(),
            status: self.status,
            activity: self.activity,
            share_table,
            friend_watch,
            friends: self.friends.keys().cloned().collect(),
        }
    }
}

#[derive(Default)]
struct Hub {
    conns: HashMap<String, Conn>,
    online: HashMap<String, Online>,
    next: u64,
}

/// The per-account allowances in memory.
#[derive(Default)]
struct Allowances {
    sends: HashMap<String, Allowance>,
    keys: HashMap<String, Allowance>,
    lookups: HashMap<String, Allowance>,
    /// The lobby's chat, everybody's messages together.
    global: Option<Allowance>,
}

/// How many messages the lobby's chat takes a second, and at once.
const GLOBAL_RATE: u32 = 20;
const GLOBAL_BURST: u32 = 40;

/// How often a request may walk the lobby and everyone online to say
/// presence: any session can ask as fast as it likes.
const PUBLISH_AT_MOST: Duration = Duration::from_millis(200);

/// The gateway's social side: on or off, how long messages are held, the
/// open sockets, presence, invites and allowances. Memory only.
pub(crate) struct Social {
    on: AtomicBool,
    keep_days: u32,
    hub: Mutex<Hub>,
    pub(crate) visits: follow::Requests,
    allowances: Mutex<Allowances>,
    pub(crate) invites: Mutex<invites::Invites>,
    pub(crate) watching: Mutex<BTreeMap<String, BTreeMap<String, usize>>>,
    pub(crate) published: Mutex<presence::Published>,
    /// When a request last said presence.
    asked_to_publish: Mutex<Option<Instant>>,
    /// Friend requests, per account: 20 an hour.
    pub(crate) requests: RateLimiter,
    /// Group and table invites, per account: 30 an hour.
    pub(crate) invite_limiter: RateLimiter,
    /// New groups, per account: 10 a day.
    pub(crate) new_groups: RateLimiter,
    /// Device registrations, per account: 5 a day.
    pub(crate) registrations: RateLimiter,
    /// Message reports, per account: 10 an hour.
    pub(crate) reports: RateLimiter,
    /// Which devices' statements hold.
    pub(crate) statements: devices::Statements,
    /// Recent messages in the public lobby chat (`Conv::Global`), kept in
    /// memory (up to 50) for newly joining sockets.
    global_history: Mutex<std::collections::VecDeque<Down>>,
}

const HOUR: Duration = Duration::from_hours(1);
const DAY: Duration = Duration::from_hours(24);
const GLOBAL_HISTORY_CAP: usize = 50;

impl Social {
    /// On, or as the gateway's settings have it from their reading on
    /// ([`Self::turn`]), and as long as `BAYLEE_SOCIAL_KEEP_DAYS` says.
    ///
    /// # Errors
    ///
    /// A sentence for the operator when that is set to something else than it
    /// may be; the gateway does not start.
    pub(crate) fn from_env(keep_days: Option<&str>) -> Result<Self, String> {
        let keep_days = match keep_days.map(str::trim) {
            None | Some("") => wire::KEEP_DAYS_DEFAULT,
            Some(days) => match days.parse::<u32>() {
                Ok(days) if (wire::KEEP_DAYS_MIN..=wire::KEEP_DAYS_MAX).contains(&days) => days,
                _ => {
                    return Err(format!(
                        "BAYLEE_SOCIAL_KEEP_DAYS: {days:?} is not a whole number from {} to {}",
                        wire::KEEP_DAYS_MIN,
                        wire::KEEP_DAYS_MAX
                    ));
                }
            },
        };
        Ok(Self::new(true, keep_days))
    }

    pub(crate) fn new(on: bool, keep_days: u32) -> Self {
        Self {
            on: AtomicBool::new(on),
            keep_days,
            hub: Mutex::new(Hub::default()),
            visits: follow::Requests::default(),
            allowances: Mutex::new(Allowances::default()),
            invites: Mutex::new(invites::Invites::default()),
            watching: Mutex::new(BTreeMap::new()),
            published: Mutex::new(presence::Published::default()),
            asked_to_publish: Mutex::new(None),
            requests: RateLimiter::new(HOUR, 20),
            invite_limiter: RateLimiter::new(HOUR, 30),
            new_groups: RateLimiter::new(DAY, 10),
            registrations: RateLimiter::new(DAY, 5),
            reports: RateLimiter::new(HOUR, 10),
            statements: devices::Statements::default(),
            global_history: Mutex::new(std::collections::VecDeque::with_capacity(
                GLOBAL_HISTORY_CAP,
            )),
        }
    }

    /// Whether this gateway has chat at all.
    pub(crate) fn on(&self) -> bool {
        self.on.load(Ordering::Relaxed)
    }

    /// Turns chat on or off while the gateway runs. Off, every open socket is
    /// told to close and what the lobby said is forgotten: `GET /info` says
    /// there is none, and nothing of it waits for the day it is on again.
    /// Messages held for devices stay their days, as they do over a restart.
    pub(crate) fn turn(&self, on: bool) {
        self.on.store(on, Ordering::Relaxed);
        if on {
            return;
        }
        // The socket's own end takes it out of the registry, with everything
        // that hangs on it.
        for conn in self.hub.lock().conns.values() {
            let _ = conn.tx.try_send(Out::Close(4004, "off"));
        }
        self.global_history.lock().clear();
    }

    /// `GET /info`'s `social`: `None` when off.
    pub(crate) fn info(&self) -> Option<SocialInfo> {
        if self.on() {
            Some(SocialInfo {
                version: wire::SOCIAL_VERSION,
                keep_days: self.keep_days,
            })
        } else {
            None
        }
    }

    /// How many days a slot for a device of `guest`'s account is held.
    pub(crate) const fn keep_days_for(&self, guest: bool) -> u32 {
        if guest {
            wire::GUEST_KEEP_DAYS
        } else {
            self.keep_days
        }
    }

    /// Whether `account` may send one more message now (8 at once then 1 a
    /// second; a guest 4 then 1 every 3 s).
    pub(crate) fn admit_send(&self, account: &str, guest: bool, now: Instant) -> bool {
        let mut allowances = self.allowances.lock();
        let allowance = allowances
            .sends
            .entry(account.to_owned())
            .or_insert_with(|| {
                if guest {
                    Allowance::every(now, Duration::from_secs(3), 4)
                } else {
                    Allowance::new(now, 1, 8)
                }
            });
        allowance.admit(now)
    }

    /// Whether `account` may look a tag up once more now (20 at once, then 1
    /// a second): tags are numbered, so walking them would list every player.
    pub(crate) fn admit_lookup(&self, account: &str, now: Instant) -> bool {
        self.allowances
            .lock()
            .lookups
            .entry(account.to_owned())
            .or_insert_with(|| Allowance::new(now, 1, 20))
            .admit(now)
    }

    /// Whether the lobby's chat may take one more message now, from anybody:
    /// each goes to every open socket, so what one account may send is not
    /// what a thousand may.
    pub(crate) fn admit_global(&self, now: Instant) -> bool {
        self.allowances
            .lock()
            .global
            .get_or_insert_with(|| Allowance::new(now, GLOBAL_RATE, GLOBAL_BURST))
            .admit(now)
    }

    /// Whether a request may say presence now. The second's round
    /// (`presence::spawn`) says what this leaves out, a moment later.
    pub(crate) fn may_publish(&self, now: Instant) -> bool {
        let mut last = self.asked_to_publish.lock();
        if last.is_some_and(|last| now.duration_since(last) < PUBLISH_AT_MOST) {
            return false;
        }
        *last = Some(now);
        true
    }

    /// Whether `account` may fetch keys once more now (20 at once, then 1 a
    /// second).
    pub(crate) fn admit_keys(&self, account: &str, now: Instant) -> bool {
        self.allowances
            .lock()
            .keys
            .entry(account.to_owned())
            .or_insert_with(|| Allowance::new(now, 1, 20))
            .admit(now)
    }

    // -------------------------------------------------------------------
    // The socket registry.
    // -------------------------------------------------------------------

    /// Registers `device`'s socket for `account`; a socket the device had
    /// open already is told to close (4001, replaced). Answers this
    /// socket's id and whether the account was offline before.
    #[allow(clippy::too_many_arguments)]
    fn attach(
        &self,
        account: &str,
        device: &str,
        me: Person,
        presence: &wire::PresenceSet,
        sharing: Option<(bool, bool)>,
        friends: BTreeMap<String, Person>,
        tx: mpsc::Sender<Out>,
    ) -> (u64, bool) {
        let mut hub = self.hub.lock();
        hub.next += 1;
        let id = hub.next;
        if let Some(old) = hub.conns.insert(device.to_owned(), Conn { id, tx }) {
            let _ = old.tx.try_send(Out::Close(4001, "replaced"));
        }
        let was_offline = !hub.online.contains_key(account);
        let online = hub
            .online
            .entry(account.to_owned())
            .or_insert_with(|| Online {
                me,
                status: presence.status,
                activity: presence.activity,
                sharing,
                answers_visits: false,
                ranked_offer: None,
                friends: BTreeMap::new(),
                devices: BTreeSet::new(),
            });
        online.status = presence.status;
        online.activity = presence.activity;
        online.sharing = sharing.or(online.sharing);
        online.friends = friends;
        online.devices.insert(device.to_owned());
        (id, was_offline)
    }

    /// Takes socket `id` of `device` out; answers the friends to tell when
    /// that was the account's last socket.
    fn detach(&self, account: &str, device: &str, id: u64) -> Option<(Person, Vec<String>)> {
        let mut hub = self.hub.lock();
        if hub.conns.get(device).is_some_and(|conn| conn.id == id) {
            hub.conns.remove(device);
            if let Some(online) = hub.online.get_mut(account) {
                online.devices.remove(device);
            }
        }
        let last = hub
            .online
            .get(account)
            .is_some_and(|online| online.devices.is_empty());
        if last {
            let online = hub.online.remove(account)?;
            return Some((online.me, online.friends.into_keys().collect()));
        }
        None
    }

    /// Sends `out` to one device's socket, if it has one open. A socket
    /// whose writer is that far behind is dropped.
    fn to_device(hub: &mut Hub, device: &str, out: Out) {
        let stuck = match hub.conns.get(device) {
            Some(conn) => conn.tx.try_send(out).is_err(),
            None => false,
        };
        if stuck {
            tracing::debug!("a social socket fell behind and was dropped");
            hub.conns.remove(device);
        }
    }

    /// Sends `frame` to every open socket of `account`.
    pub(crate) fn push(&self, account: &str, frame: &Down) {
        let mut hub = self.hub.lock();
        let devices: Vec<String> = hub
            .online
            .get(account)
            .map_or_default(|online| online.devices.iter().cloned().collect());
        let shared = Arc::new(frame.clone());
        for device in devices {
            Self::to_device(&mut hub, &device, Out::Frame(Arc::clone(&shared)));
        }
    }

    /// Closes the invites of `account` to `table`, a room or a draft it sits
    /// at no more. Both sides of each are told.
    pub(crate) fn close_invites_of(&self, table: &str, account: &str) {
        let tell = self.invites.lock().close_left(table, account);
        self.tell(tell);
    }

    /// Pushes to each what a change of the invites says to them.
    pub(crate) fn tell(&self, tell: invites::Tell) {
        for (account, frame) in tell {
            self.push(&account, &frame);
        }
    }

    /// Broadcasts a `Down::Global` frame to all connected social sockets
    /// except `sender_device`, and appends it to the in-memory global history.
    pub(crate) fn broadcast_global(&self, sender_device: &str, frame: &Down) {
        {
            let mut history = self.global_history.lock();
            if history.len() >= GLOBAL_HISTORY_CAP {
                history.pop_front();
            }
            history.push_back(frame.clone());
        }
        let mut hub = self.hub.lock();
        let devices: Vec<String> = hub
            .conns
            .keys()
            .filter(|d| d.as_str() != sender_device)
            .cloned()
            .collect();
        let shared = Arc::new(frame.clone());
        for device in devices {
            Self::to_device(&mut hub, &device, Out::Frame(Arc::clone(&shared)));
        }
    }

    /// Recent `Down::Global` frames kept in memory.
    pub(crate) fn recent_global(&self) -> Vec<Down> {
        self.global_history.lock().iter().cloned().collect()
    }

    /// `account` opened a watch socket on `game`.
    pub(crate) fn watch_start(&self, account: &str, game: &str) {
        *self
            .watching
            .lock()
            .entry(account.to_owned())
            .or_default()
            .entry(game.to_owned())
            .or_default() += 1;
    }

    /// `account` closed a watch socket on `game`.
    pub(crate) fn watch_end(&self, account: &str, game: &str) {
        let mut watching = self.watching.lock();
        if let Some(games) = watching.get_mut(account) {
            if let Some(count) = games.get_mut(game) {
                *count = count.saturating_sub(1);
                if *count == 0 {
                    games.remove(game);
                }
            }
            if games.is_empty() {
                watching.remove(account);
            }
        }
    }

    /// Closes `device`'s socket, if open (removed or replaced).
    pub(crate) fn close_device(&self, device: &str, code: u16, reason: &'static str) {
        let mut hub = self.hub.lock();
        Self::to_device(&mut hub, device, Out::Close(code, reason));
    }

    /// Sends a delivery to `device`'s socket, if open.
    pub(crate) fn deliver(&self, device: &str, seq: i64, frame: Down) {
        let mut hub = self.hub.lock();
        Self::to_device(
            &mut hub,
            device,
            Out::Deliver {
                seq,
                frame: Box::new(frame),
            },
        );
    }

    /// Whether `account` has a social socket open.
    pub(crate) fn is_online(&self, account: &str) -> bool {
        self.hub.lock().online.contains_key(account)
    }

    /// How many social sockets are open, for the console.
    pub(crate) fn sockets(&self) -> usize {
        self.hub.lock().conns.len()
    }

    /// The accounts online now, with what presence needs of each.
    pub(crate) fn online_accounts(&self) -> Vec<presence::OnlineView> {
        self.hub
            .lock()
            .online
            .iter()
            .map(|(account, online)| online.view(account))
            .collect()
    }

    /// One account's [`Self::online_accounts`] entry, if it is online.
    pub(crate) fn online_account(&self, account: &str) -> Option<presence::OnlineView> {
        self.hub
            .lock()
            .online
            .get(account)
            .map(|online| online.view(account))
    }

    /// A new status for `account`.
    pub(crate) fn set_status(&self, account: &str, set: &wire::PresenceSet) {
        if let Some(online) = self.hub.lock().online.get_mut(account) {
            online.status = set.status;
            online.activity = set.activity;
        }
    }

    /// Change both sharing settings in the same presence snapshot.
    fn set_sharing(&self, account: &str, share: bool, allow: bool) -> bool {
        if let Some(online) = self.hub.lock().online.get_mut(account) {
            return online.sharing.replace((share, allow)) != Some((share, allow));
        }
        false
    }

    /// A client of `account` speaks the frames of a named visit.
    fn set_answers_visits(&self, account: &str) {
        if let Some(online) = self.hub.lock().online.get_mut(account) {
            online.answers_visits = true;
        }
    }

    fn answers_visits(&self, account: &str) -> bool {
        let hub = self.hub.lock();
        hub.online.get(account).is_some_and(|o| o.answers_visits)
    }

    /// `account`'s friends are now `friends` (after any change to them).
    pub(crate) fn set_friends(&self, account: &str, friends: BTreeMap<String, Person>) {
        if let Some(online) = self.hub.lock().online.get_mut(account) {
            online.friends = friends;
        }
    }

    /// Deleted accounts (#292): their sockets close, their friends are
    /// told the friendship is gone, and their table invites lapse.
    pub(crate) fn forget(&self, accounts: &[String]) {
        let gone: BTreeSet<&String> = accounts.iter().collect();
        let mut tell: Vec<(String, Down)> = Vec::new();
        {
            let mut hub = self.hub.lock();
            for account in accounts {
                if let Some(online) = hub.online.remove(account) {
                    for device in online.devices {
                        if let Some(conn) = hub.conns.remove(&device) {
                            let _ = conn.tx.try_send(Out::Close(1000, "account deleted"));
                        }
                    }
                }
            }
            for (account, online) in &mut hub.online {
                let left: Vec<String> = online
                    .friends
                    .keys()
                    .filter(|id| gone.contains(id))
                    .cloned()
                    .collect();
                for id in left {
                    if let Some(person) = online.friends.remove(&id) {
                        tell.push((
                            account.clone(),
                            Down::Friend {
                                event: wire::FriendEvent::Removed,
                                person,
                                presence: None,
                            },
                        ));
                    }
                }
            }
        }
        for (account, frame) in tell {
            self.push(&account, &frame);
        }
        let lapsed = self.invites.lock().forget(accounts);
        self.tell(lapsed);
        let mut watching = self.watching.lock();
        for account in accounts {
            watching.remove(account);
        }
        let mut published = self.published.lock();
        for account in accounts {
            published.forget(account);
        }
    }
}

/// `who` as another account sees it.
pub(crate) fn person(who: &Who) -> Person {
    Person {
        tag: crate::handle::tag_text(who.tag),
        handle: crate::handle::handle(&who.name, who.tag),
        guest: who.guest,
    }
}

/// An account id as the database's key.
pub(crate) fn uid(account: &str) -> Option<Uuid> {
    Uuid::parse_str(account).ok()
}

/// A tag's text as the database's number, if it is one as the gateway
/// renders tags.
pub(crate) fn tag_number(tag: &str) -> Option<i32> {
    if !wire::valid_tag(tag) {
        return None;
    }
    i32::try_from(u32::from_str_radix(tag, 16).ok()?).ok()
}

/// A time as Unix milliseconds.
pub(crate) fn millis(at: time::OffsetDateTime) -> u64 {
    u64::try_from(at.unix_timestamp_nanos() / 1_000_000).unwrap_or(0)
}

/// Now, in Unix milliseconds.
pub(crate) fn now_millis() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

/// The friends of `account`, by account id, from the database.
pub(crate) async fn friends_of(
    state: &Shared,
    account: Uuid,
) -> Result<BTreeMap<String, Person>, sea_orm::DbErr> {
    Ok(baylee_db::social::friends(&state.db, account)
        .await?
        .iter()
        .map(|(who, _)| (who.id.to_string(), person(who)))
        .collect())
}

/// Reloads the friends of each of `accounts` that is online, after a
/// change to them.
pub(crate) async fn refresh_friends(state: &Shared, accounts: &[Uuid]) {
    for account in accounts {
        let id = account.to_string();
        if !state.social.is_online(&id) {
            continue;
        }
        match friends_of(state, *account).await {
            Ok(friends) => state.social.set_friends(&id, friends),
            Err(e) => tracing::warn!("social: friends not reloaded: {e}"),
        }
    }
}

/// `GET /admin/stats`' `social`: counts only, `null` when off.
pub(crate) async fn console_counts(state: &crate::AppState) -> serde_json::Value {
    if !state.social.on() {
        return serde_json::Value::Null;
    }
    match baylee_db::social::counts(&state.db).await {
        Ok(counts) => serde_json::json!({
            "devices": counts.devices,
            "friendships": counts.friendships,
            "groups": counts.groups,
            "pending_slots": counts.pending_slots,
            "sockets": state.social.sockets(),
        }),
        Err(e) => {
            tracing::warn!("social: no counts: {e}");
            serde_json::Value::Null
        }
    }
}

#[cfg(test)]
mod bounds {
    use super::*;

    fn social() -> Social {
        Social::new(true, 14)
    }

    /// Any session can ask for presence, and saying it walks the lobby under
    /// locks every seat frame takes.
    #[test]
    fn a_request_says_presence_only_so_often() {
        let social = social();
        let now = Instant::now();
        assert!(social.may_publish(now));
        assert!(!social.may_publish(now));
        assert!(!social.may_publish(now + PUBLISH_AT_MOST / 2));
        assert!(social.may_publish(now + PUBLISH_AT_MOST));
    }

    /// What every account may send together is less than what they may each
    /// send: one message goes to every open socket.
    #[test]
    fn the_lobby_s_chat_takes_only_so_much_from_everybody_together() {
        let social = social();
        let now = Instant::now();
        let taken = (0..1000).filter(|_| social.admit_global(now)).count();
        assert_eq!(taken, GLOBAL_BURST as usize);
        assert!(social.admit_global(now + Duration::from_secs(1)));
    }

    /// A tag is a number, so looking them up in order would list every player.
    #[test]
    fn an_account_can_look_up_only_so_many_tags() {
        let social = social();
        let now = Instant::now();
        let taken = (0..1000).filter(|_| social.admit_lookup("a", now)).count();
        assert_eq!(taken, 20);
        assert!(social.admit_lookup("b", now), "another account's own");
    }

    /// A frame sent to many sockets is written once.
    #[test]
    fn every_socket_of_a_broadcast_shares_one_frame() {
        let social = social();
        let frame = Down::Welcome {
            tag: "#0001".into(),
            handle: "Alice#0001".into(),
            device: "d".into(),
            guest: false,
        };
        let mut receivers = Vec::new();
        {
            let mut hub = social.hub.lock();
            for device in ["a", "b"] {
                let (tx, rx) = mpsc::channel(4);
                hub.conns.insert(device.to_owned(), Conn { id: 1, tx });
                receivers.push(rx);
            }
        }
        social.broadcast_global("nobody", &frame);
        let frames: Vec<Arc<Down>> = receivers
            .iter_mut()
            .map(|rx| match rx.try_recv() {
                Ok(Out::Frame(frame)) => frame,
                _ => panic!("no frame"),
            })
            .collect();
        assert!(Arc::ptr_eq(&frames[0], &frames[1]));
    }

    fn person(tag: &str) -> Person {
        Person {
            tag: tag.into(),
            handle: format!("N#{tag}"),
            guest: false,
        }
    }

    fn status(status: Status) -> wire::PresenceSet {
        wire::PresenceSet {
            status,
            activity: None,
        }
    }

    /// `account` opens `device`, whose socket's writer holds `room` frames.
    fn open(
        social: &Social,
        account: &str,
        device: &str,
        friends: &[&str],
        room: usize,
    ) -> (u64, bool, mpsc::Receiver<Out>) {
        let (tx, rx) = mpsc::channel(room);
        let friends = friends
            .iter()
            .map(|id| ((*id).to_owned(), person("0002")))
            .collect();
        let (id, first) = social.attach(
            account,
            device,
            person("0001"),
            &status(Status::Online),
            Some((true, true)),
            friends,
            tx,
        );
        (id, first, rx)
    }

    #[test]
    fn an_untold_central_account_shares_nothing() {
        let social = social();
        let attach = |device| {
            let (tx, _rx) = mpsc::channel(1);
            social.attach(
                "a",
                device,
                person("0001"),
                &status(Status::Online),
                None,
                BTreeMap::new(),
                tx,
            )
        };
        let (one, _) = attach("one");
        let view = || {
            let account = social.online_account("a").unwrap();
            (account.share_table, account.friend_watch)
        };
        assert_eq!(view(), (false, false));
        assert!(social.set_sharing("a", true, false));
        let (two, _) = attach("two");
        assert_eq!(view(), (true, false));
        social.detach("a", "one", one);
        social.detach("a", "two", two);
        attach("again");
        assert_eq!(view(), (false, false));
    }

    #[tokio::test(start_paused = true)]
    async fn only_a_no_from_the_seat_ends_a_visit_at_the_minute_check() {
        let social = social();
        let (_, _, mut seat) = open(&social, "player", "device", &[], 4);
        let began = tokio::time::Instant::now();
        let until_no = follow::until_refused(&social, "player", "game", "002a");
        tokio::pin!(until_no);
        for (minute, reply) in [(1, None), (2, Some(true)), (3, Some(false))] {
            let frame = tokio::select! {
                () = &mut until_no => panic!("a missing answer or a yes ended the visit"),
                frame = seat.recv() => frame,
            };
            assert_eq!(began.elapsed(), Duration::from_secs(minute * 60));
            let Some(Out::Frame(frame)) = frame else {
                panic!("no request")
            };
            let Down::WatchAsk { request, game, tag } = &*frame else {
                panic!("not a question")
            };
            assert_eq!((game.as_str(), tag.as_str()), ("game", "002a"));
            social.visits.answer("someone else", request, false);
            if let Some(allow) = reply {
                social.visits.answer("player", request, allow);
            }
        }
        tokio::time::timeout(Duration::from_secs(1), until_no)
            .await
            .unwrap();
    }

    fn closed(rx: &mut mpsc::Receiver<Out>) -> Option<u16> {
        match rx.try_recv() {
            Ok(Out::Close(code, _)) => Some(code),
            _ => None,
        }
    }

    const FRAME: Down = Down::KeysChanged { tag: String::new() };

    #[test]
    fn a_device_has_one_socket_and_the_later_one_wins() {
        let social = social();
        let (old, first, mut old_rx) = open(&social, "a", "d", &[], 4);
        assert!(first, "it was offline before");
        let (new, first, mut new_rx) = open(&social, "a", "d", &[], 4);
        assert!(!first, "it was online already");
        assert_ne!(old, new);
        assert_eq!(closed(&mut old_rx), Some(4001));
        assert_eq!(social.sockets(), 1);

        // The replaced socket's end, which comes late, ends nothing.
        assert!(social.detach("a", "d", old).is_none());
        assert!(social.is_online("a"));
        social.push("a", &FRAME);
        assert!(matches!(new_rx.try_recv(), Ok(Out::Frame(_))));
        assert!(old_rx.try_recv().is_err(), "the old one is told nothing");
    }

    #[test]
    fn an_account_goes_offline_with_its_last_socket_and_tells_its_friends() {
        let social = social();
        let (one, _, _rx1) = open(&social, "a", "d1", &["f"], 4);
        let (two, first, _rx2) = open(&social, "a", "d2", &["f", "g"], 4);
        assert!(!first);
        assert!(social.detach("a", "d1", one).is_none());
        assert!(social.is_online("a"));
        // Another account's word for a device is not its owner's.
        assert!(social.detach("b", "d2", two + 1).is_none());
        assert!(social.is_online("a"));
        let (who, friends) = social.detach("a", "d2", two).expect("the last one");
        assert_eq!(who.tag, "0001");
        assert_eq!(friends, ["f", "g"]);
        assert!(!social.is_online("a"));
        assert!(social.detach("a", "d2", two).is_none(), "once");
        assert_eq!(social.sockets(), 0);
    }

    #[test]
    fn a_push_reaches_every_device_of_its_account_and_no_other() {
        let social = social();
        let (_, _, mut one) = open(&social, "a", "d1", &[], 4);
        let (_, _, mut two) = open(&social, "a", "d2", &[], 4);
        let (_, _, mut other) = open(&social, "b", "d3", &["a"], 4);
        social.push("a", &FRAME);
        social.push("nobody", &FRAME);
        assert!(one.try_recv().is_ok() && two.try_recv().is_ok());
        assert!(other.try_recv().is_err());

        social.deliver("d2", 7, FRAME);
        assert!(one.try_recv().is_err(), "a delivery is one device's");
        assert!(matches!(two.try_recv(), Ok(Out::Deliver { seq: 7, .. })));
        social.close_device("d1", 4003, "device removed");
        assert_eq!(closed(&mut one), Some(4003));
        assert!(two.try_recv().is_err());
    }

    #[test]
    fn a_socket_that_reads_nothing_is_dropped_and_holds_nobody_up() {
        let social = social();
        let (_, _, mut stuck) = open(&social, "a", "d1", &[], 1);
        let (_, _, mut well) = open(&social, "b", "d2", &[], 8);
        for _ in 0..3 {
            social.broadcast_global("", &FRAME);
        }
        assert!(stuck.try_recv().is_ok(), "what fitted");
        assert!(
            matches!(
                stuck.try_recv(),
                Err(mpsc::error::TryRecvError::Disconnected)
            ),
            "and then the writer is let go"
        );
        for _ in 0..3 {
            assert!(well.try_recv().is_ok());
        }
        assert_eq!(social.sockets(), 1);
    }

    #[test]
    fn the_lobby_s_chat_is_not_echoed_and_its_history_is_bounded() {
        let social = social();
        let (_, _, mut sender) = open(&social, "a", "d1", &[], 4);
        let (_, _, mut other) = open(&social, "a", "d2", &[], 4);
        social.broadcast_global("d1", &FRAME);
        assert!(sender.try_recv().is_err());
        assert!(other.try_recv().is_ok());
        for n in 0..GLOBAL_HISTORY_CAP {
            let tag = n.to_string();
            social.broadcast_global("d1", &Down::KeysChanged { tag });
            let _ = other.try_recv();
        }
        let history = social.recent_global();
        assert_eq!(history.len(), GLOBAL_HISTORY_CAP);
        let tag_of = |frame: &Down| match frame {
            Down::KeysChanged { tag } => tag.clone(),
            _ => panic!("another frame"),
        };
        assert_eq!(tag_of(&history[0]), "0", "the oldest one is let go");
        assert_eq!(
            tag_of(&history[GLOBAL_HISTORY_CAP - 1]),
            (GLOBAL_HISTORY_CAP - 1).to_string()
        );
    }

    #[test]
    fn a_status_is_the_last_one_said_and_only_of_an_account_online() {
        let social = social();
        social.set_status("a", &status(Status::Away));
        assert!(social.online_account("a").is_none());
        let (id, _, _rx) = open(&social, "a", "d1", &["f"], 4);
        social.set_status("a", &status(Status::Invisible));
        assert!(social.set_sharing("a", false, false));
        let view = social.online_account("a").expect("online");
        assert_eq!(view.status, Status::Invisible);
        assert!(!view.share_table);
        assert_eq!(view.friends, ["f"]);
        // A second device says its own, and both show it.
        let (_, _, _rx2) = open(&social, "a", "d2", &[], 4);
        let view = social.online_account("a").expect("online");
        assert_eq!(view.status, Status::Online);
        assert!(view.share_table && view.friends.is_empty());
        assert_eq!(social.online_accounts().len(), 1, "one account, not two");
        let _ = social.detach("a", "d1", id);
        assert!(social.is_online("a"));
    }

    #[test]
    fn a_deleted_account_leaves_its_sockets_its_friends_and_its_tables() {
        let social = social();
        let (id, _, mut gone) = open(&social, "gone", "d1", &["stays"], 4);
        let (_, _, mut stays) = open(&social, "stays", "d2", &["gone", "other"], 4);
        social.watch_start("gone", "g");
        social.watch_start("stays", "g");
        social.forget(&["gone".to_owned()]);
        assert_eq!(closed(&mut gone), Some(1000));
        assert!(!social.is_online("gone"));
        assert!(social.detach("gone", "d1", id).is_none(), "nobody to tell");
        let Ok(Out::Frame(frame)) = stays.try_recv() else {
            panic!("the friend is told");
        };
        assert!(matches!(
            &*frame,
            Down::Friend {
                event: wire::FriendEvent::Removed,
                ..
            }
        ));
        assert!(stays.try_recv().is_err(), "once");
        let view = social.online_account("stays").expect("online");
        assert_eq!(view.friends, ["other"]);
        let watching = social.watching.lock();
        assert!(!watching.contains_key("gone") && watching.contains_key("stays"));
    }

    #[test]
    fn a_watched_table_is_watched_until_its_last_socket_closes() {
        let social = social();
        social.watch_start("a", "g");
        social.watch_start("a", "g");
        social.watch_start("a", "h");
        let games = || -> Vec<String> {
            social
                .watching
                .lock()
                .get("a")
                .map_or_default(|games| games.keys().cloned().collect())
        };
        social.watch_end("a", "g");
        assert_eq!(games(), ["g", "h"]);
        social.watch_end("a", "g");
        assert_eq!(games(), ["h"]);
        social.watch_end("a", "g");
        social.watch_end("b", "h");
        assert_eq!(games(), ["h"]);
        social.watch_end("a", "h");
        assert!(social.watching.lock().is_empty(), "nothing is left behind");
    }

    #[test]
    fn a_guest_may_send_less_than_an_account_and_no_one_spends_another_s() {
        let social = social();
        let now = Instant::now();
        let sends = |account: &str, guest: bool, at: Instant| {
            (0..100)
                .take_while(|_| social.admit_send(account, guest, at))
                .count()
        };
        assert_eq!(sends("a", false, now), 8);
        assert_eq!(sends("g", true, now), 4);
        assert_eq!(sends("b", false, now), 8);
        let later = now + Duration::from_secs(3);
        assert_eq!(sends("a", false, later), 3);
        assert_eq!(sends("g", true, later), 1);
        let keys = (0..100).take_while(|_| social.admit_keys("a", now)).count();
        assert_eq!(keys, 20);
    }

    #[test]
    fn the_settings_that_keep_messages_are_read_or_refused() {
        let days = |text: &str| {
            Social::from_env(Some(text))
                .map(|s| s.keep_days_for(false))
                .ok()
        };
        assert_eq!(days(" "), Some(wire::KEEP_DAYS_DEFAULT));
        for n in [wire::KEEP_DAYS_MIN, wire::KEEP_DAYS_MAX] {
            assert_eq!(days(&n.to_string()), Some(n));
        }
        for bad in [
            (wire::KEEP_DAYS_MIN - 1).to_string(),
            (wire::KEEP_DAYS_MAX + 1).to_string(),
            "-1".into(),
            "1.5".into(),
            "x".into(),
        ] {
            assert_eq!(days(&bad), None, "{bad}");
        }
        let long = Social::new(true, wire::KEEP_DAYS_MAX);
        assert_eq!(long.keep_days_for(true), wire::GUEST_KEEP_DAYS);
        assert!(Social::new(false, 1).info().is_none());
    }
}
