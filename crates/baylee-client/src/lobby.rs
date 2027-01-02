//! The lobby screen: sign in, pick a deck, take a seat.
//!
//! A plugin of its own, deliberately not part of [`crate::DuelPlugin`]. The
//! duel has to stay embeddable in an application that already has its own
//! front door; this is the front door the standalone client uses when nobody
//! handed it a [`SeatTicket`].
//!
//! Everything that decides lives in [`baylee_client_core::lobby`] and is
//! tested there without a window. What is left here is the part that cannot
//! be: HTTP, a keyboard, and a pile of UI nodes.
//!
//! ```text
//!   Lobby  --LobbyRequest-->  ehttp  -->  gateway
//!     ^                                      |
//!     +---------- LobbyEvent ----- Mailbox <-+
//! ```
//!
//! The one thing the lobby does that the duel cannot undo: on a granted seat
//! it builds a [`NetworkHost`], installs it, and pushes [`DuelCommand::Open`].
//! From that moment the renderer above it cannot tell this game from one a
//! ticket handed it on the command line.

use std::sync::{Arc, Mutex};

use crate::cardmat::{CardUiMaterial, UiCardMaterials, UiCards};
use baylee_client_core as client_core;
use baylee_client_core::deckbuilder::{BuildField, Zone};
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::images::FinishTreatment;
use baylee_client_core::lobby::gateway_info::Probe;
use baylee_client_core::lobby::gateway_list;
use baylee_client_core::lobby::profilebook::Chapter;
use baylee_client_core::lobby::{
    Field, GameMode, GameQuery, GameSummary, Lobby, LobbyEvent, LobbyRequest, MAX_CHAIRS,
    MIN_CHAIRS, Registration, Screen, SeatKind, Tab, Tone,
};
use baylee_client_core::social::Door;
use baylee_client_core::textbuf::{Dir, Step as Reach, TextBuffer};
use baylee_core::ids::PlayerId;
use baylee_core::preset::Finish;
use baylee_engine::win::GameResult;
use bevy::input::keyboard::{Key, KeyboardInput};
// The lobby's tests write wheels in lines and pixels.
#[cfg(test)]
use bevy::input::mouse::MouseScrollUnit;
use bevy::prelude::*;

use crate::hud::{UiFonts, palette, soft_shadow, tf};
use crate::net::{NetworkHost, SeatTicket};
use crate::softkeys::{SoftKey, SoftKeyboard};
use crate::{DuelCommand, DuelPhase, InstalledHost};

pub(crate) mod central;
pub(crate) mod deck_appearance;
pub(crate) mod deck_picker;
pub(crate) mod quick;
pub(crate) mod ranked_profile;

/// The ground the lobby sits on — dark enough that the felt never flashes
/// through on the way into a duel.
const BACKDROP: Color = Color::srgb(0.018, 0.035, 0.09);

/// The starter deck's name, and the section of the acceptance deck file it is
/// copied from. There is no deck builder yet; without this button a fresh
/// account cannot sit down anywhere.
#[cfg(test)]
const STARTER: &str = "Allytifact";

/// The lobby, as a plugin.
///
/// Adds nothing to [`DuelPhase::Playing`]: every system here is gated on the
/// duel being closed, or on it having finished.
#[derive(Default)]
pub struct LobbyPlugin;

pub(crate) mod destination;
mod plugin;
pub(crate) mod scenery;

/// Which of Central's forms went off the stage last, so that it leaves drawn
/// as it stood, with its own way out and no other.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum LeftCentral {
    /// None of them: nothing of Central's is on its way out.
    No,
    /// A form a gateway or a link asked for, with its `‹`.
    WayBack,
    /// The form a launch opens, with its door past the sign-in
    /// (`central::without_account`) and no `‹`.
    Door,
}

#[cfg(test)]
type TestServer = Box<dyn FnMut(LobbyRequest) -> LobbyEvent + Send + Sync>;

