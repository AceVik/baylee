//! Friends, presence and the end-to-end encrypted chat: the client's half
//! (the beta.8 social design §11, the chat window design).
//!
//! Everything that decides lives in [`baylee_client_core::social`]: the
//! [`Social`] machine is handed what arrives (HTTP answers, socket frames,
//! the link, the table, the clock, the player's keys and presses) and
//! answers with [`Effect`]s. This module carries those out and draws what
//! the machine holds. It never builds a frame or an HTTP body.
//!
//! - [`SocialHost`]: the machine, the transport, the secret store and the
//!   chat folder for the lobby's signed-in session. Personal chat uses its
//!   Central account, or a chat-enabled gateway for legacy sessions. The host
//!   persists across the lobby and the table.
//! - [`ChatUi`]: what the window shows (open, which tab, typing,
//!   the drawer, the sheets), per device.
//! - `window`: the one chat window, at the table in the log's place and in
//!   the lobby docked bottom-right; `drawer` the friends list; `toasts`;
//!   `sheet` the encryption notice, safety numbers and devices.
//!
//! Signed in nowhere or offline (`LocalHost`), nothing here is drawn. A
//! Central session can use personal chat even when the gateway has no chat;
//! a legacy session then keeps only the table's log panel.

use std::collections::VecDeque;

use baylee_client_core::social::{
    self, ChatCue, ChatTab, ChatToast, ChatView, ConvId, Door, Effect, Entropy, Intent, Invitation,
    Me, Offer, Social, SocialLink, TableContext,
};
use bevy::prelude::*;

use crate::lobby::LobbyState;
use baylee_client_core::notices::About;

pub(crate) mod attach;
pub(crate) mod card;
mod central;
pub(crate) mod drawer;
mod driver;
pub(crate) mod fade;

/// One hover target for people on notice cards and in the contacts drawer.
pub(crate) fn person_link(
    person: &baylee_protocol::social::Person,
) -> crate::shellkit::avatar::PersonLink {
    crate::shellkit::avatar::PersonLink::row(person.handle.clone(), person.guest)
}
mod effects;
// PLATFORM(browser): a page has neither the sockets nor the devices of a call.
#[cfg_attr(target_arch = "wasm32", path = "exchange/page.rs")]
mod exchange;
pub mod friend_table;
/// The chat's light, which the table's glass panels wear too; the chat cues it
/// ([`cue_glass`]).
pub(crate) use crate::chatglass as glass;
pub(crate) mod call;
pub(crate) mod keys;
pub(crate) mod media;
pub use media::{
    FLAG as PICTURE_FLAG, VIDEO_FLAG, helper_if_asked as picture_helper_if_asked,
    video_helper_if_asked,
};
pub(crate) mod menu;
mod pull;
pub(crate) mod rows;
mod share;
pub(crate) mod sheet;
mod standing;
pub(crate) use sheet::check::summary as check_summary;
pub(crate) use standing::bar_icon;
mod transport;
pub(crate) mod vault_access;
pub(crate) mod vault_ui;
pub(crate) mod window;
pub(crate) mod zoom;

use transport::{Arrived, LinkNews, Mailbox, Socket};

/// How long a changed state file waits before it is written (§11.1).
const SAVE_DEBOUNCE: f32 = 2.0;

/// How often the machine's clock is told the time (away, retries, lapsed
/// invites).
const TICK_SECS: f32 = 1.0;

/// The operating system's randomness, for the machine's keys and seals.
pub(crate) struct OsEntropy;

impl Entropy for OsEntropy {
    fn fill(&mut self, out: &mut [u8]) {
        // A machine with no randomness cannot make keys; failing loudly is
        // the only safe answer, and no supported platform does.
        getrandom::fill(out).expect("the operating system's randomness");
    }
}

/// Now, Unix milliseconds (`web_time`: `SystemTime::now` panics in a
/// browser).
#[must_use]
pub(crate) fn now_ms() -> u64 {
    let now = web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX));
    now.saturating_add_signed(set_wrong())
}

/// How far this client's clock is set wrong, in milliseconds: only a client
/// of the `live` tests ever is.
#[cfg(not(test))]
const fn set_wrong() -> i64 {
    0
}

#[cfg(test)]
fn set_wrong() -> i64 {
    std::env::var("BAYLEE_CHAT_PEER_CLOCK")
        .ok()
        .and_then(|off| off.parse().ok())
        .unwrap_or(0)
}

/// The signed-in account the chat speaks for.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Session {
    gateway: String,
    token: String,
    handle: String,
    tag: String,
    guest: bool,
}

/// The harness's seeded session (`LobbyState::seeded_social`): no gateway and
/// no token, so nothing is asked of a network. It starts as a guest's, the one
/// a native client keeps in memory; the seed's welcome then makes it an
/// account's, which is what opens the friends.
#[cfg(feature = "dev-control")]
fn seeded_session() -> Session {
    Session {
        gateway: String::new(),
        token: String::new(),
        handle: "Seeded#0001".to_owned(),
        tag: "0001".to_owned(),
        guest: true,
    }
}

/// Whether the gateway has chat.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum InfoState {
    #[default]
    Unknown,
    Asking,
    /// `Some((version, keep_days))`, or `None`: no chat here.
    Known(Option<(u32, u32)>),
}

/// Something the machine asked of the window, the lobby or the drawer.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum UiAsk {
    /// Show this conversation's tab.
    Open(ConvId),
    /// Join a table (an invite's Join).
    Join { game: String, door: Door },
    /// Take a chair in a draft (an invite's Join).
    JoinDraft { draft: String, door: Door },
    /// Watch a table.
    Watch { game: String },
    /// A named visit uses the current friend action, including a possible switch.
    Follow { tag: String },
    /// To the list of gateways, with the one of this origin marked.
    Gateways { origin: String },
    /// Open the friends drawer.
    Drawer,
}

