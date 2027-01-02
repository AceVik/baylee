//! Account-owned personal chat beside the gateway's game-specific transport.
use super::{OsEntropy, Session, SocialHost, now_ms, standing::Trouble, transport};
use crate::lobby::central::Handle;
use baylee_account::Error;
use baylee_client_core::social::{Delay, HttpTag, Method};
use baylee_protocol::social::{self as wire, Down, Up};
use std::{
    collections::{BTreeSet, VecDeque},
    sync::{Mutex, mpsc},
};
use worker::{Job, Reply};

mod directory;
pub(super) mod following;
mod gateway;
mod http;
mod mapping;
mod poll;
mod retries;
pub(super) mod sharing;
mod status;
mod worker;
pub(super) use gateway::{gateway_http, gateway_news};
pub(super) use poll::{dispatch, tick};
pub(super) use status::choose;

/// What a job came back with, and how far Central's clock is ahead of ours.
type Answer = (Result<Reply, Error>, Option<i64>);

struct Flight {
    job: Job,
    receive: Mutex<mpsc::Receiver<Answer>>,
}
#[allow(clippy::struct_excessive_bools)]
pub(super) struct Bridge {
    pub(super) handle: Handle,
    pub(super) session: Session,
    /// A tag change requires a fresh archive scope, never an in-place key swap.
    refreshed_profile: Option<String>,
    device: String,
    jobs: VecDeque<Job>,
    flight: Option<Flight>,
    retries: worker::Retries,
    personal: wire::Snapshot,
    /// An empty contact list is authoritative only after the first read.
    contacts_loaded: bool,
    game: wire::Snapshot,
    sharing: sharing::Sharing,
    following: following::Following,
    asked: following::Asked,
    hello: Option<Up>,
    game_requests: BTreeSet<u32>,
    game_registration: Option<serde_json::Value>,
    game_state: gateway::Registration,
    game_welcomed: bool,
    /// Whether `game.settings` is the player's own: the game gateway's
    /// snapshot said it, or the player set it since. Until then it is the
    /// default, which shares the table, so no table is told to Central.
    settings_heard: bool,
    ready: bool,
    wanted: bool,
    welcomed: bool,
    cursor: u64,
    generation: u64,
    /// Next inbox poll. A queued send has no reason to wait for this read.
    next: u64,
    /// After a failed job or a full worker queue all requests must wait.
    retry_at: u64,
    /// When a live push socket that pushed nothing is read anyway
    /// (`poll::LIVE_POLL_MS` after the last read), while `next` waits on it.
    live_poll_at: u64,
    metadata_at: u64,
    backoff: u64,
    /// How far Central's clock is ahead of this computer's, in milliseconds.
    clock: Option<i64>,
    /// Why Central did not take this device, until it does.
    refusal: Option<Trouble>,
    /// When it is asked again.
    connect_at: u64,
    /// Why the last job failed, until one succeeds.
    outage: Option<Trouble>,
    /// Central's contacts and groups could not be read by this build.
    unreadable: bool,
    /// The game gateway refused this device or hung up, until it welcomes.
    game_refused: bool,
    seen_chat_seq: u64,
    seen_social_seq: u64,
    seen_presence_seq: u64,
    directory_check_at: Option<u64>,
    status: status::Status,
}
impl Bridge {
    fn new(handle: Handle, session: Session, device: String) -> Self {
        let jobs = VecDeque::from([Job::Connect {
            own: session.tag.clone(),
            device: device.clone(),
        }]);
        let seen_chat_seq = handle.chat_seq();
        let seen_social_seq = handle.social_seq();
        let seen_presence_seq = handle.presence_seq();
        let status = status::Status::new(handle.ready_seq());
        Self {
            handle,
            session,
            refreshed_profile: None,
            device,
            jobs,
            flight: None,
            retries: worker::Retries::default(),
            personal: wire::Snapshot::default(),
            contacts_loaded: false,
            game: wire::Snapshot::default(),
            sharing: sharing::Sharing::default(),
            following: following::Following::default(),
            asked: following::Asked::default(),
            hello: None,
            game_requests: BTreeSet::new(),
            game_registration: None,
            game_state: gateway::Registration::Waiting(0),
            game_welcomed: false,
            settings_heard: false,
            ready: false,
            wanted: true,
            welcomed: false,
            cursor: 0,
            generation: 0,
            next: 0,
            retry_at: 0,
            live_poll_at: 0,
            metadata_at: 0,
            backoff: 2000,
            clock: None,
            refusal: None,
            connect_at: 0,
            outage: None,
            unreadable: false,
            game_refused: false,
            seen_chat_seq,
            seen_social_seq,
            seen_presence_seq,
            directory_check_at: Some(0),
            status,
        }
    }
    /// The account's line, once Central has taken this device.
    pub(super) fn settled(&self) -> Option<&Handle> {
        self.ready.then_some(&self.handle)
    }
    /// The job that has Central take this device.
    fn enrolment(&self) -> Job {
        Job::Connect {
            own: self.session.tag.clone(),
            device: self.device.clone(),
        }
    }
    /// What keeps private messages from going and arriving.
    pub(super) fn trouble(&self) -> Option<Trouble> {
        self.refusal
            .or(self.outage)
            .or_else(|| self.unreadable.then_some(Trouble::Update))
            .or_else(|| (!self.ready).then_some(Trouble::Opening))
    }
    /// Whether the game gateway keeps this computer out of its chat.
    pub(super) fn table_refused(&self) -> bool {
        self.game_refused
    }
    pub(super) fn game_registered(&self) -> bool {
        matches!(self.game_state, gateway::Registration::Ready)
    }
    /// Whether Baylee Central took this device and the chat was welcomed.
    #[cfg(test)]
    pub(super) fn chat_open(&self) -> bool {
        self.ready && self.welcomed
    }
    pub(super) fn resume(&mut self) {
        if !self.wanted {
            self.generation = self.generation.wrapping_add(1);
            self.cursor = 0;
        }
        self.wanted = true;
        self.welcomed = false;
        self.next = 0;
    }
    pub(super) fn pause(&mut self) {
        self.wanted = false;
        self.welcomed = false;
        self.generation = self.generation.wrapping_add(1);
        self.cursor = 0;
        self.jobs
            .retain(|job| !matches!(job, Job::Poll { .. } | Job::Contacts { .. }));
    }
    fn queue(&mut self, job: Job) -> bool {
        if self.jobs.len() >= 16 {
            return false;
        }
        self.jobs.push_back(job);
        true
    }
    fn snapshot(&self) -> wire::Snapshot {
        let mut snapshot = self.personal.clone();
        snapshot.tables.clone_from(&self.game.tables);
        snapshot.invites.clone_from(&self.game.invites);
        snapshot.draft_invites.clone_from(&self.game.draft_invites);
        snapshot.settings = self.game.settings;
        snapshot.watch_offers = self.game.watch_offers;
        // Once Baylee Central's push socket has said who is online, it alone
        // says who is shown: a friend who chose offline there is offline
        // here whatever a game gateway says. Where a friend Central shows is
        // sitting comes from the gateway, or from the table the friend shares
        // through Central, joinable only at this client's own gateway. Until
        // it has (no socket, or a Central without one), the gateway's word
        // stands as it did before the status: a friend who chose offline
        // tells its gateway so too.
        let seen = self.handle.seen();
        let here = baylee_client_core::social::doing::origin_of(&self.session.gateway);
        for friend in &mut snapshot.friends {
            let peer = self
                .game
                .friends
                .iter()
                .find(|peer| peer.person.tag == friend.person.tag);
            // Central's contacts carry no date; a gateway that keeps the
            // same friendship knows since when.
            if friend.since == 0
                && let Some(peer) = peer
            {
                friend.since = peer.since;
            }
            let gateway = peer.map(|peer| &peer.presence);
            friend.presence = match seen.friends.get(&friend.person.tag) {
                Some(shown) => baylee_client_core::social::shown_by_central(
                    *shown,
                    seen.tables.get(&friend.person.tag),
                    here.as_deref(),
                    gateway,
                ),
                None if seen.told => wire::Presence::offline(),
                None => gateway.cloned().unwrap_or_else(wire::Presence::offline),
            };
        }
        snapshot
    }
    fn members(
        &self,
        conv: &str,
        machine: Option<&baylee_client_core::social::Social>,
    ) -> Option<Vec<String>> {
        match conv.parse::<wire::Conv>().ok()? {
            wire::Conv::Dm { a, b } if a == self.session.tag || b == self.session.tag => {
                Some(vec![a, b])
            }
            wire::Conv::Group { id } => self
                .personal
                .groups
                .iter()
                .find(|group| group.id == id)
                .map(|group| {
                    group
                        .members
                        .iter()
                        .map(|member| member.person.tag.clone())
                        .collect()
                })
                .or_else(|| {
                    machine?
                        .contacts()
                        .groups
                        .iter()
                        .find(|group| group.id == id)
                        .map(|group| {
                            group
                                .members
                                .iter()
                                .map(|member| member.person.tag.clone())
                                .collect()
                        })
                }),
            wire::Conv::Table { .. } | wire::Conv::Team { .. } => self
                .game
                .tables
                .iter()
                .find(|table| table.conv == conv)
                .map(|table| {
                    table
                        .members
                        .iter()
                        .map(|member| member.tag.clone())
                        .collect()
                }),
            _ => None,
        }
    }
}