/// The lobby's state, plus the gateway it is talking to.
#[derive(Resource)]
#[allow(clippy::struct_excessive_bools)] // independent UI toggles and transport/selection state
pub struct LobbyState {
    pub(crate) central: Option<central::State>,
    /// The browser client's way in (`websign`).
    #[cfg(target_arch = "wasm32")]
    web: websign::Web,
    /// The session's current bearer, for what outlives one: a replay.
    pub(crate) bearer: crate::replay::Bearer,
    /// The renderer-free state machine.
    pub lobby: Lobby,
    /// Only an explicit field activation may raise the native keyboard.
    #[cfg(any(target_os = "android", target_os = "ios"))]
    ime_request: Option<Press>,
    /// Explicitly selected gateway base URL for this session.
    pub gateway: String,
    pub(crate) gateways: Vec<String>,
    /// Picker shortcut for the world that launched this development client.
    /// Never persisted and never a substitute for an authenticated world probe.
    stack_gateway: Option<String>,
    pub(crate) gateway_selected: bool,
    pub(super) left_central: LeftCentral,
    gateway_epoch: u64,
    /// Whether Central calls this account an administrator of this gateway,
    /// which opens the header's door to their page (`manage`); the gateway
    /// itself decides about everything behind it.
    pub(crate) administers: bool,
    /// The account is one of Central's administrators and does not administer
    /// this gateway: Central's part of the administration is theirs here too.
    pub(crate) administers_central: bool,
    /// Their page was asked for, and opens.
    pub(crate) administration: bool,
    /// The game followed unseen, while its table stands.
    pub(crate) unseen: Option<crate::net::Unseen>,
    pub(crate) friend_visit: Option<crate::social::friend_table::Follow>,
    friend_ticket: Option<crate::net::PendingTicket>,
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    pub(crate) adventure: destination::Entry,
    /// What each address said when asked about itself, by address.
    ///
    /// Keyed by the address and not by [`Self::gateway_epoch`]: every saved
    /// address is asked at once, and an answer belongs to its address
    /// whichever one is selected by the time it lands.
    pub(crate) auth_probes: Arc<std::sync::atomic::AtomicUsize>,
    pub(crate) probes: std::collections::HashMap<String, Probe>,
    /// The typed address being asked before it is saved.
    pub(crate) adding: Option<String>,
    /// How often each saved address was signed in to, and which was last.
    /// Written back to the settings file on every use.
    pub(crate) uses: baylee_client_core::lobby::gateway_use::GatewayUses,
    /// The guest this device holds at each gateway, by address (#269), as
    /// the settings file keeps it. Handed to the lobby when its gateway is
    /// chosen.
    pub(crate) guests: std::collections::BTreeMap<String, client_core::lobby::KeptGuest>,
    /// The order the cards of the gateways stand in, and what else their
    /// choice keeps.
    pub(crate) picker: gateway::Picker,
    /// Whether the front door's gear menu is open.
    pub(crate) front_menu: bool,
    /// The source address as a QR code, for the front door's colophon
    /// (#299). `None` until one is made, and for an address that fails the
    /// check at the door.
    pub(crate) source_code: Option<source::Code>,
    /// The Discord invitation as a QR code, for the front door's top-right
    /// tile; made once, `None` until then.
    pub(crate) discord_code: Option<source::Code>,
    /// The `WhatsApp` community invitation as a QR code, for the front door's
    /// top-right tile; made once, `None` until then.
    pub(crate) whatsapp_code: Option<source::Code>,
    /// Baylee's website (`https://baylee.app`) as a QR code; made once.
    pub(crate) website_code: Option<source::Code>,
    /// Which community QR dialog is open over the front door.
    pub(crate) community_dialog: Option<front::CommunityKind>,
    /// The donation figures, and whether the donation sheet is up.
    pub(crate) giving: front::donate::Giving,
    /// Whether the chosen gateway mirrors card art, as its `/auth/config`
    /// said. Used only while signed in there (`systems::art_follows_the_session`).
    pub(crate) art_cache: bool,
    /// Gateway selection whose auth config explicitly accepts a frozen account deck.
    submitted_decks_epoch: Option<u64>,
    casual_worn: Option<std::sync::Arc<http::submitted::worn::Binding>>,
    /// The language the card pool is asked for, from the same setting the
    /// duel reads card text in — a builder in English over a table in German
    /// would be the same card under two names.
    pub lang: String,
    /// Whether a host is already installed for the seat the lobby holds.
    ///
    /// A request still in flight when the seat was granted answers *after*
    /// the connection is made, and without this its reply would run the
    /// same code again — a second socket to the same table, or, when that
    /// second dial fails, a player knocked out of the game they just joined.
    connected: bool,
    /// Whether the back button has already been pressed once on a deck with
    /// unsaved changes. Leaving is one tap away from the busiest corner of
    /// the screen, and a deck is half an hour of work.
    pub(crate) confirm_leave: bool,
    /// The history sheet over the builder asked "Discard changes?" before a
    /// restore would replace the unsaved edits (`DESIGN` §C.3, Q-C3).
    pub(crate) confirm_restore: bool,
    pub(super) confirmation: Option<confirm::Destructive>,
    /// The `baylee:` link that waits for the player, as far as the sign-in
    /// form names it (`links`).
    pub(super) link_waits: front::waiting::LinkWaits,
    /// Mailboxes whose one answer had not come when the client left the
    /// screen (`decks::send_the_deletion`).
    late_mail: Vec<Mailbox>,
    /// The pairing links this client claimed lately (`central::pairing`):
    /// the same link again is dropped without a word.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) claimed_pairings: central::pairing::Claimed,
    /// A friend invite from a link, while Central is asked about it or
    /// takes it up (`invites::link`).
    pub(crate) invite_link: invites::link::Flow,
    /// The deck builder's own view state: its tabs, panes, menus, the
    /// keyboard's place and the save state (`crate::buildui::BuildUi`).
    pub(crate) build: crate::buildui::BuildUi,
    /// The drafts kept on this device (`crate::buildui::draft`).
    pub(crate) drafts: crate::buildui::draft::Drafts,
    /// The deck saves on their way to the gateway.
    pub(crate) deck_saves: baylee_client_core::deckbuilder::saves::SaveLine,
    /// What the import and export dialogs asked of the clipboard and the
    /// file system this frame, for `buildui::transfer::act` to carry out.
    pub(crate) transfer_asks: Vec<crate::buildui::transfer::Ask>,
    /// The system's file dialog: what is asked of it, and its answer.
    pub(crate) files: crate::filepick::Desk,
    /// The account page: what was read of the account, the picture being cut.
    pub(crate) account: crate::account::Desk,
    /// The assistant over the builder's search and the Create-table form
    /// (`assistant`).
    pub(crate) assist: assistant::Assist,
    pub(crate) commander_pick: Option<bool>, // false: primary; true: compatible partner
    pub(crate) hub: Hub,
    /// Shared search/filter/sort state for the reusable `DeckPicker` widget.
    pub(crate) deck_picker: deck_picker::State,
    pub(crate) room_deck_seat: Option<u32>,
    /// The chair whose deck's warnings the player keeps in view or put away.
    room_reasons: room::reasons::Held,
    /// The seat whose optional starting-position editor is expanded.
    pub(crate) room_setup_seat: Option<u8>,
    starts: room::presets::State,
    /// What the assistant proposes for the room, and what came of it.
    room_steps: room::assist::State,
    /// A test's own server, asked in place of a gateway.
    #[cfg(test)]
    server: Option<TestServer>,
    team_batch: Option<room::teams::Batch>,
    ai_decks: room::aidecks::State,
    place_picker: Option<room::places::Picker>,
    room_detail: Option<(String, client_core::lobby::GameSeat)>,
    room_target: Option<room::teams::Edit>,
    room_options: bool,
    pub(crate) room_card_edit: Option<(u8, usize)>,
    /// Whether the room's starting-board card search syntax help is open.
    pub(crate) room_board_syntax: bool,
    /// Whether the settings screen is up, and what it is waiting for.
    settings: SettingsPane,
    /// The language-model seat's panel on the settings screen, opened the
    /// first time the screen is up (`crate::seatpanel`).
    pub(crate) seat: crate::seatpanel::SeatDesk,
    /// The language models this client seats at the table it hosts
    /// (`crate::tableseats`).
    pub(crate) llm: crate::tableseats::TableSeats,
    /// Offline play, once the player has asked for it.
    ///
    /// `Some` is the whole of "this client has no gateway": every request
    /// the lobby makes is answered by it instead of by HTTP, and the seat it
    /// eventually grants is marked local so the shell installs an in-process
    /// engine rather than dialling a socket.
    pub(crate) offline: Option<offline::Offline>,
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    online_mcp: room::mcp::Online,
    /// Only the pairing dialog. Closing it leaves the agent's chair intact.
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    room_mcp_sheet: Option<room::mcp::Sheet>,
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    api: Option<room::api::Sheet>,
    /// Bundled card catalogue and public starters before choosing a gateway.
    pub(crate) local_decks: Option<offline::Offline>,
    /// The header popover that is open (WP0b-3).
    pub(crate) header_menu: Option<header::HeaderMenu>,
    /// The lobby feed was live and is being dialled again: the reconnecting
    /// strip. Written by `feed::feed` only when it turns.
    pub(crate) feed_down: bool,
    /// Retry now was pressed: the feed dials at once.
    pub(crate) retry_feed: bool,
    /// What the player may have missed (`strips::Bell`).
    pub(crate) bell: client_core::lobby::strips::Bell,
    /// Unread social items (chat messages + incoming friend/table/group requests)
    /// routed into the header notification bell.
    pub(crate) social_unread: usize,
    /// The place the waiting room's page keeps for the table's chat
    /// (`social::window::RoomChat`), while there is one.
    pub(crate) room_chat: Option<crate::social::window::RoomChat>,
    /// What social keeps standing in the bell while it is true (unread
    /// messages, friend requests, table and group invitations), each with
    /// its mark.
    pub(crate) social_notices: Vec<header::Notice>,
    /// The bell's line about a newer version, once there is something to do
    /// about it.
    pub(crate) update_notice: Option<header::Notice>,
    /// How far this client's own update is ([`versions`]).
    pub(crate) updating: baylee_client_core::updating::Updating,
    /// The match the ranked search found while the player sat elsewhere, for
    /// the lane of notices; `None` again once it is over or called off.
    pub(crate) ranked_found: Option<uuid::Uuid>,
    /// Asks a header press made of systems it cannot reach (the overlay,
    /// the report form), carried out by `header::carry_out`.
    pub(crate) shell_asks: Vec<header::ShellAsk>,
    /// The chat's buttons in the header (beta.8): `None` with no social
    /// session; `Some(friends)` with one, `friends` for a registered
    /// account. Written by `social` only when it changes.
    pub(crate) chat_header: Option<bool>,
    pub(crate) social_settings: Option<baylee_protocol::social::SocialSettings>,
    /// The harness's memory-only social session, which a `/seed` of friends
    /// or chat lines stands up where the shipped client has none, offline
    /// (`devctl::seed`): contacts are then open, as for a signed-in account.
    #[cfg(feature = "dev-control")]
    pub(crate) seeded_social: bool,
    /// The harness's offline stand-in for an account's play hub
    /// (`/advent {"action":"lobby"}`): the modes' rows and the season's
    /// plaque are drawn as for a signed-in account, with no gateway.
    #[cfg(feature = "dev-control")]
    pub(crate) seeded_activities: bool,
    /// One successful sign-in password, consumed by the local vault worker.
    pub(crate) vault_login: Option<crate::social::vault_access::Login>,
    /// The terms sheet (WG-1, `DESIGN-v5` §11): up after a sign-in the
    /// gateway marks stale, or a kept guest's return to newer terms.
    pub(crate) terms: client_core::terms::Terms,
    /// What the sign-in that is landing said: `terms_stale`, read off the
    /// answer before its event (`front::terms::follow_the_session`).
    pub(crate) terms_stale: Option<bool>,
    /// Whose terms the sheet shows: the gateway's, or Baylee Central's own
    /// first when the sign-in said they wait (`front::terms`).
    pub(crate) terms_subject: front::terms::Subject,
    /// The About sheet is up (the front door's text row, WP1).
    pub(crate) about_open: bool,
    /// Active step of the front-door sign-in / connection / queue progress view.
    pub(crate) auth_step: Option<front::progress::AuthStep>,
    pub(crate) memorial: client_core::memorial::Album,
    /// Caps Lock looks on: a letter arrived upper case with Shift up (the
    /// platform tells the key, not the lock). Shown under a password.
    pub(crate) caps_lock: bool,
    /// The settings screen's section, query and asks (WP5).
    pub(crate) settings_view: SettingsView,
    /// The menu open from a `⋯` or a caret (`menus`).
    pub(crate) menu: Option<menus::ShellMenu>,
    /// The Decks screen's own choices (WP3).
    pub(crate) decks: decks::DecksUi,
    deck_import: decks::migration::Ui,
    /// The Play screen's own choices and sheets (WP2).
    pub(crate) play: play::PlayUi,
    /// The guest book on the painted home.
    pub(crate) book: home::Opened,
    draft: drafting::Desk,
    /// A pretended gateway for the draft, in tests and in the harness.
    #[cfg(any(test, feature = "dev-control"))]
    draft_fixture: Option<drafting::fixture::Pod>,
    /// The LAN party's sheet (`lan`); the party itself is offline play's.
    pub(crate) lan: lan::Desk,
    /// The Replays tab, and a replay being opened.
    pub(crate) replays: replays::ReplaysUi,
    /// What the open book's presses were written for.
    meant: Option<profilebook::Meant>,
    pub(crate) challenges: challenges::Ui,
    pub(crate) ranked: ranked::Ui,
    pub(crate) ranked_net: ranked::native::Worker,
    pub(crate) echoes: echoes::Ui,
    /// The Undo the toast lane offers (S-10).
    pub(crate) undo: Option<decks::Undo>,
    /// The player holds a chair at a waiting room and has stepped away
    /// from it to another screen (M-7): the seated strip shows, and Return
    /// brings the room back.
    pub(crate) room_away: bool,
    /// How many presses it has taken: what one of them changes is shown at
    /// once, also on a page that still comes up (`shell::ui`).
    pub(crate) taken: u64,
    /// A press on the way back to the table that could not be carried out at
    /// once ([`over::go_on`] does the rest).
    pub(crate) returning: over::Returning,
    /// The table it leads to, by its id, once a press has named it.
    pub(crate) returning_to: Option<String>,
    /// Whether the window is one the painted home covers (`home::measure`
    /// follows it): there the home is the way to every mode, and Play's page
    /// holds the tables alone.
    pub(crate) covered: bool,
    /// The room's chair sheet (a language model, desktop builds), by seat.
    pub(crate) chair_sheet: Option<u32>,
    /// Whether the host's choice of formats and ban lists stands open.
    pub(crate) lists_sheet: bool,
    /// The sheet the page of ban lists stands in for (`bans`).
    pub(crate) bans_under: Option<bans::Under>,
    /// What it says of a room until it is applied (`room::table_rules`).
    pub(crate) rules_draft: Option<client_core::lobby::play::TableDraft>,
    /// The chair sheet lists the gateway's hosted models instead.
    pub(crate) hosted_sheet: bool,
    /// The room's seats show their side as a chip that steps on (Set teams).
    pub(crate) teams_edit: bool,
    /// Copy invite was pressed in this room.
    pub(crate) invite_copied: bool,
    /// Text a press asked to put on the clipboard (`parts::write_clipboard`).
    pub(crate) clipboard_out: Option<String>,
    /// Addresses [`source::open`] would have handed to the browser, kept per
    /// app so parallel unit tests never steal each other's clicks.
    #[cfg(test)]
    pub(crate) opened_urls: Mutex<Vec<String>>,
}