/// The chat's machine and everything that carries its effects out.
#[derive(Resource, Default)]
pub struct SocialHost {
    /// The machine, while a social session exists.
    pub(crate) machine: Option<Social>,
    session: Option<Session>,
    info: InfoState,
    mailbox: Mailbox,
    socket: Socket,
    central: Option<central::Bridge>,
    files: media::Files,
    calls: exchange::Exchange,
    store: Option<Box<dyn social::SecretStore>>,
    disk: Option<ChatHome>,
    /// The state file, waiting out its debounce.
    save: Option<(f32, Vec<u8>)>,
    /// Since the last clock tick.
    since_tick: f32,
    /// The last table the machine was told about, once it was told (the
    /// outer `Option`: told at all; the inner: at a table or not).
    #[allow(clippy::option_option)] // "never told" and "told: no table" are two states
    table: Option<Option<TableContext>>,
    /// The gateway and what a friend can be invited to there, as last told.
    offer: Option<(String, Option<Invitation>)>,
    /// Notices to file, newest last (`crate::notices`).
    pub(crate) toasts: VecDeque<ChatToast>,
    /// Cues to play.
    pub(crate) sounds: Vec<ChatCue>,
    /// What the machine asked of the shell.
    pub(crate) asks: Vec<UiAsk>,
    /// Text for the clipboard.
    pub(crate) copy: Option<String>,
    /// Seconds since the last input, for auto-away.
    idle: f32,
    /// The keep-days the gateway said, for the notice.
    keep_days: u32,
    /// Password vault lifecycle; no OS store is opened on startup.
    vault: vault_access::Access,
    /// A table the harness says the player sits at (`/seed`'s `table`): a
    /// local game has none of its own.
    #[cfg(feature = "dev-control")]
    pub(crate) staged_table: Option<TableContext>,
}

impl SocialHost {
    /// The machine, when the chat is up.
    #[must_use]
    pub fn machine(&self) -> Option<&Social> {
        self.machine.as_ref()
    }

    /// Whether a social session exists (the chat is drawn).
    #[must_use]
    pub fn active(&self) -> bool {
        self.machine.is_some()
    }

    /// The signed-in Central, once it has taken this device.
    #[cfg(not(target_arch = "wasm32"))]
    fn central_for_calls(&self) -> Option<&crate::lobby::central::Handle> {
        self.central.as_ref().and_then(central::Bridge::settled)
    }

    /// How the call that goes on is, for the harness.
    #[cfg(all(feature = "dev-control", not(target_arch = "wasm32")))]
    pub(crate) fn call_figures(&mut self) -> Option<baylee_phone::Look> {
        self.calls.look()
    }

    /// Hands the machine an intent and carries out what it answers.
    pub(crate) fn act(&mut self, intent: Intent) {
        if self.vault.is_central() && matches!(&intent, Intent::RemoveDevice { .. }) {
            // Gateway-only removal cannot revoke Central's archived identity or
            // recipient whitelist. This needs one account-wide retirement flow.
            return;
        }
        // This cache survives a manual lock and seeds the next unlock job.
        // Preference changes must reach it even while no machine is present.
        match &intent {
            Intent::SetPrefs(prefs) => self.vault.prefs.clone_from(prefs),
            Intent::NoticeSeen => self.vault.prefs.notice_seen = true,
            _ => {}
        }
        let Some(machine) = self.machine.as_mut() else {
            return;
        };
        let effects = machine.act(intent, now_ms(), &mut OsEntropy);
        self.carry_out(effects);
    }

    /// Applies account preference updates, including while the vault is locked.
    fn sync_prefs(&mut self, prefs: &social::ChatPrefs) {
        if self.vault.prefs != *prefs {
            self.act(Intent::SetPrefs(prefs.clone()));
        }
    }

    /// Ends the session: the socket closes, the state file is written.
    fn end(&mut self) {
        self.flush_save();
        self.calls.end(self.machine.as_mut());
        self.socket.hang();
        self.socket = Socket::default();
        self.central = None;
        self.files = media::Files::default();
        self.machine = None;
        self.store = None;
        self.disk = None;
        self.vault = vault_access::Access::default();
        self.copy = None;
        self.sounds.clear();
        self.session = None;
        self.info = InfoState::Unknown;
        self.mailbox = Mailbox::default();
        self.table = None;
        self.offer = None;
        self.toasts.clear();
        self.asks.clear();
    }

    /// Updates the game gateway binding (or token) while keeping Central's
    /// account-owned chat machine, vault, and Central bridge intact across
    /// gateway selection and token renewal.
    fn rebind_central_gateway(&mut self, wanted: Option<&Session>) -> bool {
        let (Some(old), Some(next)) = (self.session.as_ref(), wanted) else {
            return false;
        };
        if old.guest || next.guest || old.tag != next.tag || old.handle != next.handle {
            return false;
        }
        if old.gateway == next.gateway && !old.token.is_empty() && !next.token.is_empty() {
            self.session = Some(next.clone());
            if let Some(bridge) = self.central.as_mut() {
                bridge.session = next.clone();
            }
            return true;
        }
        self.socket.hang();
        self.socket = Socket::default();
        self.info = InfoState::Unknown;
        self.mailbox = Mailbox::default();
        self.table = None;
        self.offer = None;
        self.session = Some(next.clone());
        central::rebind_session(self, next.clone());
        true
    }

    fn put_away(&mut self) {
        central::dispatch(self, now_ms());
        self.calls.end(self.machine.as_mut());
        // The next frame that could retry a dirty archive may be hours away.
        if let Some(sync) = self.vault.snapshot_owner() {
            sync.queue(true);
        }
        self.flush_save();
    }

    fn flush_save(&mut self) {
        if let (Some((_, bytes)), Some(disk)) = (self.save.take(), self.disk.as_mut())
            && let Err(why) = disk.write(social::disk::STATE_FILE, &bytes)
        {
            warn!("the chat's state could not be written: {why}");
        }
    }

    /// The state file as it is on the disk; the first call makes a disk, and
    /// a change that waits to be written to it.
    #[cfg(test)]
    pub(crate) fn state_file_for_test(&mut self) -> Option<Vec<u8>> {
        let disk = self.disk.get_or_insert_with(|| {
            self.save = Some((SAVE_DEBOUNCE, b"state".to_vec()));
            Box::new(social::disk::MemoryDisk::new())
        });
        disk.read(social::disk::STATE_FILE)
    }

    /// Stands up the harness's memory-only session for a `/seed`, at once, so
    /// that the seed lands in this same frame (`devctl::seed`). The driver
    /// keeps it, since the lobby now wants [`seeded_session`].
    #[cfg(feature = "dev-control")]
    pub(crate) fn start_seeded(&mut self) {
        self.session = Some(seeded_session());
        self.info = InfoState::Known(Some((baylee_protocol::social::SOCIAL_VERSION, 30)));
        self.start(30, social::ChatPrefs::default());
    }

    /// Starts only the session that lives in memory here. The accounts'
    /// vaults are prepared off the render thread by `vault_access`.
    fn start(&mut self, keep_days: u32, prefs: social::ChatPrefs) {
        self.keep_days = keep_days;
        self.vault.prefs = prefs;
        let Some(session) = self.session.clone() else {
            return;
        };
        if !vault_access::memory_only(&session) {
            return;
        }
        let disk: ChatHome = Box::new(social::disk::MemoryDisk::new());
        let store = Box::new(social::vault::MemorySecrets::new());
        let me = Me {
            tag: session.tag,
            handle: session.handle,
            guest: session.guest,
            gateway: session.gateway,
        };
        let (mut machine, effects) = Social::start(
            me,
            None,
            None,
            self.vault.prefs.clone(),
            now_ms(),
            &mut OsEntropy,
        );
        machine.set_key_home(social::KeyHome::Memory);
        machine.set_keep_days(keep_days);
        self.store = Some(store);
        self.disk = Some(disk);
        self.machine = Some(machine);
        self.carry_out(effects);
    }
}

