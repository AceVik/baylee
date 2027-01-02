//! Friends, presence and end-to-end encrypted chat: the client's brain
//! (the beta.8 social design, §10).
//!
//! [`Social`] is a pure state machine, tested without a renderer the way
//! [`crate::lobby::Lobby`] is. It answers inputs (HTTP answers, socket
//! frames, the link going up or down, the table the player sits at, the
//! clock, the player's intents and keys) with [`Effect`]s the client carries
//! out. It never does I/O, never reads a clock and never draws randomness:
//! `now_ms` and an [`Entropy`] are handed in.
//!
//! The client never builds a frame or an HTTP body: everything that leaves
//! goes out as an [`Effect`]. Every message leaves sealed
//! ([`sealing::seal_for`]), every record on disk is sealed under the
//! device's vault key, and the device's secrets leave only as
//! [`Effect::StoreSecrets`] for the OS credential store.

mod attachment;
pub mod card;
pub mod commands;
pub mod compose;
pub mod contacts;
pub mod convs;
pub mod disk;
pub mod doing;
pub mod history;
pub mod invitation;
pub mod invites;
pub mod keys;
pub mod media;
pub mod missed;
pub mod notify;
pub mod sealing;
pub mod select;
pub mod steps;
pub mod tabs;
pub mod text;
pub mod vault;
pub mod words;

mod machine;
mod table;
#[cfg(test)]
mod tests;

pub use crate::notices::About;
pub use attachment::{Attachment, Reaction, ReplayLink};
pub use baylee_seal::Entropy;
/// Baylee Central's status types: what a person chose, what the client is
/// doing, and how a friend is shown (`docs/client/contacts.md` §"The contact
/// status").
pub use central_api::presence;
pub use commands::{Command, CommandFault, GroupRef, Target};
pub use compose::{
    ComposeContext, Composer, ComposerKey, ComposerOutcome, LinkedCard, Suggest, SuggestItem,
};
pub use contacts::{Contacts, FriendsView, HeldInvite, Invited, place_name, shown_by_central};
pub use convs::{
    Body, BodyLink, BodyMention, BodyPrint, ChatLine, ConvId, ConvKind, Conversation, LineKey,
    LineKind, LineState,
};
pub use disk::{ChatDisk, MemoryDisk};
pub use invitation::{Invitation, Key, Offer};
pub use machine::{
    ARCHIVE_KEEPS, ArchiveError, CallLetter, CannotCall, Check, CheckStep, Delay, Finding, InView,
    KeyAsk, MAX_CONVERSATIONS, OlderTable, RecentPlayer, RetainedMessage, Social,
};
pub use notify::{ChatCue, Notify, NotifyContext};
pub use select::{DrawnLine, Pos, Selection, copy_text};
pub use steps::{Dropping, Step, Waiting};
pub use table::{RosterSeat, TableContext, tag_of};
pub use tabs::{ChatTab, ChatView, GroupPick, TabFilter};
pub use vault::{KeyHome, MemorySecrets, SecretSlot, SecretStore};
pub use words::ChatPhrase;

use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use baylee_protocol::social::{SocialSettings, Up};

/// The signed-in account the machine speaks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Me {
    /// The account's tag (`af03`).
    pub tag: String,
    /// The account's handle (`Alice#af03`).
    pub handle: String,
    /// A guest: table chat and whispers at the table only.
    pub guest: bool,
    /// The gateway's base URL.
    pub gateway: String,
}