/// Consume a correction only for the sign-in that asked for it. Even another
/// sign-in of the same username has a separate account worker.
pub(super) fn refreshed_profile(
    host: &mut SocialHost,
    current_epoch: impl FnOnce() -> Option<u64>,
) -> Option<String> {
    let bridge = host.central.as_mut()?;
    let profile = bridge.refreshed_profile.take()?;
    (bridge.wanted
        && bridge.handle.is_active()
        && Some(bridge.handle.library_epoch()) == current_epoch())
    .then_some(profile)
}

impl SocialHost {
    /// The welcome and a gateway snapshot can both precede the first list
    /// of Central blocks. A locked session also stops showing live chat.
    // PLATFORM(browser, mobile): Adventure's, which is played on a desktop.
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    pub(crate) fn central_contacts_loaded(&self) -> bool {
        self.central
            .as_ref()
            .is_some_and(|bridge| bridge.wanted && bridge.contacts_loaded)
    }
}

pub(super) fn attach(host: &mut SocialHost, handle: Option<Handle>) {
    let (Some(handle), Some(session), Some(machine)) =
        (handle, host.session.clone(), host.machine.as_mut())
    else {
        return;
    };
    machine.use_account_transport();
    // Central keeps the choice: until it says it, the gateway sees nobody.
    let effects = machine.await_choice();
    host.central = Some(Bridge::new(handle, session, machine.device_id().into()));
    host.carry_out(effects);
}

