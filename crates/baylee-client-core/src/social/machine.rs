//! The social machine (§10.2): every input in, every [`Effect`] out.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use baylee_protocol::social::{
    Conv, Delivered, DeviceList, Down, FriendEvent, GroupEvent, KeysAnswer, MAX_KEY_TAGS, Notice,
    Person, PresenceSet, Sender, Shown, Status, Up, Why,
};
use baylee_seal::b64::url;
use baylee_seal::{DeviceSecrets, Entropy, RestKind, at_rest_open, at_rest_seal};
use central_api::presence::{Activity as Doing, Choice};

use crate::bugreport::refs::{Candidates, CardRef, PlayerRef};

use super::commands::{GroupRef, Target};
use super::compose::{ComposeContext, Composer, ComposerKey, ComposerOutcome, LinkedCard};
use super::contacts::{Contacts, FriendsView, HeldInvite, Invited};
use super::convs::{Body, ChatLine, ConvId, ConvKind, Conversation, LineKey, LineKind, LineState};
use super::disk::{ChatDisk, STATE_FILE};
use super::history::{self, Evidence, Record};
use super::keys::{ContactKeys, KeyCache, KeyDiff};
use super::notify::{self, ChatCue, NotifyContext};
use super::sealing::{self, Decoded, MAX_AGE_MS, OpenFault, SealFault};
use super::steps::{Dropping, Holding, Step, Waiting};
use super::table::TableContext;
use super::vault::{self, KeyHome, SecretSlot};
use super::words::ChatPhrase;
use super::{
    ChatPrefs, ChatToast, DeviceRow, Effect, HttpTag, Intent, Me, Method, NoteState, SafetyView,
    SecretValue, SocialLink, ToastButton, device_label,
};
use crate::notices::{About, Kind};

/// Idle time after which an online player is shown away (§6).
pub const AWAY_AFTER_MS: u64 = 10 * 60 * 1000;
/// How long a table conversation still takes lines after it ended (§4.2).
pub const ENDED_GRACE_MS: u64 = 60 * 60 * 1000;
/// The wait before a send refused for its rate goes again (§8.6).
pub const RATE_RETRY_MS: u64 = 1000;
/// How often a send refused for its devices is sealed again (§10.2).
pub const MAX_RESEALS: u8 = 2;
/// How many recent players are remembered (§13).
pub const RECENT_KEPT: usize = 30;
/// The wait before a refused registration or key fetch is tried again.
pub const BACKOFF_MS: u64 = 60 * 1000;
/// Bound ciphertext retained while a player has not confirmed a changed identity.
pub const MAX_HELD_DELIVERIES: usize = 256;
/// Aggregate retained encoded ciphertext/metadata budget, independent of count.
pub const MAX_HELD_BYTES: usize = 4 * 1024 * 1024;
/// How many of its own devices at the game gateway a Central account asks
/// to remove in one run: a gateway lists at most five, so this bounds only
/// one that keeps naming new ones.
pub const MAX_PRUNED: usize = 32;

/// How many steps wait for the client's log ([`Social::steps`]); the host
/// takes them every frame.
const STEPS_KEPT: usize = 512;

const STATE_VERSION: u32 = 1;

/// How much of the open conversation the player has before them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InView {
    /// Nothing: it is not drawn, or something stands over it (a search, a
    /// sheet, the settings).
    Covered,
    /// It stands there, scrolled back or in a window the player is not in:
    /// what arrives is unread, and needs no card to say so.
    Standing,
    /// Its end, where what arrives is read as it arrives.
    #[default]
    Read,
}

mod archive;
mod identity;
mod legacy;
mod retained;
mod scope;
mod tables;
pub use archive::{ARCHIVE_KEEPS, ArchiveError, MAX_CONVERSATIONS};
pub use retained::RetainedMessage;
pub use tables::OlderTable;

/// What the state file holds (§10.2): no secret, only public keys, ids,
/// tags and preferences. Sealed under the vault key before it leaves.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct StoredState {
    v: u32,
    device_id: String,
    registered: bool,
    keys: KeyCache,
    /// Independent gateway pins after adopting Central personal chat.
    game_keys: Option<KeyCache>,
    /// Message ids seen, with when they were seen; kept 30 days.
    seen: BTreeMap<String, u64>,
    nicknames: BTreeMap<String, String>,
    ignored: BTreeSet<String>,
    muted: BTreeSet<String>,
    /// Conversations with history, so their logs are found at start.
    convs: Vec<StoredConv>,
    recent: Vec<RecentPlayer>,
    /// Whisper partners, most recent first (for `/r` and name matching).
    whisperers: Vec<Person>,
    last_whisper: Option<String>,
    /// Own device ids as last seen, for the new-device notice.
    own_devices: Vec<String>,
    game_own_devices: Vec<String>,
    /// The status a client before the contact status kept (online, away,
    /// do not disturb, invisible): read once, for a device whose `choice`
    /// is not written yet, and left as it was found.
    status: Option<Status>,
    /// How the player chose to be shown to friends.
    #[serde(default)]
    choice: Option<Choice>,
    /// Do not disturb: no sounds and no passing toasts on this device.
    #[serde(default)]
    quiet: bool,
    /// The tables' chats the player deleted. It travels with the archive, so
    /// another copy of the same chat goes as well.
    #[serde(skip_serializing_if = "tables::Forgotten::is_empty")]
    forgotten: tables::Forgotten,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct StoredConv {
    id: String,
    title: String,
}

/// A player sat with recently (§13): offered for Add friend.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecentPlayer {
    /// The tag.
    pub tag: String,
    /// The handle.
    pub handle: String,
    /// When, Unix milliseconds.
    pub at: u64,
    /// Whether they sat there as a guest, whom nobody can add.
    #[serde(default)]
    pub guest: bool,
    /// A game was played with them, not only a waiting room shared. A
    /// client before 02.12.2026 kept both and wrote no flag: those entries
    /// are dropped at load (owner: "nur die Spieler ..., mit denen man zu
    /// tun hatte, z.B. gespielt").
    #[serde(default)]
    pub played: bool,
}

/// A send not yet answered.
#[derive(Clone, Debug)]
struct Pending {
    req: u32,
    key: LineKey,
    hdr: Vec<u8>,
    body: Body,
    reseals: u8,
    wait: Wait,
    /// The wait the log was last told of.
    told: Option<Waiting>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Wait {
    /// For a member's keys, or to be sealed.
    Keys,
    /// A known peer's changed public keys require explicit safety confirmation.
    Verification,
    /// For the socket.
    Link,
    /// For `Sent` or `Refused`.
    Answer,
    /// Refused for its rate: again at this time.
    RetryAt(u64),
}

impl Wait {
    /// The wait as a step names it.
    const fn named(self) -> Waiting {
        match self {
            Self::Keys => Waiting::Keys,
            Self::Verification => Waiting::Verification,
            Self::Link => Waiting::Link,
            Self::Answer => Waiting::Answer,
            Self::RetryAt(_) => Waiting::Retry,
        }
    }
}

/// A delivery waiting for its sender's keys.
#[derive(Clone, Debug)]
struct Held {
    legacy_member: bool,
    retained: bool,
    seq: u64,
    at: u64,
    conv: String,
    from: Sender,
    sealed: Delivered,
}

impl Held {
    fn bytes(&self) -> usize {
        [
            &self.conv,
            &self.from.tag,
            &self.from.handle,
            &self.from.device,
            &self.sealed.hdr,
            &self.sealed.n,
            &self.sealed.ct,
            &self.sealed.epk,
            &self.sealed.sig,
            &self.sealed.k,
        ]
        .iter()
        .fold(0_usize, |total, field| total.saturating_add(field.len()))
    }
}

/// The link's state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Link {
    Down,
    Up,
    Welcomed,
    /// Refused for good (version, chat off): no more dialling.
    Stopped,
}