/// The chat's disk, behind the one interface every platform's has.
type ChatHome = Box<dyn social::disk::ChatDisk + Send + Sync>;

/// The client's config directory, where the chat folder lives; `None` in a
/// process that never opened the store (a test).
// PLATFORM(browser): a page keeps no chat folder.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn config_dir() -> Option<std::path::PathBuf> {
    crate::settings::store::folder("")
}

/// What the chat window shows, per device and per session.
#[derive(Resource, Debug)]
#[allow(clippy::struct_excessive_bools)] // independent switches of one window
pub struct ChatUi {
    /// Whether the panel stands (the table: state 2 or 3; the lobby: not
    /// hidden to the pill).
    pub open: bool,
    /// Native password-vault sheet holds input independently of chat.
    pub(crate) vault_open: bool,
    media_ready: bool,
    /// Files on their way out, and where they stand until their line does.
    away: Vec<(u64, ConvId)>,
    /// The tab shown.
    pub view: ChatView,
    /// The last tab read, but the log (where the chat door lands).
    pub last_view: Option<ChatView>,
    /// The composer has the caret: every key is the chat's (state 3).
    pub typing: bool,
    /// The frame the composer let go of the keys: they are swallowed so the
    /// `Esc` or `Enter` that closed it does not reach the table.
    pub swallow: bool,
    /// The keyboard cursor walks the window's own buttons and the older
    /// tables (`window::stops`): asked for from the composer, never by itself.
    pub walking: bool,
    /// A call has the keys: the keyboard walks its buttons, or it fills the
    /// glass (`call::keys`).
    pub(crate) calling: bool,
    /// The lobby panel is minimised to its tab row.
    pub minimised: bool,
    /// One-line messages with colour bars instead of portraits.
    pub compact: bool,
    /// Search only already decrypted messages on this tab.
    pub history_find: Option<baylee_client_core::textbuf::TextBuffer>,
    /// Opt in per search. Private results never appear on other tabs by default.
    pub search_all: bool,
    /// Explicit, account-bound preview before sending a deck or replay.
    share: Option<share::Selection>,
    watch_link: Option<(crate::lobby::replays::links::Job, Option<u32>)>,
    /// A replay pressed in a message, until the next frame opens it.
    replay: Option<social::LineKey>,
    decks: Option<attach::decks::Book>,
    inspect: Option<attach::Pick>,
    stickers: Option<attach::stickers::Shelf>,
    links: attach::Loading,
    /// Where it stands in the waiting room's page (`window::room`), in the
    /// interface's pixels; `None` anywhere else.
    pub(crate) room: Option<Rect>,
    /// What of the tables sat at before stands in the place of the tab.
    pub(crate) older: Option<window::Older>,
    /// The delete button pressed once there (the inner: of one table, or of
    /// all): its next press deletes.
    #[allow(clippy::option_option)] // "none armed" and "armed for all" are two states
    pub(crate) older_armed: Option<Option<String>>,
    /// The friends drawer stands.
    pub drawer: bool,
    pub(crate) contacts: drawer::Navigation,
    /// An inline reply dismisses its own card, without opening the panel.
    pub(crate) answered: Option<u64>,
    /// The sheet over everything, when one is up.
    pub sheet: Option<sheet::Sheet>,
    /// The filter dialog for this tab, when up.
    pub filters: Option<ChatTab>,
    /// The target chip's menu is open.
    pub chip_menu: bool,
    /// A line's row menu, by its key.
    pub row_menu: Option<social::LineKey>,
    /// The drawer's open `⋯` menu: a friend's tag, or `grp:<id>`.
    pub drawer_menu: Option<String>,
    /// Forget this device was pressed once: the next press confirms.
    pub forget_armed: bool,
    /// A hint the window shows for a moment (a private card refused).
    pub hint: Option<(social::ChatPhrase, f32)>,
    /// The drawer's search/add box.
    pub find: baylee_client_core::textbuf::TextBuffer,
    /// A lobby notice keeps its answer separate from the open conversation.
    pub(crate) reply: Option<crate::notices::Reply>,
    /// A small text box elsewhere (new group's name, a nickname) and what
    /// it is for.
    pub entry: Option<(Entry, baylee_client_core::textbuf::TextBuffer)>,
    /// Which text box has the keys: the composer, the drawer's search or
    /// the entry.
    pub field: Field,
    /// The list's scroll is asked to follow its end.
    pub follow: bool,
    /// A game is open (the table's frame, the Log tab).
    pub at_table: bool,
    /// The selection in the history, for copy.
    pub selection: Option<social::Selection>,
    /// The first line that was unread when the shown tab was last opened:
    /// the history draws its "New" divider above it until the tab goes.
    pub marker: Option<(ChatView, social::LineKey)>,
    /// The All tab's arrival stamps: chat lines by key, log lines by the
    /// book's length when they arrived.
    pub(crate) arrivals: Arrivals,
}

impl Default for ChatUi {
    fn default() -> Self {
        Self {
            open: false,
            vault_open: false,
            media_ready: false,
            away: Vec::new(),
            view: ChatView::Fixed(ChatTab::Global),
            last_view: None,
            typing: false,
            swallow: false,
            walking: false,
            calling: false,
            minimised: false,
            compact: false,
            history_find: None,
            search_all: false,
            share: None,
            watch_link: None,
            replay: None,
            decks: None,
            inspect: None,
            stickers: None,
            links: default(),
            room: None,
            older: None,
            older_armed: None,
            drawer: false,
            answered: None,
            contacts: default(),
            sheet: None,
            filters: None,
            chip_menu: false,
            row_menu: None,
            drawer_menu: None,
            forget_armed: false,
            hint: None,
            find: baylee_client_core::textbuf::TextBuffer::default(),
            reply: None,
            entry: None,
            field: Field::Composer,
            follow: true,
            at_table: false,
            selection: None,
            marker: None,
            arrivals: Arrivals::default(),
        }
    }
}

impl ChatUi {
    /// The kind of the tab shown.
    #[must_use]
    pub fn tab(&self) -> ChatTab {
        self.view.tab()
    }