pub(super) fn rebind_session(host: &mut SocialHost, session: Session) {
    let snapshot = if let Some(bridge) = host.central.as_mut() {
        bridge.session = session;
        bridge.game = wire::Snapshot::default();
        bridge.following = following::Following::default();
        bridge.game_requests.clear();
        bridge.game_state = gateway::Registration::Waiting(0);
        bridge.game_welcomed = false;
        bridge.game_refused = false;
        bridge.settings_heard = false;
        (bridge.ready && bridge.welcomed).then(|| bridge.snapshot())
    } else {
        None
    };
    gateway::link(host, false);
    if let Some(snapshot) = snapshot {
        apply(host, Down::Snapshot(snapshot));
    }
}

/// Whether the two sharing settings are known for this account.
pub(super) fn settings_known(host: &SocialHost, machine: &super::Social) -> bool {
    host.central
        .as_ref()
        .map_or_else(|| machine.contacts_heard(), |b| b.settings_heard)
}

pub(super) fn request(
    host: &mut SocialHost,
    tag: &HttpTag,
    method: Method,
    path: &str,
    body: Option<&serde_json::Value>,
) -> bool {
    let Some(bridge) = host.central.as_mut() else {
        return false;
    };
    // The player's settings go to the game gateway as before; the merged
    // snapshot takes them at once, so a later one does not put back what the
    // gateway said before, and the table stops being shared the moment the
    // player says so.
    if matches!(tag, HttpTag::Settings)
        && let Some(settings) =
            body.and_then(|body| serde_json::from_value::<wire::SocialSettings>(body.clone()).ok())
    {
        bridge.game.settings = settings;
        bridge.settings_heard = true;
        bridge.sharing.choose(settings);
    }
    if !http::handles(tag) {
        return false;
    }
    if matches!(tag, HttpTag::RegisterDevice) {
        return true;
    }
    let queued = bridge.queue(Job::Http {
        own: bridge.session.tag.clone(),
        tag: tag.clone(),
        method,
        path: path.into(),
        body: body.cloned(),
    });
    if !queued {
        http_answer(host, tag.clone(), 429, &[]);
    }
    true
}