/// The social machine (§10.2).
#[allow(clippy::struct_excessive_bools)]
pub struct Social {
    me: Me,
    device: DeviceSecrets,
    state: StoredState,
    prefs: ChatPrefs,
    key_home: KeyHome,
    keep_days: u32,
    contacts: Contacts,
    convs: Vec<Conversation>,
    link: Link,
    /// How the player chose to be shown to friends (`docs/client.md`
    /// §"The contact status").
    choice: Choice,
    /// Do not disturb, on this device only: friends are shown nothing of it.
    quiet: bool,
    /// No input for [`AWAY_AFTER_MS`].
    idle: bool,
    /// What the client is doing, as Baylee Central is told it.
    doing: Option<Doing>,
    /// The table it may name with that ([`super::doing::shared_table`]):
    /// never one with a password; whether the player shares it at all is the
    /// bridge's to check before Central hears of it.
    shared: Option<central_api::presence::Table>,
    /// Baylee Central keeps the choice and has not said it yet: until it
    /// does, the game gateway is told `invisible`, since the choice kept on
    /// this device may be older than one made on another.
    unheard: bool,
    activity: Option<baylee_protocol::social::Activity>,
    outbox: Vec<Pending>,
    next_req: u32,
    next_local: u64,
    held: Vec<Held>,
    /// Inbox backpressure: resume only after explicit key confirmation, without acknowledging gaps.
    held_paused: bool,
    /// Tags whose keys are being fetched.
    fetching: BTreeSet<String>,
    /// Tags fetched once for a held delivery: a second miss drops it.
    refetched: BTreeSet<String>,
    acked: u64,
    high: u64,
    retry_register_at: Option<u64>,
    registering: bool,
    table: Option<TableContext>,
    /// The draft the player waits in, while a friend can be invited to it.
    draft: Option<String>,
    /// Who sat at the kept tables, on this device only.
    notes: tables::TableNotes,
    /// Whether a game ran at `table` while this player sat at it.
    played_here: bool,
    composer: Composer,
    card_candidates: Vec<CardRef>,
    active: Option<ConvId>,
    panel_open: bool,
    in_view: InView,
    focused: bool,
    /// The player owes the table a decision.
    deciding: bool,
    revision: u64,
    own_devices: Vec<DeviceRow>,
    sent_invites: BTreeMap<String, Person>,
    leave_armed: Option<String>,
    last_group: Option<String>,
    /// Tags whose cached keys a refusal showed out of date: fetched again
    /// before the next seal.
    stale: BTreeSet<String>,
    /// Effects made where no output was at hand, sent with the next batch.
    queued: Vec<Effect>,
    /// The latest time an input carried.
    last_now: u64,
    /// What a report of each received line needs (§4.7), in memory.
    evidence: BTreeMap<LineKey, Option<Evidence>>,
    dirty: bool,
    removed: bool,
    /// Own-account recipients authenticated by Central, never by the gateway's
    /// directory. Absence retains the legacy TOFU/device-confirmation policy.
    trusted_own_devices: Option<Vec<([u8; 32], [u8; 32])>>,
    account_transport: bool,
    game_keys_active: bool,
    game_fetching: BTreeSet<String>,
    game_refetched: BTreeSet<String>,
    game_stale: BTreeSet<String>,
    /// What this run did once and does not do again; never stored.
    this_run: ThisRun,
    /// What the client's log has not been told yet ([`Social::steps`]).
    steps: VecDeque<Step>,
}

/// What a run of the machine did once and does not do again; never stored.
#[derive(Default)]
struct ThisRun {
    /// Own devices at the game gateway it asked to remove
    /// ([`HttpTag::PruneDevice`]), each once, at most [`MAX_PRUNED`].
    pruned: BTreeSet<String>,
    /// Those of them whose answer has not come.
    pruning: BTreeSet<String>,
    /// Table members without a chat device the table was told of, by
    /// conversation and tag.
    told_chatless: BTreeSet<(String, String)>,
    /// Sends held for a verification the conversation was told of, by
    /// conversation and tag.
    told_verify: BTreeSet<(String, String)>,
    /// Deliveries held for a verification the conversation was told of, by
    /// conversation and sender.
    told_held: BTreeSet<(String, String)>,
}

impl Social {
    /// After sign-in on a gateway whose `/info` says social. `stored` is
    /// the state file's sealed bytes and `secrets` the store's value; both
    /// `None` on a new device. A new device draws its secrets from `rng`
    /// and asks to keep them ([`Effect::StoreSecrets`]); a device whose
    /// state doesn't say it was registered registers, then dials.
    #[allow(clippy::needless_pass_by_value)] // the §10.2 contract's shape
    pub fn start(
        me: Me,
        stored: Option<Vec<u8>>,
        secrets: Option<String>,
        prefs: ChatPrefs,
        now_ms: u64,
        rng: &mut dyn Entropy,
    ) -> (Self, Vec<Effect>) {
        let secrets = secrets.map(Zeroizing::new);
        let mut out = Vec::new();
        let device = if let Some(device) = secrets
            .as_deref()
            .map(String::as_str)
            .and_then(vault::decode_secrets)
        {
            device
        } else {
            let device = DeviceSecrets::generate(rng);
            out.push(Effect::StoreSecrets(SecretValue(vault::encode_secrets(
                &device,
            ))));
            device
        };
        let mut state = stored
            .and_then(|bytes| {
                at_rest_open(device.vault_key(), RestKind::State, STATE_FILE, &bytes).ok()
            })
            .and_then(|plain| serde_json::from_slice::<StoredState>(&plain).ok())
            .filter(|s| s.device_id == device.device_id())
            .unwrap_or_else(|| StoredState {
                v: STATE_VERSION,
                device_id: device.device_id().to_string(),
                ..StoredState::default()
            });
        // An older client kept the people of a waiting room too (`played`).
        state.recent.retain(|r| r.played);
        let (choice, quiet) = kept_choice(state.choice, state.quiet, state.status);
        let mut social = Self {
            me,
            device,
            state,
            prefs,
            key_home: KeyHome::Unknown,
            keep_days: baylee_protocol::social::KEEP_DAYS_DEFAULT,
            contacts: Contacts::default(),
            convs: Vec::new(),
            link: Link::Down,
            choice,
            quiet,
            idle: false,
            doing: None,
            shared: None,
            unheard: false,
            activity: None,
            outbox: Vec::new(),
            next_req: 1,
            next_local: 0,
            held: Vec::new(),
            held_paused: false,
            fetching: BTreeSet::new(),
            refetched: BTreeSet::new(),
            acked: 0,
            high: 0,
            retry_register_at: None,
            registering: false,
            table: None,
            draft: None,
            notes: tables::TableNotes::default(),
            played_here: false,
            composer: Composer::new(),
            card_candidates: Vec::new(),
            active: None,
            panel_open: false,
            in_view: InView::default(),
            focused: true,
            deciding: false,
            revision: 1,
            own_devices: Vec::new(),
            sent_invites: BTreeMap::new(),
            leave_armed: None,
            last_group: None,
            stale: BTreeSet::new(),
            queued: Vec::new(),
            last_now: now_ms,
            evidence: BTreeMap::new(),
            dirty: true,
            removed: false,
            trusted_own_devices: None,
            account_transport: false,
            game_keys_active: false,
            game_fetching: BTreeSet::new(),
            game_refetched: BTreeSet::new(),
            game_stale: BTreeSet::new(),
            this_run: ThisRun::default(),
            steps: VecDeque::new(),
        };
        social.list_kept_convs(now_ms);
        social.prune_seen(now_ms);
        social.state.forgotten.prune(now_ms);
        if social.state.registered {
            out.push(Effect::Dial);
        } else {
            social.register(&mut out);
        }
        social.flush_into(&mut out, rng);
        (social, out)
    }

    /// Lists the conversations the state knows, shut and without their lines.
    fn list_kept_convs(&mut self, now_ms: u64) {
        for conv in self.state.convs.clone() {
            if let Ok(id) = conv.id.parse::<Conv>() {
                let muted = self.state.muted.contains(&conv.id);
                let c = self.conv_entry(&id, now_ms);
                c.muted = muted;
                c.open = false;
            }
        }
    }

    /// Loads the history logs of the conversations the state knows (the
    /// last [`super::convs::LINES_KEPT`] lines of each), and prunes what is
    /// past the player's history length by rewriting the logs.
    pub fn restore(
        &mut self,
        disk: &dyn ChatDisk,
        now_ms: u64,
        rng: &mut dyn Entropy,
    ) -> Vec<Effect> {
        let mut out = Vec::new();
        let keep_after = now_ms.saturating_sub(u64::from(self.prefs.history_days) * 86_400_000);
        let vault_key = *self.device.vault_key();
        // Tables of which nothing is left: read, and all of it past its days.
        let mut empty = Vec::new();
        for stored in self.state.convs.clone() {
            let Ok(id) = stored.id.parse::<Conv>() else {
                continue;
            };
            let path = history::file_path(&vault_key, &id);
            let Some(bytes) = disk.read(&path) else {
                continue;
            };
            let loaded = history::read(&vault_key, &history::file_name(&vault_key, &id), &bytes);
            let total = loaded.records.len();
            let kept: Vec<Record> = if self.prefs.history_days == 0 {
                Vec::new()
            } else {
                loaded
                    .records
                    .into_iter()
                    .filter(|r| r.at >= keep_after && self.state.forgotten.keeps(&id, r.at))
                    .collect()
            };
            if kept.len() != total || loaded.skipped > 0 {
                let mut bytes = Vec::new();
                for record in &kept {
                    if let Some(framed) = history::seal_record(&vault_key, &id, record, rng) {
                        bytes.extend(framed);
                    }
                }
                out.push(Effect::RewriteHistory { file: path, bytes });
                if kept.is_empty() && tables::game_of(&id).is_some() && !self.is_current(&id) {
                    empty.push(id);
                    continue;
                }
            }
            let me = self.me.tag.clone();
            let lines: Vec<ChatLine> = kept.iter().map(|r| r.line(&id, &me)).collect();
            for record in &kept {
                self.state
                    .seen
                    .entry(record.id.clone())
                    .or_insert(record.at);
                if record.evidence.is_some() {
                    self.evidence.insert(
                        LineKey {
                            conv: id.clone(),
                            id: record.id.clone(),
                        },
                        record.evidence.clone(),
                    );
                }
            }
            let conv = self.conv_entry(&id, now_ms);
            for line in lines {
                conv.insert(line);
            }
            if conv.title.is_empty() {
                conv.title.clone_from(&stored.title);
            }
        }
        self.drop_conversations(&empty);
        if !out.is_empty() {
            self.flush_state(&mut out, rng);
        }
        self.bump();
        out
    }