/// The settings screen's own state (WP5): which section is shown, what the
/// search holds, a shortcut's refused rebind, and asks for systems a press
/// cannot reach (the display trial, the clipboard).
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct SettingsView {
    /// The section shown.
    pub(crate) section: baylee_client_core::settings_map::Section,
    /// The row a search result jumped to, waiting for layout to scroll it into view.
    pub(crate) jump: Option<baylee_client_core::settings_map::Row>,
    /// A shortcut's rebind refused: the action, the chord and why.
    pub(crate) refused: Option<(
        baylee_client_core::shellkeys::ShellAction,
        baylee_client_core::shellkeys::ShellChord,
        baylee_client_core::shellkeys::Refused,
    )>,
    /// Keep (`true`) or revert the display mode on trial.
    pub(crate) display_answer: Option<bool>,
    /// The page about calls.
    pub(crate) calls: crate::settingsui::calls::Page,
    /// Text to put on the clipboard.
    pub(crate) copy: Option<String>,
    /// The graphics in force, as last seen (a device that never chose
    /// starts from its GPU's preset when it first moves a knob).
    pub(crate) in_use: baylee_client_core::graphics::Graphics,
    /// A language-model profile's sheet is open over the list.
    pub(crate) profile_sheet: bool,
    /// Its Advanced fields are shown.
    pub(crate) profile_advanced: bool,
    /// The screen stands over a table, opened from its game menu
    /// (`table_settings`): only the sections `Section::at_table` admits are
    /// offered. Set while the table plays, and put down with it.
    pub(crate) over_table: bool,
    /// The rules for sorting triggers the game under the screen keeps.
    pub(crate) game_rules: GameRules,
    /// The card cache's block.
    pub(crate) fill: card_fill::FillView,
}
/// The rules for sorting triggers a game keeps, as the settings over its
/// table show them.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum GameRules {
    /// No game stands under the screen.
    #[default]
    NoGame,
    /// So many.
    Kept(usize),
    /// They are to be forgotten, which only the table can do.
    Forgets,
}

impl GameRules {
    /// How many there are to show.
    #[must_use]
    pub(crate) const fn count(self) -> usize {
        match self {
            Self::Kept(count) => count,
            Self::NoGame | Self::Forgets => 0,
        }
    }
}

/// The settings overlay's state.
///
/// Not a `Screen`: the lobby's state machine is about what the *gateway* has
/// told us, and settings are neither asked for nor answered by it. This draws
/// over whatever the lobby was showing and puts it back untouched.
///
/// One enum rather than a flag plus an `Option`, because "waiting for a key
/// while closed" is not a state — and a pair of fields would let it happen,
/// with the symptom that the next key pressed anywhere rebinds something.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum SettingsPane {
    /// Not showing.
    #[default]
    Closed,
    /// Showing.
    Open,
    /// Showing, with one action's row listening for the next keystroke.
    Rebinding(baylee_client_core::prefs::Action),
    /// Showing, with one shortcut's row listening (Settings › Controls).
    RebindingShell(baylee_client_core::shellkeys::ShellAction),
}

impl SettingsPane {
    /// Whether the screen is up at all.
    const fn is_open(self) -> bool {
        !matches!(self, Self::Closed)
    }

    /// The action waiting for a key, if any.
    const fn capturing(self) -> Option<baylee_client_core::prefs::Action> {
        match self {
            Self::Rebinding(action) => Some(action),
            _ => None,
        }
    }

    /// The shortcut waiting for a key, if any.
    const fn capturing_shell(self) -> Option<baylee_client_core::shellkeys::ShellAction> {
        match self {
            Self::RebindingShell(action) => Some(action),
            _ => None,
        }
    }
}