    /// Whether the chat holds every key this frame: the composer or one of
    /// the chat's boxes has the caret, or let go of it this frame, or the
    /// keyboard cursor walks its buttons, or a call has them.
    #[must_use]
    pub fn holds_keyboard(&self) -> bool {
        self.has_the_caret() || self.walking || self.calling
    }

    /// Whether one of its boxes has them: `Enter` is that box's then, never
    /// a button's.
    #[must_use]
    pub fn has_the_caret(&self) -> bool {
        self.typing || self.swallow || self.vault_open || self.sheet == Some(sheet::Sheet::Media)
    }

    /// Whether a list is in front of the player.
    #[must_use]
    pub fn shown(&self) -> bool {
        self.open && !self.minimised
    }

    /// The head's minimise button: it folds the open window to its head and,
    /// pressed on the folded head, unfolds it again. (Only the pill stood
    /// for a way back, and the pill is drawn only while the window is
    /// shut, so a folded window could not be opened any more.)
    pub fn toggle_minimised(&mut self) {
        self.minimised = !self.minimised;
        self.typing = false;
    }

    /// Back from the older tables to the tab.
    pub(crate) fn close_older(&mut self) {
        self.older = None;
        self.older_armed = None;
    }

    /// A tab pressed on the folded head opens the window on that tab.
    pub fn unfold(&mut self) {
        self.minimised = false;
    }
}

/// Which of the chat's text boxes has the keys while [`ChatUi::typing`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Field {
    /// The composer.
    #[default]
    Composer,
    /// The friends drawer's search and add box.
    Find,
    /// The one-line answer in a lobby notice.
    Reply,
    /// A private, in-memory history search.
    History,
    /// [`ChatUi::entry`].
    Entry,
}

/// What a small entry box is for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    /// A new group's name.
    NewGroup,
    /// A group's new name.
    Rename(String),
    /// A nickname for a tag.
    Nickname(String),
    /// A friend to invite to a group, by handle.
    InviteToGroup(String),
}

/// A count in the lobby header's chat buttons (the chat window design
/// §4.3), written by the chat without rebuilding the header.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeaderCount {
    /// The chat button's unread count: `· 3`.
    Chat,
    /// The friends button: the friends online, and `•` while something waits;
    /// empty for neither.
    Friends,
}

impl HeaderCount {
    /// An empty count takes no room, not even the gap beside its icon.
    pub(crate) const fn display(words: &str) -> Display {
        if words.is_empty() {
            Display::None
        } else {
            Display::Flex
        }
    }
}

/// A badge beating once after its count rose: its scale swells and settles
/// in [`BadgePulse::SECONDS`] (owner, 15.12.2026), then the component goes.
#[derive(Component, Default)]
pub(crate) struct BadgePulse(f32);

impl BadgePulse {
    /// How long one beat lasts.
    pub(crate) const SECONDS: f32 = 0.24;

    /// The scale `t` seconds into a beat: 1, up to 1.35 and back, no jump.
    pub(crate) fn scale(t: f32) -> f32 {
        let x = (t / Self::SECONDS).clamp(0.0, 1.0);
        1.0 + 0.35 * (std::f32::consts::PI * x).sin()
    }
}

/// Runs the beats.
fn pulse_badges(
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut commands: Commands,
    mut beats: Query<(Entity, &mut BadgePulse, &mut UiTransform)>,
) {
    for (entity, mut beat, mut transform) in &mut beats {
        beat.0 += time.delta_secs();
        if beat.0 >= BadgePulse::SECONDS || prefs.as_ref().is_some_and(|p| p.all().reduce_motion) {
            transform.scale = Vec2::ONE;
            commands.entity(entity).remove::<BadgePulse>();
        } else {
            transform.scale = Vec2::splat(BadgePulse::scale(beat.0));
        }
    }
}

/// The header counts as last written, so a header the lobby draws again
/// starts with them rather than empty for a frame (the flicker of the
/// chat and friends buttons whenever the lobby redrew its header).
static HEADER_COUNTS: std::sync::RwLock<(String, String)> =
    std::sync::RwLock::new((String::new(), String::new()));

/// What the friends button says: how many are online, and a dot while a
/// request waits. Nobody online and nothing waiting says nothing at all.
fn friends_words(online: usize, waiting: bool) -> String {
    match (online, waiting) {
        (0, false) => String::new(),
        (0, true) => "\u{2022}".to_string(),
        (_, false) => online.to_string(),
        (_, true) => format!("{online} \u{2022}"),
    }
}

/// What a header count says now.
pub(crate) fn header_count(count: HeaderCount) -> String {
    let counts = HEADER_COUNTS
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    match count {
        HeaderCount::Chat => counts.0.clone(),
        HeaderCount::Friends => counts.1.clone(),
    }
}

/// What a header button (or the settings row) asked of the chat.
pub(crate) fn header_ask(host: &mut SocialHost, ui: &mut ChatUi, ask: crate::lobby::ShellAsk) {
    use crate::lobby::ShellAsk;
    if !host.active() {
        if host.vault.is_central() && matches!(ask, ShellAsk::Friends | ShellAsk::Chat) {
            host.vault.try_now();
        }
        return;
    }
    match ask {
        // In the waiting room it stands on the page already: the button and
        // `Enter` lead into its field.
        ShellAsk::Chat if ui.room.is_some() => {
            ui.unfold();
            ui.close_older();
            ui.typing = true;
            ui.field = Field::Composer;
        }
        ShellAsk::Chat => {
            if ui.open && !ui.minimised {
                ui.open = false;
                ui.typing = false;
            } else {
                window::open_on_chat(host, ui, None);
                ui.typing = true;
                ui.field = Field::Composer;
            }
        }
        ShellAsk::Friends => ui.drawer = !ui.drawer,
        ShellAsk::ChatPrivacy => ui.sheet = Some(sheet::Sheet::Privacy),
        ShellAsk::ShareTable | ShellAsk::FriendWatch => {
            if let Some(mut settings) = host.machine().map(|m| m.contacts().settings) {
                if ask == ShellAsk::ShareTable {
                    settings.share_table = !settings.share_table;
                } else {
                    settings.friend_watch = !settings.friend_watch;
                }
                host.act(social::Intent::SetSettings(settings));
            }
        }
        ShellAsk::PlayerProfile | ShellAsk::Shortcuts | ShellAsk::Report | ShellAsk::Quit => {}
    }
}