    /// Where the device's secrets live, for the encryption notice (the
    /// [`super::SecretStore::home`] the client opened).
    pub fn set_key_home(&mut self, home: KeyHome) {
        self.key_home = home;
        self.bump();
    }

    /// The days the gateway keeps undelivered messages
    /// (`/info.social.keep_days`).
    pub fn set_keep_days(&mut self, days: u32) {
        self.keep_days = days;
        self.bump();
    }

    /// What the client says the player is doing, which the gateway can't
    /// see (the deck builder, a local game); sent with the status.
    pub fn set_activity(
        &mut self,
        activity: Option<baylee_protocol::social::Activity>,
    ) -> Vec<Effect> {
        if self.activity == activity {
            return Vec::new();
        }
        self.activity = activity;
        self.presence_effects()
    }

    /// What the client is doing, for Baylee Central's friends: sitting in a
    /// running game, at a table whose game has not begun, or neither; and
    /// the table it may name with it ([`super::doing::shared_table`]), kept
    /// only with an activity.
    pub fn set_doing(
        &mut self,
        doing: Option<Doing>,
        shared: Option<central_api::presence::Table>,
    ) {
        self.doing = doing;
        self.shared = shared.filter(|_| doing.is_some());
    }

    /// What Baylee Central is to be told of the client: what it is doing,
    /// whether it has been idle for [`AWAY_AFTER_MS`], and the table it may
    /// name, which the bridge sends only while the player shares it and the
    /// push socket said Central takes one. Central hears a report only on an
    /// open push socket and forgets it with the socket, so the client says it
    /// after each dial and whenever it changes.
    #[must_use]
    pub fn report(&self) -> (Option<Doing>, bool, Option<central_api::presence::Table>) {
        (self.doing, self.idle, self.shared.clone())
    }

    /// Baylee Central keeps this account's choice: until it has said it
    /// ([`Self::heard_choice`]), the game gateway is told `invisible`.
    pub fn await_choice(&mut self) -> Vec<Effect> {
        if self.unheard {
            return Vec::new();
        }
        self.unheard = true;
        self.presence_effects()
    }

    /// Baylee Central said the account's choice (`None`: a Central from
    /// before the status, which keeps none, so this device's stands).
    pub fn heard_choice(&mut self, choice: Option<Choice>) -> Vec<Effect> {
        let choice = choice.unwrap_or(self.choice);
        if !self.unheard && choice == self.choice {
            return Vec::new();
        }
        self.unheard = false;
        self.keep_choice(choice);
        self.presence_effects()
    }

    /// Baylee Central refused a choice: the one before it, `was`, stands.
    pub fn choice_refused(&mut self, was: Choice, terms: bool) -> Vec<Effect> {
        self.keep_choice(was);
        let mut out = self.presence_effects();
        out.push(toast(
            if terms {
                ChatPhrase::ToastStatusTerms
            } else {
                ChatPhrase::ToastStatusRefused
            },
            Vec::new(),
        ));
        out
    }

    fn keep_choice(&mut self, choice: Choice) {
        if self.choice != choice || self.state.choice != Some(choice) {
            self.choice = choice;
            self.state.choice = Some(choice);
            self.dirty = true;
        }
    }

    /// Whether the player owes the table a decision (§10.6): what arrives
    /// meanwhile stays quiet.
    pub fn set_deciding(&mut self, deciding: bool) {
        self.deciding = deciding;
    }

    /// Whether what a notice is about is done with: read, answered or taken
    /// back, here or on another device. The one place that says so, for the
    /// lane and everything else that lists notices.
    #[must_use]
    pub fn settled(&self, about: &About) -> bool {
        match about {
            About::Chat(conv) => self.in_front(conv) || !self.waiting().any(|c| c.id == *conv),
            About::FriendRequest(tag) => !self.contacts.incoming.iter().any(|p| p.tag == *tag),
            About::GroupInvite(id) => !self
                .contacts
                .group_invites
                .iter()
                .any(|invite| invite.group == *id),
            About::TableInvite(id) => !self.contacts.invites.iter().any(|i| i.id == *id),
            About::People
            | About::Devices
            | About::MyTable
            | About::Ranked
            | About::Update
            | About::Answer
            | About::Trouble => false,
        }
    }

    /// Whether `conv` is the chat that stands open on the screen.
    fn in_front(&self, conv: &ConvId) -> bool {
        self.panel_open && self.in_view != InView::Covered && self.active.as_ref() == Some(conv)
    }

    /// Whether what arrives in `conv` now is read as it arrives.
    fn being_read(&self, conv: &ConvId) -> bool {
        self.focused && self.in_view == InView::Read && self.in_front(conv)
    }

    /// Raises a notice of `kind`, as loud as the player set it. Do not
    /// disturb leaves it to the list and the counts.
    fn raise(&self, kind: Kind, notice: ChatToast, out: &mut Vec<Effect>) {
        let level = self.prefs.notices.of(kind);
        if self.quiet || !level.shows() {
            return;
        }
        out.push(Effect::Toast(notice));
        if level.sounds() {
            out.push(Effect::Sound(ChatCue::FriendRequest));
        }
    }