/// The pages of the signed-in hub. The player's decks and games are chapters
/// of their book, which opens over [`Hub::Play`] (`LobbyState::read_book`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Hub {
    Play,
    /// Multiplayer discovery, reached from the account's home.
    Tables,
    /// Explicit connection selection, never the signed-in landing page.
    Gateways,
    Challenges,
    Ranked,
}

impl LobbyState {
    pub(crate) fn central_handle(&self) -> Option<central::Handle> {
        self.central.as_ref().and_then(|state| state.handle.clone())
    }

    /// The settings screen, open at `section`.
    #[cfg(test)]
    pub(crate) fn open_settings_for_test(
        &mut self,
        section: baylee_client_core::settings_map::Section,
    ) {
        self.settings = SettingsPane::Open;
        crate::settingsui::show(self, section);
    }

    /// Whether there is no other gateway to go to: a page plays at the one that
    /// served it.
    #[cfg_attr(not(target_arch = "wasm32"), allow(clippy::unused_self))]
    pub(crate) fn one_gateway(&self) -> bool {
        #[cfg(target_arch = "wasm32")]
        {
            self.web.page
        }
        #[cfg(not(target_arch = "wasm32"))]
        false
    }

    /// Whether the settings screen is up.
    #[must_use]
    pub(crate) fn settings_open(&self) -> bool {
        self.settings.is_open()
    }

    #[cfg_attr(
        any(target_arch = "wasm32", target_os = "android", target_os = "ios"),
        allow(clippy::unused_self)
    )]
    pub(crate) fn mcp_sheet_open(&self) -> bool {
        #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
        {
            self.room_mcp_sheet.is_some() || self.api.is_some()
        }
        #[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
        {
            false
        }
    }

    /// Puts the room's chair sheet away, whichever it is: what a language
    /// model's sheet was choosing goes with it (nothing was started for
    /// it), and so do its open select and the caret in its key box.
    pub(crate) fn close_chair(&mut self) {
        self.chair_sheet = None;
        self.hosted_sheet = false;
        self.llm.close_draft();
        if self.menu.is_some_and(menus::ShellMenu::over_a_sheet) {
            self.menu = None;
        }
        if self.seat.typing() {
            self.seat.blur();
        }
    }

    /// Whether the settings screen is up over a table (`table_settings`).
    #[must_use]
    pub(crate) fn settings_over_table(&self) -> bool {
        self.settings_view.over_table && self.settings.is_open()
    }

    /// Whether one of the lobby's sheets stands over a table: the settings,
    /// or the LAN party's when its host is needed. It has the pointer and the
    /// keys while it does.
    #[must_use]
    pub(crate) fn sheet_over_table(&self) -> bool {
        self.settings_over_table() || self.lan.over_table
    }

    /// Whether a section may be shown where the screen stands: over a
    /// table, only the ones that leave the table where it is.
    #[must_use]
    pub(crate) fn settings_offered(
        &self,
        section: baylee_client_core::settings_map::Section,
    ) -> bool {
        if section == baylee_client_core::settings_map::Section::Account
            && self.lobby.token().is_none()
            && !self.central_ready()
        {
            return false;
        }
        !self.settings_view.over_table || section.at_table()
    }

    /// The table action waiting for a key on the settings screen.
    #[must_use]
    pub(crate) fn settings_capturing(&self) -> Option<baylee_client_core::prefs::Action> {
        self.settings.capturing()
    }

    /// The shortcut waiting for a key on the settings screen.
    #[must_use]
    pub(crate) fn shell_capturing(&self) -> Option<baylee_client_core::shellkeys::ShellAction> {
        self.settings.capturing_shell()
    }

    /// A shortcut's refused rebind: the action and why.
    #[must_use]
    pub(crate) fn shell_refusal(
        &self,
    ) -> Option<(
        baylee_client_core::shellkeys::ShellAction,
        baylee_client_core::shellkeys::Refused,
    )> {
        self.settings_view
            .refused
            .as_ref()
            .map(|(a, _, why)| (*a, *why))
    }

    /// The settings section shown.
    #[must_use]
    pub(crate) fn settings_section(&self) -> baylee_client_core::settings_map::Section {
        if self.settings_offered(self.settings_view.section) {
            self.settings_view.section
        } else {
            baylee_client_core::settings_map::Section::default()
        }
    }

    /// Shows a settings section, if it is offered where the screen stands
    /// ([`Self::settings_offered`]): every road to a section comes here, the
    /// type-ahead and a search result as much as the nav.
    pub(crate) fn set_settings_section(
        &mut self,
        section: baylee_client_core::settings_map::Section,
    ) {
        if self.settings_offered(section) {
            self.settings_view.section = section;
        }
    }

    /// What the settings search holds.
    #[must_use]
    pub(crate) fn settings_query(&self) -> &str {
        self.lobby.field(Field::SettingsSearch)
    }

    /// Sets the settings search.
    pub(crate) fn set_settings_query(&mut self, query: String) {
        if self.settings_query() != query {
            self.lobby.set_field(Field::SettingsSearch, &query);
        }
    }

    /// The display trial's answer, taken once.
    pub(crate) fn take_display_answer(&mut self) -> Option<bool> {
        if self.settings_view.display_answer.is_some() {
            self.settings_view.display_answer.take()
        } else {
            None
        }
    }

    /// A signed-out lobby starting at Baylee Central's sign-in, so the
    /// account's gateways load once signed in. A page that a gateway serves
    /// starts at that gateway.
    #[must_use]
    pub fn new() -> Self {
        let mut state = Self::from_settings(crate::settings::ClientSettings::load());
        if central::here() {
            central::enable(&mut state);
        }
        state
    }

    /// The same, from settings a caller already has.
    ///
    /// Split out because `ClientSettings::load` answers the defaults under
    /// this crate's own tests — deliberately, so that a test cannot pass or
    /// fail on whose machine it runs — and what the stored settings *do* to
    /// this screen is then exactly what no test could reach.
    #[must_use]
    #[allow(clippy::too_many_lines)]
    pub fn from_settings(stored: crate::settings::ClientSettings) -> Self {
        let lang = stored.lang;
        let mut lobby = Lobby::new();
        // The lobby draws itself in this language; `lang` below is the code
        // the *catalog* is asked for. One setting, two readers.
        lobby.set_lang(Lang::of(&lang));
        // The address that signed in here last. Retyping it every launch is
        // the kind of small toll that is paid a hundred times and noticed
        // once — and with it filled in the caret can start where the only
        // thing still missing actually is.
        if !stored.last_username.is_empty() {
            lobby.set_field(Field::Username, &stored.last_username);
            lobby.focus_on(Field::Password);
        }
        lobby.set_gateway_ready(false);
        lobby.set_registration(Registration::Off);
        let raw = crate::settings::gateway_url();
        // In a browser, the gateway that served the page (#327); natively and
        // in Baylee's own page `None`, which changes nothing below. The live gateway's former
        // address, configured or serving the page, is the live gateway
        // (`gateway_list::moved`): its row, its guest, its terms.
        let served = crate::settings::page_origin().filter(|_| !central::here());
        let page = gateway_list::page_gateway(served.as_deref(), &raw)
            .map(|page| gateway_list::moved(&page).to_string());
        let configured = gateway_list::moved(&raw).to_string();
        let gateways = gateway_list::with_page(
            gateway_list::with_pinned(
                stored
                    .gateways
                    .into_iter()
                    .filter_map(|g| gateway::normalize(&g))
                    .collect(),
            ),
            page.as_deref(),
        );
        // The address field offers the configured gateway to save, unless
        // it is saved already (in a release that is the pinned one).
        if !gateways.contains(&configured) {
            lobby.set_field(Field::Gateway, &configured);
        }
        let mut state = Self {
            central: None,
            #[cfg(target_arch = "wasm32")]
            web: websign::Web::new(page.is_some()),
            gateways,
            uses: stored.gateway_uses,
            guests: stored.guests,
            picker: gateway::Picker::default(),
            front_menu: false,
            source_code: None,
            discord_code: None,
            whatsapp_code: None,
            website_code: None,
            community_dialog: None,
            giving: front::donate::Giving::default(),
            art_cache: false,
            submitted_decks_epoch: None,
            casual_worn: None,
            gateway_selected: false,
            stack_gateway: gateway::stack_gateway(&configured),
            left_central: LeftCentral::No,
            gateway_epoch: 0,
            administers: false,
            administers_central: false,
            administration: false,
            unseen: None,
            friend_visit: None,
            friend_ticket: None,
            #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
            adventure: destination::Entry::default(),
            bearer: crate::replay::Bearer::default(),
            auth_probes: Arc::default(),
            probes: std::collections::HashMap::new(),
            adding: None,
            lobby,
            #[cfg(any(target_os = "android", target_os = "ios"))]
            ime_request: None,
            gateway: crate::settings::gateway_url(),
            lang,
            connected: false,
            confirm_leave: false,
            confirm_restore: false,
            confirmation: None,
            link_waits: front::waiting::LinkWaits::default(),
            late_mail: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            claimed_pairings: central::pairing::Claimed::default(),
            invite_link: invites::link::Flow::default(),
            build: crate::buildui::BuildUi::default(),
            drafts: crate::buildui::draft::Drafts::default(),
            deck_saves: baylee_client_core::deckbuilder::saves::SaveLine::default(),
            transfer_asks: Vec::new(),
            files: crate::filepick::Desk::default(),
            account: crate::account::Desk::default(),
            assist: assistant::Assist::default(),
            commander_pick: None,
            hub: Hub::Play,
            deck_picker: deck_picker::State::default(),
            room_deck_seat: None,
            room_reasons: None,
            room_setup_seat: None,
            starts: room::presets::State::default(),
            room_steps: room::assist::State::default(),
            #[cfg(test)]
            server: None,
            team_batch: None,
            ai_decks: room::aidecks::State::default(),
            place_picker: None,
            room_detail: None,
            room_target: None,
            room_options: false,
            room_card_edit: None,
            room_board_syntax: false,
            settings: SettingsPane::Closed,
            seat: crate::seatpanel::SeatDesk::default(),
            llm: crate::tableseats::TableSeats::default(),
            offline: None,
            #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
            online_mcp: room::mcp::Online::default(),
            #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
            room_mcp_sheet: None,
            #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
            api: None,
            local_decks: None,
            header_menu: None,
            feed_down: false,
            retry_feed: false,
            bell: client_core::lobby::strips::Bell::default(),
            social_unread: 0,
            room_chat: None,
            social_notices: Vec::new(),
            update_notice: None,
            updating: baylee_client_core::updating::Updating::default(),
            ranked_found: None,
            shell_asks: Vec::new(),
            chat_header: None,
            social_settings: None,
            #[cfg(feature = "dev-control")]
            seeded_social: false,
            #[cfg(feature = "dev-control")]
            seeded_activities: false,
            vault_login: None,
            terms: client_core::terms::Terms::default(),
            terms_stale: None,
            terms_subject: front::terms::Subject::Gateway,
            about_open: false,
            auth_step: None,
            memorial: client_core::memorial::Album::default(),
            caps_lock: false,
            settings_view: SettingsView::default(),
            menu: None,
            decks: decks::DecksUi::default(),
            deck_import: decks::migration::Ui::default(),
            play: play::PlayUi::default(),
            book: home::Opened::default(),
            draft: drafting::Desk::default(),
            #[cfg(any(test, feature = "dev-control"))]
            draft_fixture: None,
            lan: lan::Desk::default(),
            replays: replays::ReplaysUi::default(),
            meant: None,
            challenges: challenges::Ui::default(),
            ranked: ranked::Ui::default(),
            ranked_net: ranked::native::Worker::default(),
            echoes: echoes::Ui::default(),
            undo: None,
            room_away: false,
            taken: 0,
            returning: over::Returning::No,
            returning_to: None,
            covered: false,
            chair_sheet: None,
            lists_sheet: false,
            bans_under: None,
            rules_draft: None,
            hosted_sheet: false,
            teams_edit: false,
            invite_copied: false,
            clipboard_out: None,
            #[cfg(test)]
            opened_urls: Mutex::new(Vec::new()),
        };
        state.picker.default = stored.default_gateway;
        state.open_the_list();
        state
    }
}