/// The player's chat settings on this device (§11.8).
#[allow(clippy::struct_excessive_bools)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "notify::StoredPrefs")]
pub struct ChatPrefs {
    /// Days of history kept: 0 (off), 7, 30 or 365.
    pub history_days: u16,
    /// Timestamps on lines.
    pub timestamps: bool,
    /// Replace a typed smiley at the end of a word.
    pub smileys: bool,
    /// When chat opens pictures and whose pictures the player has accepted.
    pub pictures: media::Pictures,
    /// Voice message volume, in percent.
    pub voice_volume: u8,
    /// Who may ring here.
    pub callers: crate::calls::Callers,
    /// Calls always go through the server, so that the other side never learns
    /// this player's network address.
    pub calls_relayed: bool,
    /// How loud each kind of notice is. Read from the older per-kind sound
    /// switches (`sounds`) where a blob has only those.
    pub notices: crate::notices::Levels,
    /// Notices show the message's text.
    pub toast_text: bool,
    /// The encryption notice was shown and answered "Got it".
    pub notice_seen: bool,
    /// What each fixed tab shows, in [`ChatTab::ALL`]'s order (the chat
    /// window design §3.5). The original six-tab order is migrated on read.
    /// Short current lists are completed by [`ChatPrefs::filter`].
    pub tabs: Vec<TabFilter>,
}

impl Default for ChatPrefs {
    fn default() -> Self {
        Self {
            history_days: 30,
            timestamps: true,
            smileys: true,
            pictures: media::Pictures::default(),
            voice_volume: 75,
            callers: crate::calls::Callers::default(),
            calls_relayed: false,
            notices: crate::notices::Levels::default(),
            toast_text: true,
            notice_seen: false,
            tabs: TabFilter::standard_set(),
        }
    }
}

impl ChatPrefs {
    /// The history lengths the settings offer.
    pub const HISTORY_DAYS: [u16; 4] = [0, 7, 30, 365];

    /// What `tab` shows: the stored filter, or the tab's standard one.
    #[must_use]
    pub fn filter(&self, tab: ChatTab) -> TabFilter {
        self.tabs
            .get(tab.index())
            .cloned()
            .unwrap_or_else(|| TabFilter::standard(tab))
    }

    /// Sets what `tab` shows.
    pub fn set_filter(&mut self, tab: ChatTab, filter: TabFilter) {
        while self.tabs.len() <= tab.index() {
            let next = ChatTab::ALL[self.tabs.len()];
            self.tabs.push(TabFilter::standard(next));
        }
        self.tabs[tab.index()] = filter;
    }
}

/// The social socket's state, as the transport reports it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocialLink {
    /// The socket opened.
    Up,
    /// It closed or failed; the transport retries on its schedule.
    Down,
    /// The ticket was refused: the gateway has no chat (or the session is
    /// gone). The transport stops dialling.
    Refused,
}

/// An HTTP method.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    /// GET.
    Get,
    /// POST.
    Post,
    /// PUT.
    Put,
    /// PATCH.
    Patch,
    /// DELETE.
    Delete,
}

/// What an HTTP request was for: handed back with its answer to
/// [`Social::on_http`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HttpTag {
    /// `POST /social/devices`.
    RegisterDevice,
    /// `GET /social/devices`.
    OwnDevices,
    /// `GET /social/keys?tag=…`.
    Keys(Vec<String>),
    /// Gateway game/legacy directory, isolated from account-owned personal trust.
    GameKeys(Vec<String>),
    /// `GET /social/players/{handle}`, then a friend request.
    Lookup(String),
    /// `POST /social/friends/requests`.
    AddFriend(String),
    /// A friend or block change for a tag (accept, decline, cancel,
    /// unfriend, block, unblock).
    Friendship(String),
    /// `PUT /social/settings`.
    Settings,
    /// A group change.
    Group,
    /// `POST /social/invites`.
    TableInvite(String),
    /// `DELETE /social/invites/{id}`.
    AnswerInvite(String),
    /// `DELETE /social/devices/{id}`.
    RemoveDevice(String),
    /// `GET /social/devices` at the game gateway for a Central account, whose
    /// own service lists its devices elsewhere: the ids to tidy there.
    GameDevices,
    /// `DELETE /social/devices/{id}` at the game gateway for a Central
    /// account's own device there that is not its account identity: one
    /// left by an installation from before Baylee Central
    /// (`docs/accounts/central-chat-sync.md` §"Key ownership and local
    /// migration").
    PruneDevice(String),
    /// `POST /social/reports`.
    Report(LineKey),
    /// Reads an account's inbox at its own service once, for
    /// [`Intent::Check`]; what it holds is not taken from there.
    CheckInbox,
}