/// The lobby's side of the chat: whether the header draws its buttons, the
/// counts on them, and the shell's `f` and `Enter`.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // a Bevy system: what it reads and writes
fn lobby_side(
    mut lobby: ResMut<LobbyState>,
    destination: Option<Res<State<crate::lobby::destination::Destination>>>,
    mut host: ResMut<SocialHost>,
    mut ui: ResMut<ChatUi>,
    mut counts: Query<(&HeaderCount, &mut Text, &mut Node, Option<&ChildOf>)>,
    mut badges: Query<(&crate::shellkit::role::Role, &mut Visibility)>,
    mut commands: Commands,
    (mut shown, mut listed): (Local<usize>, Local<Option<u64>>),
    mut fired: MessageReader<crate::shellkit::keys::ShellFired>,
    mut typed: MessageReader<bevy::input::keyboard::KeyboardInput>,
    stack: Option<Res<crate::shellkit::keys::ShellStack>>,
    (focus, codes): (
        Option<Res<bevy::input_focus::InputFocusVisible>>,
        Option<Res<ButtonInput<KeyCode>>>,
    ),
    phase: Option<Res<State<crate::DuelPhase>>>,
) {
    use baylee_client_core::shellkeys::ShellAction;
    let exploring = crate::lobby::destination::away(destination)
        && phase
            .as_ref()
            .is_some_and(|p| *p.get() == crate::DuelPhase::Closed);
    let can_contacts = !exploring && lobby.can_use_contacts();
    let header = if !can_contacts {
        None
    } else if lobby.central_ready() {
        Some(true)
    } else {
        host.machine().filter(|m| !m.me().guest).map(|_| true)
    };
    if !can_contacts
        && (ui.open
            || ui.drawer
            || ui.typing
            || ui.sheet.is_some()
            || ui.vault_open
            || ui.row_menu.is_some()
            || ui.drawer_menu.is_some())
    {
        ui.open = false;
        ui.drawer = false;
        ui.typing = false;
        ui.sheet = None;
        ui.vault_open = false;
        ui.row_menu = None;
        ui.drawer_menu = None;
    }
    let settings = host
        .machine()
        .filter(|m| !m.me().guest && (lobby.lobby.can_play_online() || m.me().gateway.is_empty()))
        // A switch sends all settings together. Before the gateway has said
        // them, it would put the defaults in place of the player's own.
        .filter(|m| m.me().gateway.is_empty() || central::settings_known(&host, m))
        .map(|m| m.contacts().settings);
    if lobby.social_settings != settings {
        lobby.social_settings = settings;
    }
    if lobby.chat_header != header {
        // Session readiness never opens a panel. Only an explicit chat/friends
        // action does; arriving at a table must leave the board unobstructed.
        lobby.chat_header = header;
    }
    let at_table = phase.is_some_and(|p| {
        matches!(
            *p.get(),
            crate::DuelPhase::Playing | crate::DuelPhase::Finished
        )
    });
    let asked: Vec<ShellAction> = fired.read().map(|f| f.0).collect();
    let entered = typed.read().any(|k| {
        k.state.is_pressed() && !k.repeat && k.logical_key == bevy::input::keyboard::Key::Enter
    });
    if !at_table && !ui.holds_keyboard() {
        for action in asked {
            if action == ShellAction::Friends && header == Some(true) {
                ui.drawer = !ui.drawer;
            }
        }
        // Enter opens the chat (§12.1) where nothing else would take it: no
        // field has the caret, no sheet or menu stands, no focus ring shows
        // (the walker's Enter is that control's), on a shell screen.
        let free = stack.as_ref().is_some_and(|s| {
            s.live && !s.stack.field && !s.stack.modal && !s.stack.menu && !s.stack.typeahead
        });
        // A chord is another control's (`Ctrl`+`Enter` starts the table).
        let plain = !codes.is_some_and(|codes| {
            codes.any_pressed([
                KeyCode::ControlLeft,
                KeyCode::ControlRight,
                KeyCode::SuperLeft,
                KeyCode::SuperRight,
                KeyCode::AltLeft,
                KeyCode::AltRight,
                KeyCode::ShiftLeft,
                KeyCode::ShiftRight,
            ])
        });
        if entered && plain && free && header.is_some() && !focus.as_ref().is_some_and(|f| f.0) {
            header_ask(&mut host, &mut ui, crate::lobby::ShellAsk::Chat);
            ui.swallow = true;
        }
    }
    let Some(machine) = host.machine() else {
        if lobby.social_unread != 0 || !lobby.social_notices.is_empty() {
            lobby.social_unread = 0;
            lobby.social_notices.clear();
        }
        *listed = None;
        return;
    };
    let lang = lobby.lobby.lang();
    let (unread, _) = machine.unread_where(&social::TabFilter::standard(ChatTab::All));
    // The list is put into words only when the chat changed.
    let me = machine.me();
    let table = machine.table().map(|t| (&t.game, t.watching));
    let revision = window::key_of(&(
        &me.gateway,
        &me.tag,
        table,
        machine.revision(),
        machine.message_clock_offset_ms(),
        lang as u8,
    ));
    if *listed != Some(revision) {
        *listed = Some(revision);
        let notices = waiting(machine, lang);
        if lobby.social_notices != notices {
            lobby.social_notices = notices;
        }
    }
    let asks = |n: &&crate::lobby::Notice| !matches!(n.about, About::Chat(_));
    let total_social_unread = unread as usize + lobby.social_notices.iter().filter(asks).count();
    if lobby.social_unread != total_social_unread {
        lobby.social_unread = total_social_unread;
    }
    let chat = crate::shellkit::header::format_badge_count(unread as usize);
    let contacts = machine.contacts();
    let friends = friends_words(contacts.online_count(), contacts.waiting());
    {
        let mut stored = HEADER_COUNTS
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if stored.0 != chat || stored.1 != friends {
            *stored = (chat.clone(), friends.clone());
        }
    }
    for (count, mut text, mut node, parent) in &mut counts {
        let want = match count {
            HeaderCount::Chat => &chat,
            HeaderCount::Friends => &friends,
        };
        if text.0 != *want {
            text.0.clone_from(want);
        }
        let shown_as = HeaderCount::display(want);
        if node.display != shown_as {
            node.display = shown_as;
        }
        let Some(parent) = parent else {
            continue;
        };
        // A badge stands only while it says something (`header::badge`).
        if let Ok((role, mut vis)) = badges.get_mut(parent.parent())
            && *role == crate::shellkit::role::Role::Count
        {
            vis.set_if_neq(if want.is_empty() {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            });
            if !matches!(count, HeaderCount::Chat) {
                continue;
            }
            // A count that rises beats once (`pulse_badges`); one that
            // falls or stays does not.
            if unread as usize > *shown {
                commands
                    .entity(parent.parent())
                    .insert(BadgePulse::default());
            }
            *shown = unread as usize;
        }
    }
}