    /// Whether the window has the focus (notifications, §10.6).
    pub fn set_focus(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// The credential store's entry for this device.
    #[must_use]
    pub fn secret_slot(&self) -> SecretSlot {
        SecretSlot::new(&self.me.tag, &self.me.gateway)
    }

    /// Seals the state if it changed and sends what waits to be sealed (a
    /// call without entropy — the clock, the link, the table — only marks
    /// them; [`Social::wants_entropy`] says when to call this).
    pub fn flush(&mut self, now_ms: u64, rng: &mut dyn Entropy) -> Vec<Effect> {
        self.last_now = self.last_now.max(now_ms);
        let mut out = std::mem::take(&mut self.queued);
        self.pump(now_ms, rng, &mut out);
        self.flush_into(&mut out, rng);
        self.ack(&mut out);
        out
    }

    // -----------------------------------------------------------------
    // Inputs.
    // -----------------------------------------------------------------

    /// An HTTP answer for a request this machine asked for.
    #[allow(clippy::too_many_lines)] // one arm per request, read top to bottom
    fn on_http_in_scope(
        &mut self,
        tag: HttpTag,
        status: u16,
        body: &[u8],
        now_ms: u64,
        rng: &mut dyn Entropy,
    ) -> Vec<Effect> {
        let mut out = Vec::new();
        self.last_now = self.last_now.max(now_ms);
        let ok = (200..300).contains(&status);
        match tag {
            HttpTag::RegisterDevice => {
                self.registering = false;
                match status {
                    200 | 201 => {
                        self.state.registered = true;
                        self.dirty = true;
                        out.push(Effect::Dial);
                    }
                    409 => out.push(toast(ChatPhrase::ToastTooManyDevices, vec![])),
                    429 => self.retry_register_at = Some(now_ms + BACKOFF_MS),
                    _ => out.push(toast(ChatPhrase::ToastRegisterFailed, vec![])),
                }
            }
            HttpTag::OwnDevices => {
                if let Ok(list) = serde_json::from_slice::<DeviceList>(body) {
                    let me = self.device.device_id().to_string();
                    self.own_devices = list
                        .devices
                        .into_iter()
                        .map(|d| DeviceRow {
                            this: d.id == me,
                            id: d.id,
                            label: super::text::clean_name(&d.label),
                            added_at: d.added_at,
                            seen_at: d.seen_at,
                        })
                        .collect();
                }
            }
            HttpTag::Keys(tags) | HttpTag::GameKeys(tags) => {
                for tag in &tags {
                    self.fetching.remove(tag);
                }
                if ok {
                    let answer = serde_json::from_slice::<KeysAnswer>(body)
                        .unwrap_or(KeysAnswer { keys: Vec::new() });
                    let mut invalid = Vec::new();
                    let mut counts = BTreeMap::new();
                    for account in &answer.keys {
                        *counts.entry(&account.tag).or_insert(0_usize) += 1;
                    }
                    for account in &answer.keys {
                        if !tags.contains(&account.tag) {
                            continue;
                        }
                        if counts.get(&account.tag) != Some(&1) {
                            invalid.push(account.tag.clone());
                            continue;
                        }
                        let diff = self.state.keys.take(account, now_ms);
                        self.step(Step::KeysTaken {
                            game: self.game_keys_active,
                            own: diff.tag == self.me.tag,
                            devices: account.devices.len(),
                            added: diff.added.len(),
                            removed: diff.removed.len(),
                            refused: diff.refused,
                        });
                        if diff.refused == 0 {
                            self.stale.remove(&account.tag);
                        } else {
                            invalid.push(account.tag.clone());
                        }
                        self.dirty = true;
                        self.keys_diff(&diff, now_ms, &mut out);
                    }
                    let answered: BTreeSet<&String> = answer.keys.iter().map(|k| &k.tag).collect();
                    let mut refused: Vec<String> = tags
                        .iter()
                        .filter(|t| !answered.contains(t))
                        .cloned()
                        .collect();
                    refused.extend(invalid);
                    self.keys_refused(&refused, now_ms);
                } else {
                    self.step(Step::KeysFailed {
                        game: self.game_keys_active,
                        status,
                    });
                    // A refused fetch (429 and the like): the sends waiting
                    // on it go again on the next tick.
                    for p in &mut self.outbox {
                        if p.wait == Wait::Keys
                            && (!self.account_transport
                                || scope::game(&p.key.conv) == self.game_keys_active)
                        {
                            p.wait = Wait::RetryAt(now_ms + RATE_RETRY_MS);
                        }
                    }
                }
                self.retry_held(now_ms, rng, &mut out);
                self.pump(now_ms, rng, &mut out);
            }
            HttpTag::AddFriend(handle) => match status {
                200 | 201 => self.asked_out(&handle, body),
                409 => {}
                404 => out.push(toast(ChatPhrase::ToastNoSuchPlayer, vec![handle])),
                429 => out.push(toast(ChatPhrase::ToastSlowDown, vec![])),
                _ => out.push(toast(ChatPhrase::ToastRefused, vec![])),
            },
            HttpTag::TableInvite(tag) => {
                if ok {
                    #[derive(Deserialize)]
                    struct Id {
                        id: String,
                    }
                    let person = self.person_of(&tag);
                    if let Ok(Id { id }) = serde_json::from_slice::<Id>(body) {
                        self.sent_invites.insert(id, person.clone());
                    }
                    self.tell_the_inviter(ChatPhrase::Invited, person.handle, now_ms, &mut out);
                } else {
                    out.push(refusal_toast(status));
                }
            }
            HttpTag::RemoveDevice(id) => {
                if ok && id == self.device.device_id() {
                    self.forget_device(&mut out);
                } else if ok {
                    self.own_devices.retain(|d| d.id != id);
                } else {
                    out.push(refusal_toast(status));
                }
            }
            HttpTag::PruneDevice(id) => {
                // Gone (or gone already, `404`) or refused: either way the
                // account's devices there are fetched again once the last
                // answer is in, and a send that still cannot go fails then
                // (`pump_scope`).
                self.this_run.pruning.remove(&id);
                if self.this_run.pruning.is_empty() {
                    self.stale.insert(self.me.tag.clone());
                }
                self.pump(now_ms, rng, &mut out);
            }
            HttpTag::Report(_) => out.push(if ok {
                toast(ChatPhrase::ToastReported, vec![])
            } else {
                refusal_toast(status)
            }),
            HttpTag::Lookup(_)
            | HttpTag::Friendship(_)
            | HttpTag::Settings
            | HttpTag::Group
            | HttpTag::AnswerInvite(_) => {
                if !ok {
                    out.push(refusal_toast(status));
                }
            }
        }
        self.finish(&mut out, rng);
        out
    }

    /// A frame from the social socket.
    #[allow(clippy::too_many_lines)] // one arm per frame, read top to bottom
    fn on_frame_in_scope(
        &mut self,
        frame: Down,
        now_ms: u64,
        rng: &mut dyn Entropy,
    ) -> Vec<Effect> {
        let mut out = Vec::new();
        if self.held_paused {
            return out;
        }
        self.last_now = self.last_now.max(now_ms);
        match frame {
            Down::Welcome {
                tag,
                handle,
                device,
                guest,
            } => {
                if device == self.device.device_id() && tag == self.me.tag {
                    self.link = Link::Welcomed;
                    self.me.handle = super::text::clean_name(&handle);
                    self.me.guest = guest;
                    let me = self.me.tag.clone();
                    self.request_keys(&[me], &mut out);
                    out.push(http(
                        HttpTag::OwnDevices,
                        Method::Get,
                        "/social/devices".into(),
                        None,
                    ));
                    for p in &mut self.outbox {
                        if p.wait == Wait::Link || p.wait == Wait::Answer {
                            p.wait = Wait::Keys;
                        }
                    }
                    self.pump(now_ms, rng, &mut out);
                }
            }
            Down::Snapshot(snapshot) => {
                self.contacts = Contacts::from_snapshot(&snapshot, now_ms);
                let live: BTreeSet<String> =
                    snapshot.tables.iter().map(|t| t.conv.clone()).collect();
                for table in &snapshot.tables {
                    if let Ok(id) = table.conv.parse::<Conv>() {
                        self.table_members(&id, &table.members, now_ms);
                    }
                }
                for conv in &mut self.convs {
                    let table = matches!(conv.kind(), ConvKind::Table | ConvKind::Team);
                    if table && conv.ended_at.is_none() && !live.contains(&conv.id.to_string()) {
                        conv.ended_at = Some(now_ms);
                    }
                }
                for group in &snapshot.groups {
                    if let Ok(id) = format!("grp:{}", group.id).parse::<Conv>()
                        && let Some(conv) = self.convs.iter_mut().find(|c| c.id == id)
                    {
                        conv.title = super::text::clean_name(&group.name);
                        conv.members = group.members.iter().map(|m| m.person.clone()).collect();
                    }
                }
                self.refresh_candidates();
            }
            Down::Msg {
                seq,
                at,
                conv,
                mut from,
                sealed,
            } => {
                from.handle = super::text::clean_name(&from.handle);
                self.receive(
                    Held {
                        legacy_member: false,
                        retained: false,
                        seq,
                        at,
                        conv,
                        from,
                        sealed,
                    },
                    false,
                    now_ms,
                    rng,
                    &mut out,
                );
            }
            Down::Global { id, at, from, body } => {
                let person = Person {
                    tag: from.tag,
                    handle: from.handle,
                    guest: from.guest,
                };
                self.receive_global(&id, at, person, &body, now_ms, rng, &mut out);
            }
            Down::Sent { req, id, at } => self.sent(req, &id, at, rng, &mut out),
            Down::Refused {
                req: Some(req),
                why,
                ..
            } => self.refused(req, why, now_ms, rng, &mut out),
            Down::Refused { req: None, why, .. } => match why {
                Why::Device => {
                    self.state.registered = false;
                    self.dirty = true;
                    self.link = Link::Down;
                    out.push(Effect::Hang);
                    self.register(&mut out);
                }
                Why::Protocol | Why::Off => {
                    self.link = Link::Stopped;
                    out.push(Effect::Hang);
                }
                _ => {}
            },
            Down::Presence { tag, presence } => {
                let was = self.contacts.friend(&tag).map(|f| f.presence.status);
                let online = presence.status != Shown::Offline;
                self.contacts.set_presence(&tag, presence);
                if was == Some(Shown::Offline) && online {
                    let name = self.shown_name(&self.person_of(&tag));
                    let news = notice(About::People, ChatPhrase::ToastOnline, vec![name]);
                    self.raise(Kind::FriendOnline, news, &mut out);
                }
            }
            Down::Friend {
                event,
                person,
                presence,
            } => {
                let was_outgoing = self.contacts.outgoing.iter().any(|p| p.tag == person.tag);
                self.contacts.friend_event(event, &person, presence, now_ms);
                let name = self.shown_name(&person);
                match event {
                    FriendEvent::RequestIn => {
                        let tag = person.tag.clone();
                        let asks = ChatToast {
                            actions: vec![
                                (ToastButton::Accept, Intent::Accept { tag: tag.clone() }),
                                (ToastButton::Decline, Intent::Decline { tag: tag.clone() }),
                            ],
                            until_answered: true,
                            ..notice(
                                About::FriendRequest(tag),
                                ChatPhrase::ToastFriendRequest,
                                vec![name],
                            )
                        };
                        self.raise(Kind::FriendRequests, asks, &mut out);
                    }
                    FriendEvent::Accepted if was_outgoing => {
                        let news =
                            notice(About::People, ChatPhrase::ToastFriendAccepted, vec![name]);
                        self.raise(Kind::FriendRequests, news, &mut out);
                    }
                    _ => {}
                }
                self.refresh_candidates();
            }
            Down::Group {
                event,
                group,
                inviter,
            } => {
                let invited = event == GroupEvent::Invited;
                self.contacts
                    .group_event(event, &group, inviter.as_ref(), now_ms);
                if let Ok(id) = format!("grp:{}", group.id).parse::<Conv>() {
                    match event {
                        GroupEvent::Joined | GroupEvent::Updated => {
                            let conv = self.conv_entry(&id, now_ms);
                            conv.title = super::text::clean_name(&group.name);
                            conv.members = group.members.iter().map(|m| m.person.clone()).collect();
                            conv.ended_at = None;
                        }
                        GroupEvent::Left | GroupEvent::Deleted => {
                            if let Some(conv) = self.convs.iter_mut().find(|c| c.id == id) {
                                conv.ended_at = Some(now_ms);
                                conv.members.clear();
                            }
                        }
                        _ => {}
                    }
                }
                if invited {
                    let id = group.id.clone();
                    let asks = ChatToast {
                        actions: vec![
                            (ToastButton::Accept, Intent::JoinGroup { id: id.clone() }),
                            (
                                ToastButton::Decline,
                                Intent::DeclineGroup { id: id.clone() },
                            ),
                        ],
                        until_answered: true,
                        ..notice(
                            About::GroupInvite(id),
                            ChatPhrase::ToastGroupInvited,
                            vec![super::text::clean_name(&group.name)],
                        )
                    };
                    self.raise(Kind::Invitations, asks, &mut out);
                }
                self.refresh_candidates();
            }
            Down::Members { conv, members } => {
                if let Ok(id) = conv.parse::<Conv>() {
                    self.table_members(&id, &members, now_ms);
                }
                self.refresh_candidates();
            }
            Down::KeysChanged { tag } => {
                if tag == self.me.tag || self.state.keys.has(&tag) {
                    self.request_keys(&[tag], &mut out);
                }
            }
            Down::Invite(invite) => self.invite(HeldInvite::table(invite, now_ms), &mut out),
            Down::DraftInvite(invite) => self.invite(HeldInvite::draft(invite, now_ms), &mut out),
            Down::InviteGone { id, answer } => {
                self.contacts.invites.retain(|i| i.id != id);
                if let Some(person) = self.sent_invites.remove(&id)
                    && answer == Some(baylee_protocol::social::InviteAnswer::Declined)
                {
                    let handle = person.handle;
                    self.tell_the_inviter(ChatPhrase::InviteDeclined, handle, now_ms, &mut out);
                }
            }
            Down::Notice { conv, notice } => {
                if let Ok(id) = conv.parse::<Conv>() {
                    let (phrase, args) = match notice {
                        Notice::MemberJoined { person } => {
                            (ChatPhrase::MemberJoined, vec![person.handle])
                        }
                        Notice::MemberLeft { person } => {
                            (ChatPhrase::MemberLeft, vec![person.handle])
                        }
                        Notice::Renamed { name } => (ChatPhrase::GroupRenamed, vec![name]),
                        Notice::OwnerNow { person } => (ChatPhrase::OwnerNow, vec![person.handle]),
                    };
                    let args = args.iter().map(|a| super::text::clean_name(a)).collect();
                    let key = self.local_key(&id);
                    self.conv_entry(&id, now_ms).insert(ChatLine {
                        key,
                        at: now_ms,
                        kind: LineKind::Server { phrase, args },
                        state: LineState::Final,
                        hidden: false,
                        mentions_me: false,
                        failure: None,
                    });
                }
            }
        }
        self.finish(&mut out, rng);
        out
    }

    /// The socket went up or down, or its ticket was refused.
    pub fn on_link(&mut self, link: SocialLink, now_ms: u64) -> Vec<Effect> {
        let mut out = Vec::new();
        self.last_now = self.last_now.max(now_ms);
        match link {
            SocialLink::Up => {
                if self.link != Link::Stopped {
                    self.link = Link::Up;
                    out.push(Effect::Up(Up::Hello {
                        device: self.device.device_id().to_string(),
                        presence: self.presence_set(),
                    }));
                }
            }
            SocialLink::Down => {
                if self.link != Link::Stopped {
                    self.link = Link::Down;
                }
                for p in &mut self.outbox {
                    if p.wait == Wait::Answer {
                        p.wait = Wait::Link;
                    }
                }
                // A delivery not acked is delivered again after reconnecting.
                self.held.clear();
                self.high = self.acked;
            }
            SocialLink::Refused => self.link = Link::Stopped,
        }
        self.bump();
        out
    }

    /// The table the player is at, or none (§10.2). Leaving a table where a
    /// game ran while this player sat at it takes its people into the
    /// recent players, newest first; a waiting room left before its game
    /// began takes nobody (owner, 02.12.2026).
    pub fn on_table(&mut self, table: Option<TableContext>) -> Vec<Effect> {
        if self.table == table {
            return Vec::new();
        }
        let left = self
            .table
            .as_ref()
            .is_some_and(|old| table.as_ref().is_none_or(|t| t.game != old.game));
        if left
            && std::mem::take(&mut self.played_here)
            && let Some(old) = &self.table
        {
            let me = self.me.tag.clone();
            let people: Vec<(String, String, bool)> = old
                .people(&me)
                .filter_map(|s| s.tag().map(|t| (t.to_string(), s.handle.clone(), s.guest)))
                .collect();
            for (tag, handle, guest) in people {
                self.state.recent.retain(|r| r.tag != tag);
                self.state.recent.insert(
                    0,
                    RecentPlayer {
                        tag,
                        handle,
                        at: self.last_now,
                        guest,
                        played: true,
                    },
                );
            }
            self.state.recent.truncate(RECENT_KEPT);
            self.dirty = true;
        }
        if left {
            self.played_here = false;
        }
        if table.as_ref().is_some_and(|t| t.playing && !t.watching) {
            self.played_here = true;
        }
        if let Some(new) = &table {
            let table_conv = new.table_conv();
            if let Some(conv) = table_conv {
                self.conv_entry(&conv, 0).ended_at = None;
                if matches!(self.composer.target(), Target::Sticky | Target::Global) {
                    self.composer.set_target(Target::Table);
                }
            }
            if let Some(team) = new.team_conv() {
                self.conv_entry(&team, 0).ended_at = None;
            }
        }
        self.table = table;
        self.note_the_table();
        self.refresh_candidates();
        self.bump();
        Vec::new()
    }

    /// The clock: auto-away after ten idle minutes and back on input,
    /// sends refused for their rate, a registration that waits, invites
    /// that lapse, table conversations past their hour.
    pub fn tick(&mut self, now_ms: u64, idle_ms: u64) -> Vec<Effect> {
        let mut out = Vec::new();
        self.last_now = self.last_now.max(now_ms);
        let idle = idle_ms >= AWAY_AFTER_MS;
        if idle != self.idle {
            let before = self.status();
            self.idle = idle;
            if self.status() != before {
                out.extend(self.presence_effects());
            }
        }
        if self.retry_register_at.is_some_and(|at| at <= now_ms) {
            self.retry_register_at = None;
            self.register(&mut out);
        }
        if !self.contacts.expire_invites(now_ms).is_empty() {
            self.bump();
        }
        let due = self
            .outbox
            .iter()
            .any(|p| matches!(p.wait, Wait::RetryAt(at) if at <= now_ms));
        if due {
            for p in &mut self.outbox {
                if matches!(p.wait, Wait::RetryAt(at) if at <= now_ms) {
                    p.wait = Wait::Keys;
                }
            }
            // Sealing needs entropy: the next call that has it sends them.
            self.bump();
        }
        out
    }

    /// Whether sends wait to be sealed; the client then calls
    /// [`Social::flush`] (or any call with entropy) soon.
    #[must_use]
    pub fn wants_entropy(&self) -> bool {
        self.dirty || self.outbox.iter().any(|p| p.wait == Wait::Keys)
    }

    /// What the player asked for.
    fn act_in_scope(&mut self, intent: Intent, now_ms: u64, rng: &mut dyn Entropy) -> Vec<Effect> {
        let mut out = Vec::new();
        self.last_now = self.last_now.max(now_ms);
        self.intent(intent, now_ms, rng, &mut out);
        self.finish(&mut out, rng);
        out
    }

    /// A key for the open composer; Enter with something typed submits.
    fn key_in_scope(
        &mut self,
        key: ComposerKey,
        now_ms: u64,
        rng: &mut dyn Entropy,
    ) -> (ComposerOutcome, Vec<Effect>) {
        self.last_now = self.last_now.max(now_ms);
        let ctx = self.compose_context();
        let outcome = self.composer.key(key, &ctx);
        let mut out = Vec::new();
        match &outcome {
            ComposerOutcome::Submit => self.submit(now_ms, rng, &mut out),
            ComposerOutcome::Close => {
                if let Some(active) = self.active.clone() {
                    self.composer.stash_draft(&active);
                }
            }
            _ => {}
        }
        self.finish(&mut out, rng);
        (outcome, out)
    }

    /// Opens the composer: `/` with `/` typed, `R` with `/r <last> `
    /// typed, Ctrl/Cmd+Enter empty (§12.1).
    pub fn open_composer(&mut self, prefix: &str) {
        let prefix = if prefix == "/r" {
            match self.last_whisperer() {
                Some(person) => format!("/r {} ", person.handle),
                None => "/r ".to_string(),
            }
        } else {
            prefix.to_string()
        };
        self.composer.open_with(&prefix);
        self.bump();
    }

    /// A right-pressed card while the composer has the caret (§11.9); a
    /// hint to show, when there is one.
    pub fn insert_card(&mut self, card: LinkedCard) -> Option<ChatPhrase> {
        let hint = self.composer.insert_card(card);
        self.bump();
        hint
    }

    /// The cards `#` offers here: at a table `refs::candidates` (which
    /// offers nothing [`crate::bugreport::refs::zone_of`] would not), then
    /// the pool; elsewhere the pool.
    pub fn set_card_candidates(&mut self, cards: Vec<CardRef>) {
        self.card_candidates = cards;
        self.refresh_candidates();
    }

    // -----------------------------------------------------------------
    // What the client draws.
    // -----------------------------------------------------------------

    /// Bumps on any visible change (the client's rebuild guard).
    #[must_use]
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// This device's id.
    #[must_use]
    pub fn device_id(&self) -> &str {
        self.device.device_id()
    }

    /// This account.
    #[must_use]
    pub fn me(&self) -> &Me {
        &self.me
    }

    /// The friends drawer's sections.
    #[must_use]
    pub fn friends(&self) -> FriendsView<'_> {
        self.contacts.view()
    }