impl Default for LobbyState {
    fn default() -> Self {
        Self::new()
    }
}

impl LobbyState {
    pub(crate) fn displayed_gateways(&self) -> &[String] {
        if let Some(central) = &self.central
            && self.gateways.is_empty()
            && !central.local_gateways.is_empty()
        {
            return &central.local_gateways;
        }
        &self.gateways
    }

    /// The row of the gateway whose origin this is, in the list on screen.
    pub(crate) fn gateway_at(&self, origin: &str) -> Option<usize> {
        let own =
            |url: &String| client_core::social::doing::origin_of(url).as_deref() == Some(origin);
        self.displayed_gateways().iter().position(own)
    }

    /// This device's own gateways: the list on screen, or the one Central's
    /// sign-in set aside while the account's is shown.
    pub(crate) fn device_gateways(&self) -> &[String] {
        if let Some(central) = &self.central {
            return &central.local_gateways;
        }
        &self.gateways
    }
}

// Central is desktop-only; method form keeps callers uniform across targets.
impl LobbyState {
    pub(crate) fn central_pending(&self) -> bool {
        self.central
            .as_ref()
            .is_some_and(|state| state.handle.is_none())
    }

    /// Central's sign-in is shown because the chosen gateway (or a link)
    /// asked for it, so there is a way back to the device's own gateways.
    pub(crate) fn central_bound(&self) -> bool {
        self.central
            .as_ref()
            .is_some_and(|state| state.handle.is_none() && state.has_way_back())
    }

    /// Central is off on a client that has it: the device's own gateways
    /// stand alone, and a press brings the sign-in back
    /// (`central::back_to_sign_in`).
    pub(crate) fn central_off(&self) -> bool {
        self.central.is_none() && central::here()
    }

    /// Which question stands over the lobby, by kind and never by what it
    /// names (dev-control's `/state`).
    #[cfg(all(feature = "dev-control", not(target_arch = "wasm32")))]
    #[must_use]
    pub(crate) fn asking(&self) -> Option<&'static str> {
        self.confirmation
            .as_ref()
            .map(confirm::Destructive::kind)
            .or_else(|| self.pairing().map(|pairing| pairing.stage.kind()))
    }

    /// The sign-in from baylee.app under way, whose panel stands over the
    /// lobby (`central::pairing`).
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn pairing(&self) -> Option<&central::pairing::Pairing> {
        self.central.as_ref()?.pairing.as_ref()
    }

    /// Whether that panel stands: it takes every press and key but its own.
    #[cfg_attr(target_arch = "wasm32", allow(clippy::unused_self))]
    pub(crate) fn pairing_up(&self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        return self.pairing().is_some();
        #[cfg(target_arch = "wasm32")]
        false
    }

    /// Whether the account's own settings can be changed. They are kept with
    /// it at Central, so no gateway has to be connected; one without Central
    /// keeps them for the accounts that sign in there.
    pub(crate) fn signed_in(&self) -> bool {
        self.central_ready() || self.lobby.token().is_some()
    }

    pub(crate) fn central_ready(&self) -> bool {
        self.central
            .as_ref()
            .is_some_and(|state| state.handle.is_some())
    }

    pub(crate) fn central_terms_pending(&self) -> bool {
        central::terms_pending(self)
    }

    pub(crate) fn central_admitting(&self) -> bool {
        self.central.as_ref().is_some_and(|state| state.admitting)
    }

    /// Whether the list offers the guest door of the gateway that turned
    /// this Central account away (`central::guest_door_open`).
    pub(crate) fn central_guest_door(&self) -> bool {
        central::guest_door_open(self)
    }
}