/// A secret on its way to the credential store. `Debug` prints nothing of
/// it; it is wiped when dropped.
#[derive(Clone, PartialEq, Eq)]
pub struct SecretValue(Zeroizing<String>);

impl SecretValue {
    /// The value, for the store and nothing else.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for SecretValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SecretValue(..)")
    }
}

/// What the client does for the machine.
#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    /// An HTTP request to the gateway, with the session; answer it with
    /// [`Social::on_http`] and the same tag.
    Http {
        /// What it is for.
        tag: HttpTag,
        /// The method.
        method: Method,
        /// The path, from the gateway's base.
        path: String,
        /// The JSON body.
        body: Option<serde_json::Value>,
    },
    /// A frame for the social socket.
    Up(Up),
    /// Keep the player's choice at Baylee Central, which tells every device
    /// of the account. Refused, answer with [`Social::choice_refused`] and
    /// `was`. Nothing to do for an account that is not Central's.
    Choose {
        /// The choice made.
        choice: presence::Choice,
        /// The choice before it.
        was: presence::Choice,
    },

    /// Open the social socket (a fresh ticket each dial).
    Dial,
    /// Close it.
    Hang,
    /// Keep the device's secrets in the [`SecretStore`] slot
    /// [`Social::secret_slot`] names.
    StoreSecrets(SecretValue),
    /// Remove them.
    ForgetSecrets,
    /// Write the state file ([`disk::STATE_FILE`]), already sealed;
    /// debounce it.
    SaveState(Vec<u8>),
    /// Write what is known of the kept tables ([`disk::TABLES_FILE`]),
    /// already sealed: this device only, never the account's archive.
    SaveTables(Vec<u8>),
    /// Write the game's messages that do not open ([`disk::UNOPENED_FILE`]),
    /// already sealed: this device only, like [`Effect::SaveTables`].
    SaveUnopened(Vec<u8>),
    /// Add a sealed record to a history log.
    AppendHistory {
        /// The log's path in the chat folder.
        file: String,
        /// The framed, sealed record.
        record: Vec<u8>,
    },
    /// Replace a history log (pruning); empty bytes remove it.
    RewriteHistory {
        /// The log's path in the chat folder.
        file: String,
        /// Its new contents, sealed.
        bytes: Vec<u8>,
    },
    /// Remove the chat folder: the device was removed, or the guest left.
    DeleteAllLocal,
    /// Show a notice.
    Toast(ChatToast),
    /// Play a cue.
    Sound(ChatCue),
    /// Show this conversation's tab.
    OpenConversation(ConvId),
    /// Join a table (the lobby takes it from here).
    JoinTable {
        /// The lobby game.
        game: String,
        /// What opens it.
        door: Door,
    },
    /// Take a chair in a draft (the lobby takes it from here).
    JoinDraft {
        /// The draft.
        draft: String,
        /// What opens it.
        door: Door,
    },
    /// Watch a table.
    WatchTable {
        /// The lobby game.
        game: String,
    },
    /// Resolve a friend's current watch action in the lobby.
    FollowFriend {
        /// The friend's public tag.
        tag: String,
    },
    /// Open the friends drawer.
    OpenDrawer,
    /// Put this on the clipboard.
    Copy(String),
}

/// What opens a table or a draft to a player who was invited to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Door {
    /// It has no password, as far as is known.
    Open,
    /// The gateway's own invite stands in for the password.
    Invite(String),
    /// The password, from the friend who invites.
    Key(Key),
    /// The player is asked for the password of the table with this name: the
    /// friend's client did not know it.
    Ask(String),
}