    /// The social graph.
    #[must_use]
    pub fn contacts(&self) -> &Contacts {
        &self.contacts
    }

    /// The tabs, in tab order: Table and Team first, then the others as
    /// they opened. Closed tabs are left out.
    #[must_use]
    pub fn conversations(&self) -> &[Conversation] {
        &self.convs
    }

    /// One conversation.
    #[must_use]
    pub fn conversation(&self, id: &ConvId) -> Option<&Conversation> {
        self.convs.iter().find(|c| c.id == *id)
    }

    /// Who wrote the message that raised `toast` and what the toast shows
    /// of it ([`Body::preview`]): `None` without such a line, once it is
    /// gone from memory, when it is hidden (an ignored sender) or mine.
    #[must_use]
    pub fn toast_line(&self, toast: &ChatToast) -> Option<(Person, Body)> {
        let key = toast.line.as_ref()?;
        let line = self.conversation(&key.conv)?.line(&key.id)?;
        match &line.kind {
            LineKind::Message { from, mine, body } if !*mine && !line.hidden => {
                Some((from.clone(), body.preview()))
            }
            _ => None,
        }
    }

    /// The All tab: the latest `limit` lines of every conversation, in
    /// order.
    #[must_use]
    pub fn all_lines(&self, limit: usize) -> Vec<(&ConvId, &ChatLine)> {
        let mut lines: Vec<(&ConvId, &ChatLine)> = self
            .convs
            .iter()
            .flat_map(|c| c.lines.iter().map(move |l| (&c.id, l)))
            .collect();
        lines.sort_by(|a, b| (a.1.at, &a.1.key.id).cmp(&(b.1.at, &b.1.key.id)));
        let skip = lines.len().saturating_sub(limit);
        lines.split_off(skip)
    }