impl LobbyState {
    /// Whether a deck can be saved from here: a gateway with a session, or
    /// the device's own store.
    pub(crate) fn saves_decks(&self) -> bool {
        (!self.gateway.is_empty() && self.lobby.token().is_some())
            || self.offline.is_some()
            || self.central_without_gateway()
    }

    /// Whether a deck save is out to this gateway.
    pub(crate) fn deck_save_out(&self) -> bool {
        self.deck_saves.busy(self.deck_epoch())
    }

    fn deck_epoch(&self) -> u64 {
        if self.has_central_account()
            && let Some(handle) = self.central_handle()
        {
            return handle.library_epoch();
        }
        self.gateway_epoch
    }

    /// Signed in to Baylee Central without an active gateway session.
    pub(crate) fn central_without_gateway(&self) -> bool {
        self.central_ready() && !self.lobby.offline() && self.lobby.token().is_none()
    }

    /// Lobby entry selects a gateway before showing its tables and activities.
    pub(crate) fn showing_gateway_hub(&self) -> bool {
        self.central_without_gateway()
            && !self.book_open()
            && matches!(self.hub, Hub::Play | Hub::Tables | Hub::Gateways)
            && matches!(self.lobby.screen(), Screen::SignIn { .. } | Screen::Table)
    }

    /// Whether the hub draws the Play screen, whose activity rail holds the
    /// Ranked, Tower, Daily and Weekly tiles (`hub::draw`): the Play and
    /// Tables tabs and the Gateways tab once a gateway is entered (Central's
    /// sign-in lands on the Gateways tab, and entering a gateway keeps it
    /// there), and the Challenges tab for a session that cannot enter it.
    #[must_use]
    pub(crate) fn showing_play(&self) -> bool {
        if self.hub == Hub::Challenges {
            return !self.can_enter_challenges();
        }
        // The open book is a page of its own.
        !(self.hub == Hub::Play && self.book_open())
            && matches!(self.hub, Hub::Play | Hub::Tables | Hub::Gateways)
            && !self.showing_gateway_hub()
    }

    /// Whether this session is connected to a live gateway (registered account or guest).
    #[must_use]
    pub(crate) fn can_play_online(&self) -> bool {
        self.lobby.can_play_online()
    }

    /// Whether the play hub draws the modes' rows (and a season's plaque):
    /// an account at a gateway, never a guest, and never in the page of a
    /// gateway, where not one of them can be played (`play::discovery` says so).
    #[must_use]
    pub(crate) fn draws_activities(&self) -> bool {
        #[cfg(feature = "dev-control")]
        if self.seeded_activities {
            return true;
        }
        central::here() && self.can_play_online() && !self.lobby.guest()
    }

    /// Whether Contacts, Friends, and Social chat are available in this session.
    /// Never in the page of a gateway: an account's friends and private messages
    /// are Central's, sealed under keys that page is not given, and the table's chat
    /// wants a device that stays. A page keeps its keys in memory, so every
    /// visit would be another device: one more of the five an account may
    /// have, and one more everybody at the table has to verify.
    #[must_use]
    pub(crate) fn can_use_contacts(&self) -> bool {
        #[cfg(feature = "dev-control")]
        if self.seeded_social {
            return true;
        }
        central::here() && self.lobby.can_use_contacts(self.central_ready())
    }

    /// Whether Central-account features (Daily/Weekly Challenges, Tower Echoes,
    /// Central E2EE Vault) are available in this session.
    #[must_use]
    pub(crate) fn has_central_account(&self) -> bool {
        self.lobby.has_central_account(self.central_ready())
    }

    /// Whether Daily and Weekly Challenges can be entered.
    #[must_use]
    pub(crate) fn can_enter_challenges(&self) -> bool {
        self.lobby.can_enter_challenges(self.central_ready())
    }

    /// Whether a Tower run's own screens are on show outside a duel: its
    /// overview, shop and reward and every other page while a run is
    /// selected (the Tower selects one of the account's runs as their list
    /// arrives), which the score gives the Tower's bed (`music::place`). A
    /// Tower with no run yet keeps the lobby's music.
    #[must_use]
    pub(crate) fn in_tower_run(&self) -> bool {
        self.hub == Hub::Challenges && self.echoes.in_run()
    }

    /// Whether Tower Echoes expeditions can be entered.
    #[must_use]
    pub(crate) fn can_enter_tower(&self) -> bool {
        self.lobby.can_enter_tower(self.central_ready())
    }

    /// Whether the Tower stands in the lobby: an account that may enter it,
    /// at a Central that delegates one (`echoes::Ui::tower_reached`). Its
    /// tile, its collection in the account menu and its key follow this.
    pub(crate) fn tower_live(&self) -> bool {
        self.can_enter_tower() && self.echoes.tower_reached()
    }

    /// Whether server-hosted replays (`GET /replays`) are available.
    #[must_use]
    pub(crate) fn can_use_server_replays(&self) -> bool {
        self.lobby.can_use_server_replays()
    }

    /// Whether gateway-stored deck version history (`GET /decks/{id}/history`) is available.
    #[must_use]
    pub(crate) fn can_use_deck_history(&self) -> bool {
        self.has_central_account() || self.lobby.can_use_deck_history()
    }

    /// Whether gateway banlists (`GET /banlists`) are available.
    #[must_use]
    pub(crate) fn can_use_banlists(&self) -> bool {
        self.offline.is_none() && (self.lobby.can_use_banlists() || self.lobby.awaiting().is_some())
    }

    /// Transitions the lobby state machine to [`Screen::Table`] for a Central
    /// session before a gateway is selected, reading its encrypted library.
    fn ensure_central_lobby(&mut self, mailbox: &Mailbox) {
        if self.central_without_gateway() && matches!(self.lobby.screen(), Screen::SignIn { .. }) {
            let request = self.lobby.enter_central();
            http::dispatch(self, mailbox, request);
        }
    }
}

/// Where a finished HTTP call leaves its answer for the next frame.
///
/// Separate from [`LobbyState`] on purpose: touching it must not count as a
/// change to the lobby, or the UI would rebuild itself every frame.
#[derive(Resource, Clone, Default)]
pub(crate) struct Mailbox(Arc<Mutex<Vec<Reply>>>);

impl Mailbox {
    /// Moves what has come here on to `to`, and says whether anything had.
    fn hand_on(&self, to: &Self) -> bool {
        let come = self
            .0
            .lock()
            .map_or_default(|mut own| std::mem::take(&mut *own));
        let any = !come.is_empty();
        if any && let Ok(mut to) = to.0.lock() {
            to.extend(come);
        }
        any
    }
}

/// Where the chat asked to sit down, and what opens it.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum ChatJoin {
    Table(String, Door),
    Draft(String, Door),
    /// The table is at the gateway of this origin, and the player is not.
    Elsewhere(String),
}

/// Tables and drafts the chat asked to sit down at: a friend's invite's Join
/// (the beta.8 social design §11.7).
#[derive(Resource, Default)]
pub(crate) struct ChatJoins(pub(crate) Vec<ChatJoin>);