pub(super) fn up(host: &mut SocialHost, up: &Up) -> bool {
    let Some(bridge) = host.central.as_mut() else {
        return false;
    };
    match up {
        Up::Hello { .. } => {
            bridge.hello = Some(up.clone());
            true
        }
        Up::Send { req, conv, sealed } if personal(conv) => {
            if let Some(machine) = host.machine.as_ref() {
                retries::retain_pending(&bridge.retries, machine);
            }
            let Some(tags) = bridge.members(conv, host.machine.as_ref()) else {
                refused(host, *req, wire::Why::NotMember);
                return true;
            };
            let job = Job::Send {
                req: *req,
                conv: conv.clone(),
                tags,
                sealed: sealed.clone(),
            };
            if !bridge.queue(job) {
                put_off(host, *req, Delay::Busy);
            }
            true
        }
        Up::Send { req, .. } | Up::Global { req, .. } => {
            if bridge.game_requests.len() >= 64 {
                put_off(host, *req, Delay::Busy);
                return true;
            }
            bridge.game_requests.insert(*req);
            if !serde_json::to_string(up).is_ok_and(|text| host.socket.send(text)) {
                // The socket went and nobody said so yet: it goes again.
                bridge.game_requests.remove(req);
                put_off(host, *req, Delay::Unreachable);
            }
            true
        }
        Up::Presence(presence) => {
            if let Some(Up::Hello { presence: old, .. }) = &mut bridge.hello {
                old.clone_from(presence);
            }
            false
        }
        Up::Ack { .. } | Up::WatchOffer { .. } | Up::WatchAnswer { .. } => false,
    }
}
fn personal(conv: &str) -> bool {
    matches!(
        conv.parse::<wire::Conv>(),
        Ok(wire::Conv::Dm { .. } | wire::Conv::Group { .. })
    )
}
fn apply(host: &mut SocialHost, frame: Down) {
    if let Some(machine) = host.machine.as_mut() {
        let effects = machine.on_frame(frame, now_ms(), &mut OsEntropy);
        host.carry_out(effects);
    }
}
fn http_answer(host: &mut SocialHost, tag: HttpTag, status: u16, body: &[u8]) {
    if let Some(machine) = host.machine.as_mut() {
        let effects = machine.on_http(tag, status, body, now_ms(), &mut OsEntropy);
        host.carry_out(effects);
    }
}
fn refused(host: &mut SocialHost, req: u32, why: wire::Why) {
    apply(
        host,
        Down::Refused {
            req: Some(req),
            why,
            missing: vec![],
            extra: vec![],
            message: None,
        },
    );
}
/// A send that finds no room or no connection goes again by itself.
fn put_off(host: &mut SocialHost, req: u32, delay: Delay) {
    if let Some(machine) = host.machine.as_mut() {
        machine.put_off(req, delay, now_ms());
    }
}
fn keys(host: &mut SocialHost, central: bool, tags: Vec<String>, keys: Vec<wire::AccountKeys>) {
    let tag = if central {
        HttpTag::Keys(tags)
    } else {
        HttpTag::GameKeys(tags)
    };
    match serde_json::to_vec(&wire::KeysAnswer { keys }) {
        Ok(body) => http_answer(host, tag, 200, &body),
        Err(_) => http_answer(host, tag, 403, &[]),
    }
}

#[cfg(test)]
mod interop;

#[cfg(test)]
pub(super) mod tests;