    /// The lines `filter` admits, of every conversation, oldest first, the
    /// latest `limit` (the chat window's tabs, §3; the log's lines are the
    /// renderer's and are merged there).
    #[must_use]
    pub fn lines_where(
        &self,
        filter: &super::TabFilter,
        limit: usize,
    ) -> Vec<(&ConvId, &ChatLine)> {
        self.search_where(filter, limit, "")
    }

    /// Search the decrypted in-memory history, before applying the display
    /// limit. No searches are sent to the server or stored in preferences.
    #[must_use]
    pub fn search_where(
        &self,
        filter: &super::TabFilter,
        limit: usize,
        query: &str,
    ) -> Vec<(&ConvId, &ChatLine)> {
        self.lines_of(
            |c| filter.admits_conv(&c.id) && self.is_current(&c.id),
            |id, l| filter.admits(id, l),
            limit,
            query,
        )
    }

    /// The latest `limit` lines of the conversations `of` takes, oldest
    /// first, that `admits` and `query` let through.
    fn lines_of(
        &self,
        of: impl Fn(&Conversation) -> bool,
        admits: impl Fn(&ConvId, &ChatLine) -> bool,
        limit: usize,
        query: &str,
    ) -> Vec<(&ConvId, &ChatLine)> {
        let needle = query.trim().to_lowercase();
        let (admits, needle) = (&admits, &needle);
        let mut lines: Vec<(&ConvId, &ChatLine)> = self
            .convs
            .iter()
            .filter(|c| of(c))
            .flat_map(|c| {
                c.lines
                    .iter()
                    .filter(|l| admits(&c.id, l))
                    .filter(|l| needle.is_empty() || (!l.hidden && matches!(
                        &l.kind, super::LineKind::Message { from, body, .. }
                        if body.text.to_lowercase().contains(needle.as_str())
                            || from.handle.to_lowercase().contains(needle.as_str())
                            || self.shown_name(from).to_lowercase().contains(needle.as_str())
                    )))
                    .map(move |l| (&c.id, l))
            })
            .collect();
        lines.sort_by(|a, b| (a.1.at, &a.1.key.id).cmp(&(b.1.at, &b.1.key.id)));
        let skip = lines.len().saturating_sub(limit);
        lines.split_off(skip)
    }

    /// Says how much of the open conversation the player has before them.
    pub fn set_in_view(&mut self, in_view: InView) {
        self.in_view = in_view;
    }

    /// Unread lines of the conversations `filter` admits that are not
    /// muted, and whether a whisper or a mention of this player is among
    /// them (the tab's pill turns rose, §3.2).
    #[must_use]
    pub fn unread_where(&self, filter: &super::TabFilter) -> (u32, bool) {
        let mut count = 0;
        let mut urgent = false;
        for conv in self.waiting().filter(|c| filter.admits_conv(&c.id)) {
            count += conv.unread;
            urgent |=
                matches!(conv.id, Conv::Dm { .. }) || conv.unread_lines().any(|l| l.mentions_me);
        }
        (count, urgent)
    }

    /// The conversations with something unread that counts: not the muted
    /// ones, and of the tables only the current one.
    pub fn waiting(&self) -> impl Iterator<Item = &Conversation> {
        self.convs
            .iter()
            .filter(|c| c.unread > 0 && !c.muted && self.is_current(&c.id))
    }

    /// The last player who whispered this one (`/r`'s partner), by tag.
    #[must_use]
    pub fn last_whisper_partner(&self) -> Option<&str> {
        self.state.last_whisper.as_deref()
    }

    /// The person a tag names, as far as this machine knows them.
    #[must_use]
    pub fn person(&self, tag: &str) -> Person {
        self.person_of(tag)
    }

    /// The draft the player waits in, while it has a free chair and its
    /// gateway takes invites to it.
    pub fn on_draft(&mut self, draft: Option<String>) {
        if self.draft != draft {
            self.draft = draft;
            self.bump();
        }
    }

    /// The draft last told by [`Self::on_draft`].
    #[must_use]
    pub fn draft(&self) -> Option<&str> {
        self.draft.as_deref()
    }

    /// Whether a friend can be invited to where the player sits.
    #[must_use]
    pub fn has_a_chair_to_offer(&self) -> bool {
        self.draft.is_some() || self.table.as_ref().is_some_and(|table| !table.watching)
    }

    /// What became of an invite: a line in the table's chat, and a notice
    /// where the player waits in a draft, which has none.
    fn tell_the_inviter(
        &mut self,
        phrase: ChatPhrase,
        handle: String,
        now_ms: u64,
        out: &mut Vec<Effect>,
    ) {
        if let Some(conv) = self.table.as_ref().and_then(TableContext::table_conv) {
            self.notice(&conv, phrase, vec![handle], now_ms);
        } else if self.draft.is_some() {
            out.push(Effect::Toast(notice(About::Answer, phrase, vec![handle])));
        }
    }

    /// The table the player is at, as the client last said.
    #[must_use]
    pub fn table(&self) -> Option<&TableContext> {
        self.table.as_ref()
    }

    /// Unread lines of every conversation not muted.
    #[must_use]
    pub fn unread_total(&self) -> u32 {
        self.convs
            .iter()
            .filter(|c| !c.muted)
            .map(|c| c.unread)
            .sum()
    }

    /// The composer.
    #[must_use]
    pub fn composer(&self) -> &Composer {
        &self.composer
    }

    /// The composer, to type into.
    pub fn composer_mut(&mut self) -> &mut Composer {
        self.bump();
        &mut self.composer
    }

    /// What Tab cycles through and `/w` completes, here.
    #[must_use]
    pub fn compose_context(&self) -> ComposeContext {
        let mut targets = Vec::new();
        if let Some(table) = &self.table {
            if table.table_conv().is_some() {
                targets.push(Target::Table);
            }
            if table.team_conv().is_some() {
                targets.push(Target::Team);
            }
        }
        let mut recent: Vec<&Conversation> = self.convs.iter().filter(|c| c.open).collect();
        recent.sort_by_key(|c| std::cmp::Reverse(c.lines.last().map_or(0, |l| l.at)));
        for conv in &recent {
            if let Some(partner) = conv.id.partner(&self.me.tag) {
                targets.push(Target::Whisper(self.person_of(partner).handle));
            }
        }
        for conv in &recent {
            if let Conv::Group { id } = &conv.id
                && let Some(n) = self.contacts.groups.iter().position(|g| g.id == *id)
                && n < 9
            {
                targets.push(Target::Group(GroupRef::Number(n as u8 + 1)));
            }
        }
        let mut names: Vec<String> = self.known_people().into_iter().map(|p| p.handle).collect();
        names.dedup();
        ComposeContext { targets, names }
    }

    /// The conversation a target writes to here, if any.
    #[must_use]
    pub fn target_conv(&self, target: &Target) -> Option<ConvId> {
        self.resolve(target).ok()
    }

    fn safety_pair(&self, tag: &str) -> Option<(&ContactKeys, &ContactKeys, bool)> {
        let keys = self.display_keys();
        let mine = keys.get(&self.me.tag)?;
        let theirs = keys.get(tag)?;
        let verified = theirs.verified() && self.confirmed_keyset(tag, theirs);
        Some((mine, theirs, verified))
    }