/// What waits for the player, for the bell's list: the conversations with
/// something unread, the requests, the invitations.
pub(crate) fn waiting(
    machine: &Social,
    lang: baylee_client_core::i18n::Lang,
) -> Vec<crate::lobby::Notice> {
    use crate::hud::glyph;
    use crate::lobby::Notice;
    use baylee_client_core::i18n::ChatPhrase;
    let view = machine.friends();
    let mut notices: Vec<Notice> = machine
        .waiting()
        .map(|c| {
            let recent = c.lines.iter().rev().find(|line| {
                !line.hidden && line.from_tag().is_some_and(|tag| tag != machine.me().tag)
            });
            let sender = recent
                .and_then(|line| line.from_tag())
                .map(|tag| machine.person(tag));
            let mut text = crate::notices::conversation(Some(machine), &c.id, lang);
            if matches!(c.id, social::ConvId::Group { .. })
                && let Some(who) = &sender
            {
                let name = rows::short_name(&machine.shown_name(who));
                text = ChatPhrase::NoticeInGroup.fill(lang, &[&name, &text]);
            }
            Notice {
                glyph: glyph::CHAT,
                text,
                detail: Some(
                    recent
                        .filter(|_| machine.prefs().toast_text)
                        .and_then(|line| machine.in_short(line, lang))
                        .map(|said| said.text.replace(['\n', '\r'], " "))
                        .filter(|s| !s.trim().is_empty())
                        .unwrap_or_else(|| {
                            ChatPhrase::NoticeUnread.fill_count(
                                lang,
                                usize::try_from(c.unread).unwrap_or(usize::MAX),
                                &[],
                            )
                        }),
                ),
                unread: c.unread,
                about: About::Chat(c.id.clone()),
                at: recent.map(|line| crate::notices::Stamp::message(machine, line.at)),
                sender,
            }
        })
        .collect();
    notices.extend(view.incoming.iter().map(|person| Notice {
        glyph: glyph::USER_PLUS,
        text: rows::short_name(&machine.shown_name(person)),
        detail: Some(ChatPhrase::ContactIncoming.text(lang).into()),
        unread: 0,
        about: About::FriendRequest(person.tag.clone()),
        sender: Some(person.clone()),
        at: None,
    }));
    notices.extend(view.invites.iter().map(|invite| {
        Notice {
            glyph: match invite.to {
                social::Invited::Watch(_) => glyph::EYE,
                social::Invited::Join(_) | social::Invited::Draft(_) => glyph::PLAY,
            },
            text: invite
                .asks()
                .fill(lang, &[&invite.from.handle, &invite.table]),
            detail: None,
            about: About::TableInvite(invite.id.clone()),
            unread: 0,
            sender: Some(invite.from.clone()),
            at: None,
        }
    }));
    notices.extend(view.group_invites.iter().map(|invite| Notice {
        glyph: glyph::FRIENDS,
        text: ChatPhrase::GroupInviteFrom.fill(lang, &[&invite.name, &invite.inviter.handle]),
        detail: None,
        about: About::GroupInvite(invite.group.clone()),
        unread: 0,
        sender: Some(invite.inviter.clone()),
        at: None,
    }));
    notices
}

/// The order things arrived in, for the All tab's merge (§5): never sorted
/// by time, which the host's and the gateway's clocks would disagree on.
#[derive(Debug, Default)]
pub(crate) struct Arrivals {
    next: u64,
    /// Chat lines by key.
    pub(crate) chat: std::collections::HashMap<social::LineKey, u64>,
    /// `(first line index, stamp)`: every log line from that index on (to
    /// the next mark) arrived with that stamp.
    pub(crate) log: Vec<(usize, u64)>,
    /// How long the book was when last looked at.
    log_len: usize,
}

impl Arrivals {
    /// Notes the log's length; new lines get a stamp.
    pub(crate) fn log_grew(&mut self, len: usize) {
        if len < self.log_len {
            // Rewritten (a reconnect replays it): one stamp for all of it.
            self.log.clear();
            self.log_len = 0;
        }
        if len > self.log_len {
            self.next += 1;
            self.log.push((self.log_len, self.next));
            self.log_len = len;
        }
    }

    /// Notes a chat line; a new one gets a stamp.
    pub(crate) fn chat_line(&mut self, key: &social::LineKey) -> u64 {
        if let Some(stamp) = self.chat.get(key) {
            return *stamp;
        }
        self.next += 1;
        self.chat.insert(key.clone(), self.next);
        self.next
    }

    /// The stamp of log line `index`.
    pub(crate) fn log_stamp(&self, index: usize) -> u64 {
        self.log
            .iter()
            .rev()
            .find(|(from, _)| *from <= index)
            .map_or(0, |(_, stamp)| *stamp)
    }
}

/// Tells the chat's light what the chat is doing: whether the composer has the
/// caret, and whether a chat line arrived. A game-log line arriving in the
/// table's window is not a chat line ([`rows::ChatRow`]) and cues nothing.
fn cue_glass(
    ui: Option<Res<ChatUi>>,
    mut caret: ResMut<glass::Caret>,
    arrivals: Query<(), (Added<window::list::Arrive>, With<rows::ChatRow>)>,
    mut arrived: MessageWriter<glass::LineArrived>,
) {
    caret.set_if_neq(glass::Caret(
        ui.is_some_and(|u| u.typing && u.field == Field::Composer),
    ));
    if !arrivals.is_empty() {
        arrived.write(glass::LineArrived);
    }
}

/// Installs the chat: the machine's driver, the window, the drawer, the
/// toasts and the sheets.
pub(crate) fn install(app: &mut App) {
    if app.world().contains_resource::<SocialHost>() {
        return;
    }
    app.init_resource::<SocialHost>()
        .init_resource::<ChatUi>()
        .init_resource::<standing::Connection>()
        .init_resource::<zoom::Zoom>()
        .init_resource::<zoom::Shell>()
        .add_systems(Update, (follow_the_zoom, pulse_badges))
        .add_systems(
            PostUpdate,
            standing::mark_bar.before(bevy::ui::UiSystems::Prepare),
        )
        .add_systems(
            Update,
            (
                driver::drive.run_if(resource_exists::<LobbyState>),
                table_context.run_if(resource_exists::<LobbyState>),
                lobby_side.run_if(resource_exists::<LobbyState>),
                standing::connection.run_if(resource_exists::<LobbyState>),
            )
                .chain(),
        );
    crate::leaving::on_leaving(app, put_away);
    window::install(app);
    app.init_resource::<glass::Caret>()
        .add_message::<glass::LineArrived>()
        .add_systems(Update, cue_glass.before(glass::GlassSystems));
    keys::install(app);
    menu::install(app);
    drawer::install(app);
    crate::notices::install(app);
    sheet::install(app);
    media::install(app);
    call::install(app);
    exchange::install(app);
    vault_ui::install(app);
    #[cfg(not(target_arch = "wasm32"))]
    crate::portraits::install(app);
}