/// A notice of the chat's ([`crate::notices`]). It goes once what it is
/// about is read, answered or taken back ([`Social::settled`]), here or on
/// another device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatToast {
    /// What it says.
    pub phrase: ChatPhrase,
    /// Its values.
    pub args: Vec<String>,
    /// What it is about: its group in the lane, and where a press leads.
    pub about: About,
    /// Its buttons, each an intent.
    pub actions: Vec<(ToastButton, Intent)>,
    /// Stays until answered (requests, invites).
    pub until_answered: bool,
    /// The message that raised it (a whisper, a mention): the one line it
    /// shows, never whatever is newest in the conversation when it is drawn
    /// ([`Social::toast_line`]).
    pub line: Option<LineKey>,
}

/// A toast's button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastButton {
    /// Accept.
    Accept,
    /// Decline.
    Decline,
    /// Join.
    Join,
    /// Watch.
    Watch,
    /// Not now.
    NotNow,
}

/// What the player asked for (§10.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Intent {
    /// Remove an older table's chat from this device, or every one.
    ForgetTables(Option<String>),
    /// Send a friend request to a handle.
    AddFriend {
        /// `Name#tag`.
        handle: String,
    },
    /// Accept a request.
    Accept {
        /// From whom.
        tag: String,
    },
    /// Decline a request.
    Decline {
        /// From whom.
        tag: String,
    },
    /// Withdraw a request.
    Cancel {
        /// To whom.
        tag: String,
    },
    /// Remove a friend.
    Unfriend {
        /// Whom.
        tag: String,
    },
    /// Block on the server.
    Block {
        /// Whom.
        tag: String,
    },
    /// Unblock.
    Unblock {
        /// Whom.
        tag: String,
    },
    /// Hide a player's lines on this device.
    Ignore {
        /// Whom.
        tag: String,
    },
    /// Show them again.
    Unignore {
        /// Whom.
        tag: String,
    },
    /// Mute a conversation's notifications.
    MuteConv(ConvId),
    /// Unmute it.
    UnmuteConv(ConvId),
    /// Mark a conversation read.
    MarkRead(ConvId),
    /// Close its tab.
    CloseConv(ConvId),
    /// Show a conversation's tab (and make it the composer's target).
    OpenConv(ConvId),
    /// Start a whisper with a tag.
    Whisper {
        /// With whom.
        tag: String,
    },
    /// Make a group.
    NewGroup {
        /// Its name.
        name: String,
    },
    /// Rename a group.
    RenameGroup {
        /// Which.
        id: String,
        /// Its new name.
        name: String,
    },
    /// Invite a friend to a group.
    InviteToGroup {
        /// Which.
        id: String,
        /// Whom.
        tag: String,
    },
    /// Accept a group invite.
    JoinGroup {
        /// Which.
        id: String,
    },
    /// Decline a group invite.
    DeclineGroup {
        /// Which.
        id: String,
    },
    /// Leave a group.
    LeaveGroup {
        /// Which.
        id: String,
    },
    /// Remove a member (owner).
    Kick {
        /// Which group.
        id: String,
        /// Whom.
        tag: String,
    },
    /// Hand a group on (owner).
    HandOver {
        /// Which group.
        id: String,
        /// To whom.
        tag: String,
    },
    /// Delete a group (owner).
    DeleteGroup {
        /// Which.
        id: String,
    },
    /// Leave a friend the line of a call that nobody took. The caller's client
    /// says so once its ring is over.
    MissedCall {
        /// The friend who was rung.
        tag: String,
        /// It was a video call.
        film: bool,
    },
    /// Invite a friend to this player's table or waiting draft.
    InviteToTable {
        /// Whom.
        tag: String,
    },
    /// Answer a table invite.
    AnswerInvite {
        /// Which.
        id: String,
        /// Join (or watch) rather than decline.
        accept: bool,
    },
    /// Watch a friend's game.
    Watch {
        /// Whom.
        tag: String,
    },
    /// Sit down at the table a friend waits at, through the lobby's own
    /// join: only a table at this client's gateway that has a chair free
    /// (`docs/client/contacts.md` §"The contact status").
    Join {
        /// Whom.
        tag: String,
    },
    /// Choose how friends are shown this player: online, away or offline.
    Choose(presence::Choice),
    /// Do not disturb on this device, on or off.
    Quiet(bool),
    /// Change the server-side settings.
    SetSettings(SocialSettings),
    /// Change this device's chat settings.
    SetPrefs(ChatPrefs),
    /// Mark a contact verified (its safety number matched).
    Verify {
        /// Whom.
        tag: String,
        /// The exact sorted identity/agreement-key snapshot displayed for confirmation.
        expected: Vec<([u8; 32], [u8; 32])>,
    },
    /// Go on with the new keys of somebody verified by hand without comparing
    /// them ([`Social::key_ask`]): what waits is sent, and they are verified
    /// no longer.
    UseNewKeys {
        /// Where it was asked: each service has its own directory.
        conv: ConvId,
        /// Whom.
        tag: String,
        /// Exactly the keys asked about.
        expected: Vec<([u8; 32], [u8; 32])>,
    },
    /// Go through every step a private message takes, for whom
    /// ([`Social::check`]).
    Check {
        /// Whom, by tag; with nobody only the account's own steps.
        with: Option<String>,
    },
    /// Drop the verified mark.
    Unverify {
        /// Whom.
        tag: String,
    },
    /// Remove one of this account's devices (this one included).
    RemoveDevice {
        /// Which.
        id: String,
    },
    /// Set or clear a local nickname.
    Nickname {
        /// Whose.
        tag: String,
        /// The nickname; `None` clears it.
        name: Option<String>,
    },
    /// Report a received message.
    Report {
        /// Which.
        line: LineKey,
        /// What the reporter says.
        note: String,
    },
    /// Enter in the composer: a command or a message.
    Submit,
    /// Send a failed line again.
    Retry {
        /// Which.
        line: LineKey,
    },
    /// Remove a failed line.
    Forget {
        /// Which.
        line: LineKey,
    },
    /// The encryption notice was read ("Got it").
    NoticeSeen,
    /// Open or close the chat panel, and which tab it shows; `None` closes.
    Panel(Option<ConvId>),
    /// The private or group tab is open but has no conversation yet.
    AwaitRecipient(ChatTab),
    /// Compose a reply to this line in its original conversation.
    Quote(LineKey),
    /// React to a visible line, through the normal send path.
    React(LineKey, Reaction),
    /// Share a decklist or a replay with the destination the player reviewed.
    Share(ConvId, Body),
}