    /// The lock indicator needs the same check as the safety sheet, but
    /// should never compute the two numerical fingerprints on each frame.
    /// Re-evaluate the current key set instead of caching a trust decision.
    #[must_use]
    pub fn safety_verified(&self, tag: &str) -> bool {
        self.safety_pair(tag)
            .is_some_and(|(_, _, verified)| verified)
    }

    /// A contact's safety number, when both accounts' keys are known.
    #[must_use]
    pub fn safety(&self, tag: &str) -> Option<SafetyView> {
        let (mine, theirs, verified) = self.safety_pair(tag)?;
        let digits = baylee_seal::safety_number((&self.me.tag, &mine.iks()), (tag, &theirs.iks()));
        Some(SafetyView {
            expected: theirs.public_keys(),
            groups: digits
                .as_bytes()
                .chunks(5)
                .map(|c| String::from_utf8_lossy(c).into_owned())
                .collect(),
            verified,
            devices: theirs
                .devices
                .iter()
                .map(|d| (d.label.clone(), d.added_at))
                .collect(),
        })
    }

    /// A contact's keys, as cached.
    #[must_use]
    pub fn contact_keys(&self, tag: &str) -> Option<&ContactKeys> {
        self.display_keys().get(tag)
    }

    /// Restrict own-account encryption recipients to public keys authenticated by
    /// the Central archive. Call before publishing startup/network effects; never
    /// construct this whitelist from a gateway directory. Missing current keys or
    /// any unlisted own device block sends, including after a verification click.
    /// At the game gateway every own device but this identity is asked to go
    /// ([`HttpTag::PruneDevice`]); a send the whitelist still stops fails
    /// visibly rather than waiting.
    pub fn trust_own_devices(&mut self, mut keys: Vec<([u8; 32], [u8; 32])>) {
        keys.sort_unstable();
        keys.dedup();
        self.trusted_own_devices = Some(keys);
    }

    /// The game gateway turned this identity's registration away because the
    /// account holds as many devices as it may: its own devices there are
    /// fetched again, so those that are not this identity go
    /// ([`HttpTag::PruneDevice`]) and the next registration finds room. For a
    /// Central account only; otherwise nothing.
    pub fn recheck_own_game_devices(&mut self, now_ms: u64, rng: &mut dyn Entropy) -> Vec<Effect> {
        let mut out = Vec::new();
        if !self.account_transport || self.trusted_own_devices.is_none() {
            return out;
        }
        self.last_now = self.last_now.max(now_ms);
        self.select_key_scope(true);
        let me = self.me.tag.clone();
        self.stale.insert(me.clone());
        self.request_keys(&[me], &mut out);
        self.select_key_scope(false);
        self.finish(&mut out, rng);
        out
    }

    /// This account's devices (Settings → Chat & privacy).
    #[must_use]
    pub fn own_devices(&self) -> &[DeviceRow] {
        &self.own_devices
    }

    /// What the encryption notice says about this device.
    #[must_use]
    pub fn encryption_note(&self) -> NoteState {
        NoteState {
            seen: self.prefs.notice_seen,
            home: self.key_home,
            keep_days: if self.me.guest {
                baylee_protocol::social::GUEST_KEEP_DAYS
            } else {
                self.keep_days
            },
        }
    }

    /// The status a game gateway is told: `invisible` for a choice of
    /// offline and while Baylee Central has not said the choice, `away` for
    /// a choice of away or ten idle minutes, else `online`. Never do not
    /// disturb, which is this device's own ([`Self::quiet`]).
    #[must_use]
    pub fn status(&self) -> Status {
        if self.unheard || self.choice == Choice::Offline {
            Status::Invisible
        } else if self.choice == Choice::Afk || self.idle {
            Status::Away
        } else {
            Status::Online
        }
    }

    /// How the player chose to be shown to friends.
    #[must_use]
    pub fn choice(&self) -> Choice {
        self.choice
    }

    /// Do not disturb: this device plays no chat sound and raises no passing
    /// toast. Friends are shown nothing of it.
    #[must_use]
    pub fn quiet(&self) -> bool {
        self.quiet
    }

    /// The device's chat settings.
    #[must_use]
    pub fn prefs(&self) -> &ChatPrefs {
        &self.prefs
    }

    /// Whether the socket is up and welcomed.
    #[must_use]
    pub fn online(&self) -> bool {
        self.link == Link::Welcomed
    }

    /// Whether the machine stopped dialling for good.
    #[must_use]
    pub fn stopped(&self) -> bool {
        self.link == Link::Stopped
    }

    /// The players sat with recently, newest first.
    #[must_use]
    pub fn recent_players(&self) -> &[RecentPlayer] {
        &self.state.recent
    }

    /// The local nickname of `tag`.
    #[must_use]
    pub fn nickname(&self, tag: &str) -> Option<&str> {
        self.state.nicknames.get(tag).map(String::as_str)
    }

    /// Whether `tag`'s lines are hidden on this device.
    #[must_use]
    pub fn is_ignored(&self, tag: &str) -> bool {
        self.state.ignored.contains(tag)
    }

    /// The open tab, and whether the panel is open.
    #[must_use]
    pub fn panel(&self) -> (bool, Option<&ConvId>) {
        (self.panel_open, self.active.as_ref())
    }

    /// The name a person is drawn by: the nickname, else the handle.
    #[must_use]
    pub fn shown_name(&self, person: &Person) -> String {
        self.state
            .nicknames
            .get(&person.tag)
            .cloned()
            .unwrap_or_else(|| person.handle.clone())
    }

    /// Who this conversation encrypts to: people and devices (§5.4).
    #[must_use]
    pub fn encrypted_to(&self, id: &ConvId) -> Option<(usize, usize)> {
        if *id == Conv::Global {
            return None;
        }
        let tags = self.members(id)?;
        let people = tags.iter().filter(|t| **t != self.me.tag).count();
        let devices = tags
            .iter()
            .filter_map(|t| self.keys_for_scope(scope::game(id)).get(t))
            .map(|k| {
                k.devices
                    .iter()
                    .filter(|d| d.id != self.device.device_id())
                    .count()
            })
            .sum();
        Some((people, devices))
    }

    // -----------------------------------------------------------------
    // Internals.
    // -----------------------------------------------------------------

    /// Notes a step for the client's log.
    fn step(&mut self, step: Step) {
        if self.steps.len() >= STEPS_KEPT {
            self.steps.pop_front();
        }
        self.steps.push_back(step);
    }