fn put_away(mut host: ResMut<SocialHost>) {
    host.put_away();
}

/// Attaches a hover tooltip that renders in both the lobby (`HoverHint`) and
/// at a game table (`hud::Hint`), including on disabled controls without
/// `UiButton`.
pub(crate) fn hint_bundle(words: impl Into<String>) -> impl Bundle {
    let words = words.into();
    (
        crate::lobby::HoverHint(words.clone()),
        crate::hud::Hint(words),
        Pickable::default(),
        bevy::picking::hover::PickingInteraction::default(),
    )
}

/// The lobby's chat grows with the shell past 1920 × 1080 and with the text
/// step; at the table the HUD's `UiScale` grows it, so the zoom is 1 there.
/// A change takes the lobby's chat surfaces down to be drawn again at it.
#[allow(clippy::type_complexity)] // the surfaces drawn at the zoom
fn follow_the_zoom(
    mut commands: Commands,
    (mut zoom, mut shell): (ResMut<zoom::Zoom>, ResMut<zoom::Shell>),
    (windows, ui): (
        Query<&Window, With<bevy::window::PrimaryWindow>>,
        Option<Res<UiScale>>,
    ),
    settings: Option<Res<crate::settings::ClientSettings>>,
    phase: Option<Res<State<crate::DuelPhase>>>,
    input: Option<Res<crate::shellkit::InputClass>>,
    roots: Query<
        Entity,
        Or<(
            With<window::LobbyChat>,
            With<drawer::FriendsDoor>,
            With<sheet::SheetRoot>,
            With<menu::RowMenu>,
            With<window::FilterDialog>,
        )>,
    >,
) {
    let at_table = phase.is_some_and(|p| *p.get() != crate::DuelPhase::Closed);
    let step = settings
        .as_ref()
        .filter(|_| !at_table)
        .map_or_default(|s| s.text_size);
    // A phone has one chat, in the lobby and at a table: under a finger.
    let now = windows
        .single()
        .ok()
        .map(|w| {
            let space = crate::hud::scale::desktop_space(w, ui.as_deref());
            crate::shellkit::ShellMetrics::of(
                crate::shellkit::Viewport {
                    platform: crate::shellkit::Platform::current(),
                    input: input.as_deref().copied().unwrap_or_default(),
                    ..crate::shellkit::Viewport::desktop(space.x, space.y)
                },
                step,
            )
        })
        .filter(|sizes| !at_table || sizes.on_a_phones_glass())
        .map_or_else(zoom::Shell::at_table, zoom::Shell);
    // The kit's factor makes the zoom: the window's big-screen step times the
    // text step in the lobby, 1 at a table.
    if *shell != now {
        *shell = now;
        for root in &roots {
            commands.entity(root).try_despawn();
        }
    }
    // Another layout is drawn into the window that stands.
    let layout = settings.as_ref().map_or_default(|s| s.chat_layout);
    zoom.set_if_neq(zoom::Zoom::of(&shell.0).set(layout));
}

/// Tells the machine where the player sits: a waiting room, a table being
/// played or watched (from the lobby's seat and its listing), or nowhere.
/// Told only when it changes.
fn table_context(
    lobby: Res<LobbyState>,
    duel: Option<Res<crate::Duel>>,
    phase: Option<Res<State<crate::DuelPhase>>>,
    mut host: ResMut<SocialHost>,
    mut ui: ResMut<ChatUi>,
) {
    if host.machine.is_none() {
        return;
    }
    let at_table = phase.is_some_and(|p| *p.get() != crate::DuelPhase::Closed);
    let next = context_of(&lobby, duel.as_deref().filter(|_| at_table), at_table);
    #[cfg(feature = "dev-control")]
    let next = next.or_else(|| host.staged_table.clone().filter(|_| at_table));
    let draft = lobby.draft_takes_friends();
    if host.machine().and_then(social::Social::draft) != draft.as_deref()
        && let Some(machine) = host.machine.as_mut()
    {
        machine.on_draft(draft);
    }
    let own = host
        .machine()
        .map_or("", |machine| machine.me().handle.as_str());
    let offer = offer_of(&lobby, next.as_ref(), own);
    if host
        .offer
        .as_ref()
        .is_none_or(|(at, told)| *at != lobby.gateway || *told != offer)
        && let Some(machine) = host.machine.as_mut()
    {
        let here = social::doing::origin_of(&lobby.gateway);
        let effects = machine.on_offer(here, offer.clone(), now_ms());
        host.offer = Some((lobby.gateway.clone(), offer));
        host.carry_out(effects);
    }
    if host.table.as_ref() == Some(&next) {
        return;
    }
    let old_conv = host
        .table
        .as_ref()
        .and_then(|t| t.as_ref())
        .and_then(TableContext::table_conv);
    let new_conv = next.as_ref().and_then(TableContext::table_conv);
    host.table = Some(next.clone());
    if let Some(machine) = host.machine.as_mut() {
        let effects = machine.on_table(next);
        host.carry_out(effects);
    }
    if new_conv != old_conv {
        ui.close_older();
    }
    if new_conv.is_some() && new_conv != old_conv {
        ui.open = false;
        ui.typing = false;
        ui.minimised = false;
        window::select_tab(&mut host, &mut ui, ChatTab::Table);
    }
}

/// What of the player's own takes a friend now, as the gateway judges it: a free chair
/// at the table or in the draft they wait in, or a game that may be watched. `own` is
/// what the player is called.
fn offer_of(lobby: &LobbyState, at: Option<&TableContext>, own: &str) -> Option<Invitation> {
    let Some(at) = at else {
        return lobby.draft_offer();
    };
    let game = lobby.lobby.games().iter().find(|g| g.id == at.game)?;
    let free = |s: &baylee_client_core::lobby::GameSeat| {
        s.kind == baylee_client_core::lobby::SeatKind::Human && !s.taken
    };
    let offer = if at.watching || lobby.lobby.offline() {
        return None;
    } else if at.playing {
        game.spectators_allowed.then_some(Offer::Watch)?
    } else {
        game.seats.iter().any(free).then_some(Offer::Join)?
    };
    // A game against the house has no name and is listed with no host.
    let name = if game.name.trim().is_empty() && game.host.is_none() {
        own.to_owned()
    } else {
        baylee_client_core::lobby::strips::table_name(game, lobby.lobby.lang())
    };
    let key = lobby.lobby.key_of(&game.id).cloned();
    Invitation::new(&lobby.gateway, &game.id, &name, offer, game.locked, key)
}