/// Sits down where the chat asked, as the listing's Join does.
fn chat_joins(
    mut asks: ResMut<ChatJoins>,
    mut state: ResMut<LobbyState>,
    mailbox: Res<Mailbox>,
    mut prefs: ResMut<crate::prefs::Prefs>,
    mut scrolled: ResMut<Scrolled>,
    mut settings: Option<ResMut<crate::settings::ClientSettings>>,
) {
    if asks.0.is_empty() {
        return;
    }
    if let Some(ChatJoin::Elsewhere(origin)) =
        asks.0.pop_if(|a| matches!(a, ChatJoin::Elsewhere(_)))
    {
        asks.0.clear();
        let (state, scrolled) = (&mut state, &mut scrolled);
        clicks::switch_gateway(state, &mut prefs, scrolled, &mailbox, &mut settings, None);
        // The ring goes to its card and no further: nobody enters it unasked.
        let at = state.gateway_at(&origin);
        state.picker.fresh = at.and_then(|at| state.displayed_gateways().get(at).cloned());
        return;
    }
    state.hub = Hub::Play;
    state.room_away = false;
    for ask in std::mem::take(&mut asks.0) {
        // A table this player waits at keeps its chair behind the draft.
        state.room_away = matches!(ask, ChatJoin::Draft(..)) && state.lobby.awaiting().is_some();
        let request = match ask {
            ChatJoin::Table(game, Door::Ask(name)) => {
                state.play.password_for = Some(game);
                state.play.password_name = Some(name);
                state.lobby.set_field(Field::RoomPassword, "");
                state.lobby.focus_on(Field::RoomPassword);
                None
            }
            ChatJoin::Elsewhere(_) => None,
            ChatJoin::Table(game, door) => state.lobby.join_invited(&game, door),
            ChatJoin::Draft(draft, door) => {
                drafting::join_invited(&mut state, draft, door);
                None
            }
        };
        http::dispatch(&mut state, &mailbox, request);
    }
}

/// What a finished HTTP call hands back.
enum Reply {
    Central(Result<Box<central::Restored>, baylee_account::Error>),
    /// The page's account worker says that nobody is signed in, and why the
    /// last try came to nothing (`central::at_the_door`).
    #[cfg(target_arch = "wasm32")]
    CentralDoor(central::Outside),
    /// What the worker of a sign-in from baylee.app said, by the pairing's
    /// number (`central::pairing`). Not bound to the gateway's epoch: the
    /// pairing lives in Central's state and ends with it.
    #[cfg(not(target_arch = "wasm32"))]
    Pairing(u64, central::pairing::News),
    LibrarySession(central::Handle, Box<Reply>),
    PlayDeck(Box<http::submitted::Prepared>),
    // PLATFORM(browser): lent decks come with the account code.
    PlayDecks(Box<http::submitted::set::Prepared>),
    SubmittedLook(Box<http::submitted::worn::Selection>, Box<Reply>),
    DeckImport(decks::migration::Update),
    /// The gateway refused to renew the bearer: the gateway token may still
    /// carry the session on.
    BearerLost,
    /// Whether the gateway ended a browser's session (`websign::sign_out`).
    #[cfg(target_arch = "wasm32")]
    WebSignedOut(bool),
    /// This browser's sign-in went on with another holder of its cookie
    /// (`websign::leave_the_table`).
    #[cfg(target_arch = "wasm32")]
    WebElsewhere,
    /// A socket closed for good, and this is what the player reads: the
    /// session ends here as after a `401`, but with the reason.
    ClosedSaying(String),
    /// Ignore replies from a gateway selection that has since changed.
    Remote(u64, Box<Reply>),
    /// The outcome of a [`LobbyRequest`].
    Event(LobbyEvent),
    /// A successful authentication's one-shot local-vault handoff.
    VaultLogin(crate::social::vault_access::Login),
    /// Public catalog completion; never starts a second fallback lookup.
    PrintingCatalog(LobbyEvent),
    PoolLanguage(Lang, LobbyEvent),
    /// `GET /auth/config` said who may register.
    Registration {
        registration: Registration,
        art_cache: bool,
        submitted_decks: bool,
        /// Whether it takes guests (#269).
        guests: bool,
        /// Whether it takes Baylee Central sign-ins; a native client then
        /// signs in there through Central (`central::bound`).
        central: bool,
        /// Whether guests are all it takes (`Lobby::guests_only`).
        guests_only: bool,
        /// Whether a page it serves may bring an account (`websign`).
        #[cfg(target_arch = "wasm32")]
        web_sign_in: bool,
    },
    /// The gateway no longer honours the account token we hold.
    Expired,
    /// What an address said when asked about itself.
    Gateway {
        url: String,
        probe: Probe,
        /// How long the answer took, in milliseconds.
        millis: Option<u32>,
    },
    /// `GET /me` (WP0b-3).
    Me(client_core::lobby::strips::Me),
    /// HTTP totals and the snapshot generation at the start of the read.
    Stats(u64, client_core::lobby::strips::LobbyStats),
    /// The terms of use (WG-1): what a sign-in said, and the sheet's
    /// requests' answers (`front::terms`).
    Terms(front::terms::TermsReply),
    /// `GET /auth/config`'s `clocks`: what the Create-table sheet offers.
    Clocks(Vec<client_core::lobby::play::ClockPreset>),
    /// A page of `GET /replays`.
    Replays(client_core::replay::library::ReplayPage),
    /// A page of the archived ones (`?archived=true`).
    ReplaysArchived(client_core::replay::library::ReplayPage),
    /// The page of the account's games (or its archived ones) that was asked
    /// for did not come.
    ReplaysUnread {
        archived: bool,
    },
    /// A replay change the gateway refused (archive, share), in its words.
    ReplayRefused {
        why: String,
    },
    /// What came of the end sheet's consent (§18.2).
    ReplayShare(replays::ShareAnswer),
    /// An auto-save in the deck builder finished. `archived`: the gateway
    /// kept the state it replaced in the deck's history.
    AutoSaved {
        deck_id: Option<String>,
        archived: bool,
    },
    /// Persist this new private deck's reservation before the first cloud write.
    PrivateDeckReserved(Box<client_core::deckbuilder::saves::DeckSave>, uuid::Uuid),
    /// An auto-save did not reach the gateway, or was refused; `why` is
    /// `None` where another reply says what happened.
    AutoSaveFailed {
        why: Option<String>,
    },
}

/// What the shell should make of a successful response body.
#[derive(Clone)]
enum Expect {
    Submitted(Box<http::submitted::worn::Selection>),
    /// `GET /banlists`.
    Banlists,
    /// One list and its cards, and what it was asked for.
    Banlist(client_core::lobby::ListFor),
    /// `204`: this list is gone.
    BanlistDeleted(String),
    /// A table's list; a `404` is a table that has none.
    RoomList,
    /// Which decks a table's AIs draw from; a `404` with no body is a
    /// gateway that knows one deck a chair.
    ChairDecks,
    /// A chair's decks were set; a gateway without the route is told apart.
    ChairChoice,
    Library(client_core::lobby::library::Request),
    /// `{"token":…}`.
    LoggedIn,
    /// `{"token":…, "handle":…}` for a new guest (#269).
    Guest,
    /// A session ended; nothing is read, and nothing is answered.
    LoggedOut,
    /// A deck list.
    Decks,
    /// `{"deck_id":…}` from a new deck, or nothing at all from an edit.
    DeckSaved,
    /// The playable card pool.
    Pool,
    /// Every printing of one card.
    Printings,
    /// One deck, with its rows.
    DeckLoaded,
    /// A deck is gone; the gateway answers `204` with no body.
    DeckDeleted,
    /// The account is gone (#292); the gateway answers `204` with no body.
    AccountDeleted,
    /// A game list.
    Games,
    /// This account's resumable chairs, independent of public lobby pages.
    Seats,
    /// Something at a table changed. The body says what the whole lobby
    /// looks like, which is not the page this client is reading — so it is
    /// the fact that is taken, and the page is asked for again.
    Moved,
    /// A seat handover.
    Seat,
    /// A chair given up; the gateway answers `204` with no body.
    Left,
    /// `GET /lobby/llm-profiles`: `{"profiles": [...]}`.
    HostedProfiles,
}