    /// The steps since the last time, oldest first, for the client's log.
    pub fn steps(&mut self) -> impl Iterator<Item = Step> + '_ {
        self.steps.drain(..)
    }

    fn bump(&mut self) {
        self.revision += 1;
    }

    /// A request to a recent player stands at once, before the server's own
    /// `RequestOut` arrives: the drawer stops offering them (owner,
    /// 02.12.2026: a sent request is not offered again until withdrawn).
    fn asked_out(&mut self, handle: &str, body: &[u8]) {
        #[derive(Deserialize)]
        struct Answer {
            state: String,
        }
        if !serde_json::from_slice::<Answer>(body).is_ok_and(|a| a.state == "pending") {
            return;
        }
        let Some(person) = self
            .state
            .recent
            .iter()
            .find(|r| r.handle == handle)
            .map(|r| Person {
                tag: r.tag.clone(),
                handle: r.handle.clone(),
                guest: r.guest,
            })
        else {
            return;
        };
        if !self.contacts.outgoing.iter().any(|p| p.tag == person.tag) {
            self.contacts.outgoing.push(person);
            self.bump();
        }
    }

    fn finish(&mut self, out: &mut Vec<Effect>, rng: &mut dyn Entropy) {
        out.append(&mut self.queued);
        self.pump(self.last_now, rng, out);
        self.flush_into(out, rng);
        self.ack(out);
        self.bump();
    }

    fn flush_into(&mut self, out: &mut Vec<Effect>, rng: &mut dyn Entropy) {
        if !self.removed {
            self.flush_tables(out, rng);
        }
        self.flush_state(out, rng);
    }

    /// The state file alone. The history is restored on a copy the
    /// account's archive is built from, which never holds the tables' notes.
    fn flush_state(&mut self, out: &mut Vec<Effect>, rng: &mut dyn Entropy) {
        if !self.dirty || self.removed {
            return;
        }
        // The persistent names always mean Personal and Game, regardless of which
        // input is currently being processed. Never persist the temporary swap.
        let game = self.game_keys_active;
        self.select_key_scope(false);
        let json = serde_json::to_vec(&self.state).map(Zeroizing::new);
        self.select_key_scope(game);
        let Ok(json) = json else {
            return;
        };
        if let Ok(sealed) = at_rest_seal(
            self.device.vault_key(),
            RestKind::State,
            STATE_FILE,
            &json,
            rng,
        ) {
            out.push(Effect::SaveState(sealed));
            self.dirty = false;
        }
    }

    fn register(&mut self, out: &mut Vec<Effect>) {
        if self.registering {
            return;
        }
        let Ok(public) = self.device.public(&self.me.tag) else {
            return;
        };
        self.registering = true;
        out.push(http(
            HttpTag::RegisterDevice,
            Method::Post,
            "/social/devices".into(),
            Some(serde_json::json!({
                "ik": url::encode(&public.ik),
                "dk": url::encode(&public.dk),
                "dsig": url::encode(&public.dsig),
                "label": device_label(),
            })),
        ));
    }

    fn presence_set(&self) -> PresenceSet {
        PresenceSet {
            status: self.status(),
            activity: self.activity,
        }
    }

    fn presence_effects(&mut self) -> Vec<Effect> {
        self.bump();
        if self.link == Link::Welcomed {
            vec![Effect::Up(Up::Presence(self.presence_set()))]
        } else {
            Vec::new()
        }
    }

    fn prune_seen(&mut self, now_ms: u64) {
        let floor = now_ms.saturating_sub(MAX_AGE_MS);
        self.state
            .seen
            .retain(|id, at| sealing::uuid_ms(id).unwrap_or(*at) >= floor || *at >= floor);
    }

    fn local_key(&mut self, conv: &ConvId) -> LineKey {
        self.next_local += 1;
        LineKey {
            conv: conv.clone(),
            id: format!("local-{}", self.next_local),
        }
    }

    /// The conversation `id`, made when it isn't there (and remembered in
    /// the state, so its history is found next time).
    fn conv_entry(&mut self, id: &ConvId, now_ms: u64) -> &mut Conversation {
        if let Some(i) = self.convs.iter().position(|c| c.id == *id) {
            return &mut self.convs[i];
        }
        let title = self.title_of(id);
        let text = id.to_string();
        if !self.state.convs.iter().any(|c| c.id == text) {
            self.state.convs.push(StoredConv {
                id: text.clone(),
                title: title.clone(),
            });
            self.dirty = true;
        }
        let mut conv = Conversation::new(id.clone(), title);
        conv.muted = self.state.muted.contains(&text);
        let _ = now_ms;
        // Table and Team first, in that order; the rest as they come.
        let at = match conv.kind() {
            ConvKind::Table => 0,
            ConvKind::Team => self
                .convs
                .iter()
                .take_while(|c| c.kind() == ConvKind::Table)
                .count(),
            _ => self.convs.len(),
        };
        self.convs.insert(at, conv);
        &mut self.convs[at]
    }

    fn title_of(&self, id: &ConvId) -> String {
        match id {
            Conv::Global => "Lobby".into(),
            Conv::Dm { .. } => id
                .partner(&self.me.tag)
                .map_or_default(|t| self.shown_name(&self.person_of(t))),
            Conv::Group { id } => self
                .contacts
                .group(id)
                .map_or_default(|g| super::text::clean_name(&g.name)),
            Conv::Table { .. } => "Table".into(),
            Conv::Team { .. } => "Team".into(),
        }
    }

    fn notice(&mut self, conv: &ConvId, phrase: ChatPhrase, args: Vec<String>, now_ms: u64) {
        let key = self.local_key(conv);
        self.conv_entry(conv, now_ms).insert(ChatLine {
            key,
            at: now_ms,
            kind: LineKind::Notice { phrase, args },
            state: LineState::Final,
            hidden: false,
            mentions_me: false,
            failure: None,
        });
    }

    /// A notice in the active conversation (a command's answer), or the
    /// table's, or the first one there is.
    fn answer(&mut self, phrase: ChatPhrase, args: Vec<String>, now_ms: u64) {
        if matches!(self.composer.target(), Target::Unaddressed(_)) {
            self.queued.push(toast(phrase, args));
            return;
        }
        let conv = self
            .active
            .clone()
            .or_else(|| self.table.as_ref().and_then(TableContext::table_conv))
            .or_else(|| self.convs.first().map(|c| c.id.clone()));
        if let Some(conv) = conv {
            self.notice(&conv, phrase, args, now_ms);
        } else {
            // Nowhere to write it (no conversation yet): a toast says it.
            self.queued.push(toast(phrase, args));
        }
    }

    fn person_of(&self, tag: &str) -> Person {
        self.known_people()
            .into_iter()
            .find(|p| p.tag == tag)
            .or_else(|| {
                self.state.keys.get(tag).map(|k| Person {
                    tag: tag.to_string(),
                    handle: k.handle.clone(),
                    guest: false,
                })
            })
            .unwrap_or_else(|| Person {
                tag: tag.to_string(),
                handle: format!("#{tag}"),
                guest: false,
            })
    }

    /// Everyone a name may be resolved against: friends, whisper partners,
    /// the roster, members of open conversations, recent players.
    fn known_people(&self) -> Vec<Person> {
        let mut people: Vec<Person> = Vec::new();
        let mut add = |p: Person| {
            if !people.iter().any(|q| q.tag == p.tag) {
                people.push(p);
            }
        };
        for f in &self.contacts.friends {
            add(f.person.clone());
        }
        for req in &self.contacts.incoming {
            add(req.clone());
        }
        for req in &self.contacts.outgoing {
            add(req.clone());
        }
        for p in &self.state.whisperers {
            add(p.clone());
        }
        if let Some(table) = &self.table {
            for seat in table.people(&self.me.tag) {
                if let Some(tag) = seat.tag() {
                    add(Person {
                        tag: tag.to_string(),
                        handle: seat.handle.clone(),
                        guest: seat.guest,
                    });
                }
            }
        }
        for conv in &self.convs {
            for m in &conv.members {
                if m.tag != self.me.tag {
                    add(m.clone());
                }
            }
            for line in conv.lines.iter().rev() {
                if let LineKind::Message { from, .. } = &line.kind
                    && from.tag != self.me.tag
                    && !from.tag.is_empty()
                {
                    add(from.clone());
                }
            }
        }
        for r in &self.state.recent {
            add(Person {
                tag: r.tag.clone(),
                handle: r.handle.clone(),
                guest: r.guest,
            });
        }
        people
    }

    fn refresh_candidates(&mut self) {
        let seats: BTreeMap<String, u8> = self.table.as_ref().map_or_default(|t| {
            t.roster
                .iter()
                .filter_map(|s| s.tag().map(|tag| (tag.to_string(), s.seat)))
                .collect()
        });
        let players = self
            .known_people()
            .into_iter()
            .map(|p| PlayerRef {
                seat: seats.get(&p.tag).copied(),
                name: p.handle,
                tag: Some(p.tag),
            })
            .collect();
        self.composer.set_candidates(Candidates {
            cards: self.card_candidates.clone(),
            players,
        });
        self.bump();
    }

    fn table_members(&mut self, id: &ConvId, members: &[Person], now_ms: u64) {
        let members: Vec<Person> = members
            .iter()
            .map(|p| Person {
                tag: p.tag.clone(),
                handle: super::text::clean_name(&p.handle),
                guest: p.guest,
            })
            .collect();
        let conv = self.conv_entry(id, now_ms);
        conv.members = members;
        conv.ended_at = None;
    }
}

/// What became of a delivery.
enum Verdict {
    /// It stands in a conversation of this kind.
    Shown(ConvKind),
    /// It is done with, and not shown.
    Dropped(Dropping),
    /// It waits here for its sender's keys.
    Hold(Holding),
}

fn http(tag: HttpTag, method: Method, path: String, body: Option<serde_json::Value>) -> Effect {
    Effect::Http {
        tag,
        method,
        path,
        body,
    }
}

/// The choice and the quiet a device starts with: what it wrote, or, for a
/// state file from before the contact status, what its one status said.
/// Away and invisible were choices; do not disturb was online with this
/// device kept quiet.
pub(super) fn kept_choice(
    choice: Option<Choice>,
    quiet: bool,
    before: Option<Status>,
) -> (Choice, bool) {
    match choice {
        Some(choice) => (choice, quiet),
        None => (
            match before {
                Some(Status::Away) => Choice::Afk,
                Some(Status::Invisible) => Choice::Offline,
                Some(Status::Online | Status::Dnd) | None => Choice::Online,
            },
            quiet || before == Some(Status::Dnd),
        ),
    }
}

/// A plain notice: a sentence, nothing to answer.
fn notice(about: About, phrase: ChatPhrase, args: Vec<String>) -> ChatToast {
    ChatToast {
        phrase,
        args,
        about,
        actions: Vec::new(),
        until_answered: false,
        line: None,
    }
}

/// The answer to something the player just did, shown whatever they set:
/// why it did not work, or that a report went out.
fn toast(phrase: ChatPhrase, args: Vec<String>) -> Effect {
    let about = if phrase == ChatPhrase::ToastReported {
        About::Answer
    } else {
        About::Trouble
    };
    Effect::Toast(notice(about, phrase, args))
}

fn refusal_toast(status: u16) -> Effect {
    match status {
        429 => toast(ChatPhrase::ToastSlowDown, vec![]),
        _ => toast(ChatPhrase::ToastRefused, vec![]),
    }
}

/// `dd.mm.` of a time (UTC; the shell draws local times itself).
fn day_month(ms: u64) -> String {
    let days = ms / 86_400_000;
    let date = time::Date::from_julian_day(2_440_588 + days as i32);
    date.map_or_else(
        |_| String::new(),
        |d| format!("{:02}.{:02}.", d.day(), u8::from(d.month())),
    )
}

/// A path segment, percent-encoded (a handle may hold any character).
fn segment(text: &str) -> String {
    use std::fmt::Write as _;
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

mod intents;
mod key_requests;
mod receiving;
mod sending;