/// The table the lobby says the player is at.
fn context_of(
    lobby: &LobbyState,
    duel: Option<&crate::Duel>,
    at_table: bool,
) -> Option<TableContext> {
    use baylee_client_core::lobby::{Screen, SeatHandover};
    let (game_id, watching) = match lobby.lobby.screen() {
        // Whoever follows a game unseen is at no table: they join no chat and
        // Central tells their contacts of none.
        Screen::Seated(handover)
            if handover.watching()
                && lobby
                    .unseen
                    .as_ref()
                    .is_some_and(|followed| followed.game == handover.game_id) =>
        {
            return None;
        }
        Screen::Seated(handover) if !handover.local => (
            handover.game_id.clone(),
            handover.seat == SeatHandover::WATCH,
        ),
        _ => {
            let room = baylee_client_core::lobby::strips::my_waiting_table(&lobby.lobby)?;
            (room.id.clone(), false)
        }
    };
    let summary = lobby.lobby.games().iter().find(|g| g.id == game_id);
    let mut roster: Vec<social::RosterSeat> = summary.map_or_default(|g| {
        g.seats
            .iter()
            .filter_map(|s| {
                Some(social::RosterSeat {
                    seat: u8::try_from(s.seat).ok()?,
                    handle: s.player.clone()?,
                    team: s.team,
                    guest: s.guest,
                })
            })
            .collect()
    });
    // At the table the roster is the game's own, which a listing that stopped
    // updating when the seat was taken may lag.
    if let Some(statics) = duel.and_then(|d| d.statics.as_ref()) {
        roster = statics
            .seats
            .iter()
            .map(|s| social::RosterSeat {
                seat: s.player.get(),
                handle: s.display_name.clone(),
                team: s.team,
                guest: s.guest,
            })
            .collect();
    }
    let me_seat = if watching {
        None
    } else {
        duel.and_then(|d| d.view.as_ref())
            .map(|v| v.seat.get())
            .or_else(|| {
                summary
                    .and_then(baylee_client_core::lobby::GameSummary::my_seat)
                    .and_then(|s| u8::try_from(s).ok())
            })
    };
    let my_team =
        me_seat.and_then(|seat| roster.iter().find(|s| s.seat == seat).and_then(|s| s.team));
    Some(TableContext {
        game: game_id,
        playing: at_table || summary.is_some_and(|g| g.state == "playing"),
        roster,
        me_seat,
        my_team,
        watching,
        format: summary
            .and_then(baylee_client_core::lobby::play::table_format)
            .map(str::to_owned),
    })
}

/// What `/state.chat` says (the chat window design §13).
#[cfg(all(feature = "dev-control", not(target_arch = "wasm32")))]
pub(crate) fn state_json(host: &SocialHost, ui: &ChatUi) -> serde_json::Value {
    let Some(machine) = host.machine.as_ref() else {
        return serde_json::json!({
            "active": false, "info": format!("{:?}", host.info),
            "restoring": host.vault.busy(),
            "restore_error": host.vault.error.map(|error| format!("{error:?}")),
        });
    };
    let tabs: Vec<serde_json::Value> = machine
        .views(&ui.view, ui.at_table)
        .into_iter()
        .map(|view| {
            let filter = machine.view_filter(&view);
            let (unread, urgent) = machine.view_unread(&view);
            serde_json::json!({
                "name": view.tab().name(), "title": machine.view_title(&view),
                "shown": view == ui.view, "unread": unread, "urgent": urgent,
                "filter": {
                    "global": filter.global, "log": filter.log, "table": filter.table,
                    "team": filter.team, "whispers": filter.whispers,
                    "groups": filter.groups != social::GroupPick::None,
                    "notices": filter.notices, "timestamps": filter.timestamps,
                },
            })
        })
        .collect();
    let composer = machine.composer();
    let friends = machine.friends();
    serde_json::json!({
        "active": true,
        "online": machine.online(),
        "me": machine.me().handle,
        // The contact status: what the player chose (Online, Afk, Offline),
        // what a game gateway is told of it, and do not disturb, which is
        // this device's own.
        "choice": format!("{:?}", machine.choice()),
        "status": format!("{:?}", machine.status()),
        "quiet": machine.quiet(),
        "device": machine.device_id(),
        "key_home": format!("{:?}", machine.encryption_note().home),
        "open": ui.open,
        "tab": ui.tab().name(),
        "tabs": tabs,
        "typing": ui.typing,
        "field": format!("{:?}", ui.field),
        "drawer": ui.drawer,
        "sheet": ui.sheet.as_ref().map(|s| format!("{s:?}")),
        "composer": {
            "target": format!("{:?}", composer.target()),
            "text": composer.text(),
            "suggesting": composer.suggestions().map(|s| s.items.len()),
            "cards": composer.candidates().cards.len(),
            "players": composer.candidates().players.len(),
        },
        "friends": friends.online.iter().chain(friends.offline.iter()).map(|f| serde_json::json!({
            "handle": f.person.handle,
            "status": format!("{:?}", f.presence.status),
            "place": f.presence.place.as_ref().map(|p| format!("{p:?}")),
        })).collect::<Vec<_>>(),
        "incoming": friends.incoming.iter().map(|p| p.handle.clone()).collect::<Vec<_>>(),
        "outgoing": friends.outgoing.iter().map(|p| p.handle.clone()).collect::<Vec<_>>(),
        "groups": machine.contacts().groups.iter().map(|g| serde_json::json!({"id": g.id, "name": g.name, "members": g.members.len()})).collect::<Vec<_>>(),
        "group_invites": machine.contacts().group_invites.iter().map(|i| serde_json::json!({"group": i.group, "name": i.name, "from": i.inviter.handle})).collect::<Vec<_>>(),
        "invites": machine.contacts().invites.iter().map(|i| {
            let (kind, to) = match &i.to {
                social::Invited::Join(game) => ("game", game),
                social::Invited::Watch(game) => ("watch", game),
                social::Invited::Draft(draft) => ("draft", draft),
            };
            serde_json::json!({"id": i.id, "from": i.from.handle, kind: to})
        }).collect::<Vec<_>>(),
        "conversations": machine.conversations().iter().map(|c| serde_json::json!({
            "id": c.id.to_string(),
            "title": c.title,
            "unread": c.unread,
            "lines": c.lines.iter().rev().take(20).rev().map(|l| rows::plain_text(machine, &c.id, l)).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "toasts": host.toasts.len(),
        "table": machine.table().map(|t| serde_json::json!({"game": t.game, "playing": t.playing, "watching": t.watching, "me_seat": t.me_seat})),
    })
}

#[cfg(test)]
mod tests;

/// Clients of their own processes over real servers.
#[cfg(all(
    test,
    not(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))
))]
mod live;