/// The client stops and the player does not leave: the account stays signed in.
#[cfg(target_arch = "wasm32")]
pub(crate) fn stays_signed_in(world: &World) {
    let state = world.get_resource::<LobbyState>();
    if let Some(handle) = state
        .and_then(|state| state.central.as_ref())
        .and_then(|central| central.handle.as_ref())
    {
        handle.stay_signed_in();
    }
}

pub(crate) mod advent;
mod advent_table;
pub(crate) mod assistant;
#[cfg(not(target_arch = "wasm32"))]
pub mod auto_login;
pub(crate) mod bans;
mod build_press;
pub(crate) mod card_fill;
pub(crate) mod carry;
mod challenges;
mod clicks;
pub(crate) mod confirm;
pub(crate) mod decks;
pub(crate) mod decksave;
pub(crate) mod drafting;
pub(crate) mod echoes;
mod editing;
mod end_screen;
pub(crate) mod entrance;
mod feed;
mod field;
mod focusing;
#[cfg(target_arch = "wasm32")]
mod websign;
pub(crate) use focusing::Primary;
pub(crate) mod header;
pub(crate) use header::Notice;
pub(crate) mod front;
pub(crate) mod ranked;
/// The gateway in words (Settings › Network & Gateway).
pub(crate) fn gateway_facts(state: &LobbyState, lang: Lang) -> String {
    state.gateway_facts(lang)
}
/// The connection's state as text.
pub(crate) fn diagnostics(state: &LobbyState) -> String {
    state.diagnostics()
}
mod gateway;
#[cfg(feature = "dev-control")]
pub(crate) use gateway::Staged as StagedGateway;
pub(crate) mod chat_decks;
mod hint;
mod history;
pub(crate) mod home;
pub(crate) mod http;
mod hub;
pub(crate) mod invites;
mod keyboard;
pub(crate) mod lan;
mod languages;
mod library_ui;
mod links;
#[cfg(all(
    test,
    not(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))
))]
pub(crate) mod live;
// PLATFORM-TODO(browser): administration stays out of the page in 0.6.0, and
// the gateway refuses a browser's requests at `/manage`.
#[cfg_attr(target_arch = "wasm32", path = "lobby/manage/page.rs")]
pub(crate) mod manage;
pub(crate) mod offline;
pub(crate) mod outside;
mod poolfacts;
/// The same localised card names and set filters as the library, without
/// changing the open list or sending the search text anywhere.
pub(crate) fn chat_pool(state: &mut LobbyState, mailbox: &Mailbox) {
    if state.lobby.offline() || state.lobby.token().is_none() {
        return;
    }
    let request = state.lobby.pool_for_the_table();
    dispatch(state, mailbox, request);
    if !state.lobby.builder().pool_facts_asked() {
        poolfacts::ask(state, mailbox);
    }
}
mod press;
pub(crate) mod preview;
mod print_catalog;
mod replay_matchups;
pub(crate) mod replays;
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
mod resume;
mod room;
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
pub(crate) use room::mcp::live_controls as live_mcp_controls;
#[cfg(test)]
pub(crate) use room::page_testing;
pub(crate) use room::teams::tint as team_tint;
mod scrolling;
pub(crate) mod season;
pub(crate) use scrolling::WHEEL_LINE;
pub(crate) mod settings_press;
mod shell;
#[cfg(feature = "dev-control")]
pub(crate) use shell::parting::AtOnce;
pub(crate) use shell::parting::entry;
pub(crate) mod shortcuts;
pub(crate) mod source;
pub(crate) use source::{central_website_url, open_address};
mod systems;
pub(crate) mod table_settings;
pub(crate) mod thumbnails;
mod widgets;

// The shell and the makers every screen builds from, under one roof for the
// modules beside them, which read the lobby through `use super::*`.
#[allow(clippy::wildcard_imports)] // the lobby's own vocabulary
use end_screen::*;
#[allow(clippy::wildcard_imports)] // the lobby's own vocabulary
use field::*;
#[allow(clippy::wildcard_imports)] // the lobby's own vocabulary
use hub::*;
#[allow(clippy::wildcard_imports)] // the lobby's own vocabulary
use shell::*;
#[allow(clippy::wildcard_imports, unused_imports)] // the lobby's own vocabulary
use widgets::*;

/// The end screen's keyboard marker, for the probe and for nothing else.
///
/// A re-export rather than `pub(crate) mod end_screen`, because what `devctl` needs
/// is this one component and none of the several hundred items beside it.
/// `Press` is already re-exported below with the rest of the lobby's
/// vocabulary; this is the half that was private, and it is the half that
/// matters: `devctl`'s `exits` row reports, for every on-screen `Press`,
/// whether it *also* carries `DuelExit`. The two readers of these buttons
/// disagree about which entity is the control — `systems::leave_keys`
/// filters by this marker while `systems::leave_clicks` walks the clicked
/// entity's ancestry — so without the pair a caller cannot tell a way out
/// the keyboard is blind to from one that does not exist (#135).
///
/// Carries `devctl`'s own `cfg` and not a narrower one: the marker is
/// exported for the probe, so it is exported exactly when the probe is
/// compiled. Without this the default build fails on an unused import —
/// which is the same fault as the one that put this commit here, in the
/// other direction, and it was found the same way: by compiling both.
#[cfg(all(feature = "dev-control", not(target_arch = "wasm32")))]
pub(crate) use end_screen::DuelExit;
pub(crate) use field::caret_lit;
#[cfg(any(test, all(feature = "dev-control", not(target_arch = "wasm32"))))]
pub(crate) use shell::LobbyRoot;
#[cfg(all(feature = "dev-control", not(target_arch = "wasm32")))]
pub(crate) use shell::UiRebuilds;

#[cfg(test)]
mod tests;

use clicks::clicks;
use http::{ask_about_registration, ask_about_saved_gateways, dispatch};
use keyboard::keyboard;
use preview::{Hovered, despawn_preview, hovers, preview, scroll_the_preview};
use systems::{
    art_follows_the_session, came_back, leave_clicks, leave_keys, lend_the_pool, poll, softkeys,
    text_follows_the_session, waiting, watch,
};

// The vocabulary the lobby's own halves share, and that `buildui` and
// `settingsui` build their screens out of. Re-exported here so the split
// into files stays an internal matter: every other module still says
// `crate::lobby::button`.

pub(crate) use build_press::BuildPress;
pub(crate) use decks::DecksPress;
pub(crate) use end_screen::EndPress;
pub(crate) use field::{FieldLook, FieldStops, FieldTail, Masked, text_field, text_field_with};
pub(crate) use form::{table_controls, table_sheet};
pub(crate) use front::FrontPress;
pub(crate) use header::{HeaderMenu, HeaderPress, ShellAsk, handle, tools};
pub(crate) use hint::{HoverHint, Uncovered};
pub(crate) use hub::HubPress;
pub(crate) use library_ui::LibraryPress;
pub(crate) use press::{Press, SharedPress};
pub(crate) use preview::{HoverCard, hover_of_card, hover_of_entry, hover_of_index};
pub(crate) use room::RoomPress;
pub(crate) use scrolling::Scrollable;
pub(crate) use scrolling::remember_wheel;
pub(crate) use scrolling::{List, Scrolled};
pub(crate) use settings_press::SettingsPress;
pub(crate) use shell::{Frame, Metrics, PageBody};
pub(crate) use widgets::{button, chip, heading, note, panel, print_mark, row, scroller, spacer};

pub(crate) use crate::deck_frame;
pub(crate) mod scrollbars;

pub(crate) mod button_style;

mod form;
mod localization;
pub(crate) mod memorial;
pub(crate) mod menus;
pub(crate) mod orders;
pub(crate) mod over;
mod parts;
mod play;
pub(crate) mod profilebook;
mod versions;