/// A contact's safety number and devices (§4.4, §11.8).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SafetyView {
    /// The exact displayed key snapshot to include in a verification intent.
    pub expected: Vec<([u8; 32], [u8; 32])>,
    /// The 60 digits, as 12 groups of 5.
    pub groups: Vec<String>,
    /// Whether the player verified exactly these devices.
    pub verified: bool,
    /// The contact's devices: label and when added.
    pub devices: Vec<(String, u64)>,
}

/// One of this account's devices, as Settings lists them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceRow {
    /// Its id, shown in four groups (it is its fingerprint).
    pub id: String,
    /// Its OS family.
    pub label: String,
    /// When it was added, Unix milliseconds.
    pub added_at: u64,
    /// When it was last seen.
    pub seen_at: u64,
    /// This device.
    pub this: bool,
}

/// What the encryption notice should say about this device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoteState {
    /// Whether the first-run notice was answered.
    pub seen: bool,
    /// Where the keys are kept.
    pub home: KeyHome,
    /// The days undelivered messages are kept (`/info.social.keep_days`;
    /// 1 for a guest).
    pub keep_days: u32,
}

/// This device's OS family, the label its registration carries (§8.3).
#[must_use]
pub fn device_label() -> &'static str {
    if cfg!(target_os = "macos") {
        "macOS"
    } else if cfg!(target_os = "windows") {
        "Windows"
    } else if cfg!(target_os = "linux") {
        "Linux"
    } else if cfg!(target_os = "android") {
        "Android"
    } else if cfg!(target_os = "ios") {
        "iOS"
    } else if cfg!(target_arch = "wasm32") {
        "Web"
    } else {
        "Other"
    }
}
