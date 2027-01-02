//! The lobby: sign in, pick a deck, take a seat.
//!
//! This is the state machine only. It owns no socket and no HTTP client: it
//! answers a click or a keystroke with a [`LobbyRequest`] the shell is
//! expected to perform, and is fed the outcome back as a [`LobbyEvent`]. That
//! keeps it testable without a renderer or a running gateway, and it is the
//! same split [`crate::interaction`] already draws between the duel's rules
//! and its pixels.
//!
//! The gateway's HTTP surface is mirrored here as plain DTOs. Only one end of
//! the wire should know the field names, and the shell that encodes the
//! request is not it.

mod account;
mod answer;
mod bans;
mod chairdecks;
mod challenge;
mod debug;
pub mod draft;
pub mod gateway_crest;
pub mod gateway_info;
pub mod gateway_list;
pub mod gateway_use;
pub mod heard;
pub mod home;
pub mod hosted;
pub mod library;
pub mod local_table;
pub mod observations;
mod ownlist;
pub mod play;
pub mod profilebook;
pub mod resume;
pub mod room;
mod seating;
pub mod shelf;
pub mod strips;
pub mod tablerules;
mod team_names;
pub mod wanted;

use crate::deckbuilder::DeckBuilder;
use crate::i18n::{Lang, Phrase};
use crate::textbuf::{Dir, Step as Reach, TextBuffer};
use baylee_core::deckdigest::Leader;
use baylee_core::ids::PlayerId;
use baylee_engine::win::GameResult;
use baylee_protocol::names;
use serde::{Deserialize, Serialize};

/// Which screen the lobby is showing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Screen {
    /// Not signed in. `registering` swaps the form between log-in and sign-up.
    SignIn {
        /// Whether the form is creating an account rather than using one.
        registering: bool,
    },
    /// Signed in: the account's decks, and the tables that are open.
    Table,
    /// Building a deck. The builder itself lives on [`Lobby::builder`]: it is
    /// far larger than the other screens' state and outlives a visit, so
    /// leaving the pool in it means coming back costs no round trip.
    Build,
    /// A seat was granted. The shell connects a host and leaves the lobby.
    Seated(SeatHandover),
    /// Watching a game again (`docs/client/replay.md` §"Replays"). The shell
    /// installs a replay host and leaves the lobby; leaving the replay comes
    /// back to the Replays tab. Never [`Screen::Seated`]: the seated strip,
    /// reclaiming a chair and "Play again" would all misfire on a replay.
    Replay(ReplayHandover),
}

/// Which game a replay plays, and how ([`Screen::Replay`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplayHandover {
    /// Where its tape comes from.
    pub source: ReplayRef,
    /// Whose table it draws.
    pub perspective: crate::replay::Perspective,
    /// What a failing check does (the entry's check chose it, §7.1).
    pub verify: crate::replay::Verify,
    /// Opened from a game's end screen (leaving it still goes to the
    /// Replays tab).
    pub from_end_screen: bool,
    /// The seats an AI's account or a language model held.
    pub ai_seats: Vec<u8>,
}

/// Where a replay's tape comes from.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ReplayRef {
    /// A kept record of a game against the house, by its file name.
    Record(String),
    /// A hosted game the account sat in, by its id.
    Hosted {
        /// The gateway's game id.
        game: String,
    },
    /// A record or tape file opened by hand (`BAYLEE_REPLAY`).
    Path(std::path::PathBuf),
    /// The record of the game just played here, held in memory by the shell.
    Memory,
    /// Spectator tape fetched for a visitor, with the return bookmark.
    Visitor {
        /// The public profile that offered it.
        handle: String,
        /// Which Games leaf to return to.
        leaf: usize,
    },
    /// A spectator tape received on the selected gateway. No capability
    /// travels beyond the network request.
    Chat {
        /// The first turn to show, if the tape has it.
        turn: Option<u32>,
    },
}

impl Default for Screen {
    fn default() -> Self {
        Self::SignIn { registering: false }
    }
}

/// A text field on the sign-in form.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Field {
    /// A gateway URL, edited before account sign-in.
    Gateway,
    /// What the saved gateway list is being searched for.
    GatewaySearch,
    /// The name to play under as a guest (#269), on the sign-in form above
    /// its tabs. Optional: the gateway calls a guest `Guest` when it is
    /// left empty. Not drawn while a guest is kept for this gateway, whose
    /// name is already its own.
    GuestName,
    /// The name the account signs in with (#269). Until the end of 2026 an
    /// account from before usernames may type its address here instead.
    #[default]
    Username,
    /// The name other players see. Only asked for when registering.
    DisplayName,
    /// The password. A shell is expected to draw this masked.
    Password,
    /// The password again, when an account is being created: a typo in a
    /// masked field is otherwise a password nobody knows. Only asked for
    /// when registering, and masked like the first.
    PasswordAgain,
    /// A room's password, on the table screen. Not part of the sign-in form
    /// at all — it shares the caret machinery because a client has one caret,
    /// not because the two fields are related.
    RoomPassword,
    /// Public room name.
    RoomName,
    /// The assistant's prompt at the top of the Create-table form
    /// (`crate::assistant`).
    TableAssist,
    /// Host's description of the starting position, separate from table creation.
    RoomAssist,
    /// Editable starting life in the table sheet.
    TableLife,
    /// Decision time in seconds or minutes and seconds.
    TableTime,
    /// Search query for one seat’s starting permanents.
    RoomBoard(u8),
    /// Counter type entered in the selected permanent editor.
    RoomCounter,
    /// Optional team label in the host's team sheet.
    TeamName,
    /// What the table list is being searched for. Also on the table screen,
    /// and also not a sign-in field.
    Search,
    /// What the Decks screen's shelf is being searched for (WP3): the
    /// decks' own box, apart from the tables'.
    DeckSearch,
    /// Optional folder of the deck being filed on the shelf.
    DeckFolder,
    /// Comma-separated private labels; independent of the search box.
    DeckTags,
    /// What the Replays screen's list is being searched for: players and
    /// commanders (`replay::library::Filters::query`).
    ReplaySearch,
    /// Which set a draft is to be opened from: a name, a code or a year.
    DraftSearch,
    /// The password again, asked before the account is deleted (#292). The
    /// confirmation's own box and never the sign-in form's, so a password
    /// half-typed on one is not sent from the other.
    AccountPassword,
    /// What the settings screen is searched for: the same box, caret,
    /// selection and keys as every other field here (owner, 09.10.2026: the
    /// search did not behave like the username). Typed into only while the
    /// settings screen is open ([`Lobby::set_settings_open`]).
    SettingsSearch,
    /// What the page of ban lists is searched for ([`Lobby::open_bans`]).
    BanSearch,
    /// The display name an account without one chooses, on the account page of
    /// the settings. Its own box and not the registration form's, whose rules
    /// it shares.
    OwnName,
}

/// How the line under the form should read.
///
/// Two, and not more. A status line is either the lobby getting on with
/// something or the lobby declining to, and only the second is one a player
/// has to act on — a refusal drawn in the same grey as "signing in…" is a
/// refusal that gets read past. Progress and success share a tone
/// deliberately: three shades on one line is a legend to learn, and "deck
/// saved" needs no colour to be good news.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    /// Something is happening, or has happened.
    #[default]
    Note,
    /// Something was refused, and nothing more will happen until the player
    /// does something about it.
    Refusal,
}

/// The client's own status lines that are no news (owner, 25.11.2026: no
/// notification for having signed in or for playing offline): progress a
/// screen shows by itself, and outcomes the player just caused and can see.
/// A refusal is never quiet, and neither is anything a gateway says.
pub const QUIET: &[Phrase] = &[
    Phrase::SigningIn,
    Phrase::SignedIn,
    Phrase::SignedOut,
    Phrase::PlayingOffline,
    Phrase::PlayingAsGuest,
    Phrase::JoiningAsGuest,
    Phrase::CreatingAccount,
    Phrase::SettingPassword,
    Phrase::OpeningTable,
    Phrase::ArrangingTable,
    Phrase::TakingTheSeat,
    Phrase::SittingDown,
    Phrase::YouAreSeated,
    Phrase::Starting,
    Phrase::PlayingAgain,
    Phrase::LeavingTable,
    Phrase::HandingOver,
    Phrase::RemovingPlayer,
    Phrase::OpeningDeck,
    Phrase::LoadingPool,
    Phrase::SavingDeck,
    Phrase::DeckSaved,
    Phrase::DeletingDeck,
    Phrase::GatewayChecking,
    Phrase::GatewayConnecting,
    Phrase::GatewaySaved,
    Phrase::CentralSigningIn,
];

/// Which way the Tab key moves the caret between fields.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    /// Tab: on to the next field.
    #[default]
    Next,
    /// ⇧Tab: back to the previous one.
    Back,
}

/// What a shell should ask its platform for when a [`Field`] takes the caret.
///
/// A phone raises a different keyboard for an address than for a password,
/// and a password manager has to be told which is which — but "which" is a
/// finer question than "is this masked", which is why the three masked
/// answers below are three variants and not a flag. Asked to fill a password
/// in, a manager offers the one it has; asked for a *new* one, it offers to
/// make one; asked for neither, it stays out of the way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldKind {
    /// A gateway URL; no nickname autofill.
    Url,
    /// The account's username: a plain keyboard, and the saved username to
    /// fill in.
    Username,
    /// A plain name.
    Name,
    /// The account's password, as it already is: masked, and the saved
    /// password to fill in.
    Password,
    /// A password being *chosen*: masked, and a manager should offer to make
    /// one rather than put the old one back.
    NewPassword,
    /// A masked field that is nobody's credential — a room's password, which
    /// a table hands out and everyone at it types. Offering the account's
    /// password here is offering it to the wrong door.
    Secret,
    /// Words for somebody to read, over several lines: a keyboard may correct
    /// them and begin their sentences with a capital.
    Prose,
    /// [`Self::Prose`] that Enter sends.
    Message,
}

/// A guest this device holds for one gateway (#269): its session, which is
/// the whole of the guest, and the handle it is seen by.
///
/// Kept in the settings file per gateway, because a guest has nothing else
/// to come back with: no username and no password. `Debug` leaves the token
/// out, so no log line can carry it.
#[derive(Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct KeptGuest {
    /// The guest's bearer token.
    pub token: String,
    /// What other players see it as, `Guest#1a2b`.
    pub handle: String,
}

impl std::fmt::Debug for KeptGuest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KeptGuest")
            .field("token", &"<token>")
            .field("handle", &self.handle)
            .finish()
    }
}

/// What a list was asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListFor {
    /// To hold the deck in the builder to.
    Deck,
    /// To read or edit.
    Editor,
}

/// How a deck stands in its own format, as `GET /decks` says (`legality`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct DeckLegality {
    /// `legal`, `illegal` or `unknown`; empty from a gateway that does not say.
    #[serde(default)]
    pub standing: String,
    /// What is wrong with it.
    #[serde(default)]
    pub problems: Vec<baylee_cardtext::Problem>,
}

impl DeckLegality {
    /// Whether the gateway says this deck is illegal now.
    #[must_use]
    pub fn illegal(&self) -> bool {
        self.standing == "illegal"
    }

    /// Whether all that is against it is a sideboard its format has none of.
    /// Its main deck plays as it stands: two of the house's own decks are so.
    #[must_use]
    pub fn only_its_sideboard(&self) -> bool {
        use baylee_cardtext::Problem;
        let sideboard = |p: &Problem| matches!(p, Problem::SideboardTooBig { limit: 0, .. });
        !self.problems.is_empty() && self.problems.iter().all(sideboard)
    }
}

/// Reads a format's key as the client compares it: a deck stored as
/// `euhighlander` plays `highlander`, wherever its row comes from. The stored
/// deck keeps its word until its player saves it again.
pub(crate) fn format_key<'de, D: serde::Deserializer<'de>>(from: D) -> Result<String, D::Error> {
    let said = String::deserialize(from)?;
    let key = baylee_cards::formats::canonical_format(&said);
    Ok(if key == said { said } else { key.to_owned() })
}

/// What a table holds a deck to, as the listing says (`rules`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct TableRules {
    /// The format the host named, by Scryfall's key.
    #[serde(default)]
    pub format: Option<String>,
    /// The list a deck must keep to.
    #[serde(default)]
    pub list: Option<TableList>,
    /// All of it: every format admitted, whose bans hold for each and whether
    /// they must be kept. `None` from a gateway before 0.5.0, which has only
    /// the two above ([`Self::all`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terms: Option<baylee_cardtext::TableTerms>,
}

/// The list a table holds decks to, as the caller may see it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct TableList {
    /// Whether it is an official list.
    #[serde(default)]
    pub builtin: bool,
    /// Its name: an official list's is its format's key, and an own list's
    /// is `None` to anyone not at the table.
    #[serde(default)]
    pub name: Option<String>,
    /// The version in force, to those at the table.
    #[serde(default)]
    pub version: Option<i64>,
    /// Whether the game has started and the version stands for good.
    #[serde(default)]
    pub frozen: bool,
}

/// One of the account's saved decks, as `GET /decks` lists it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct DeckSummary {
    /// How it stands in its own format now: a deck may be illegal, and may
    /// become so after a ban, and is told so here.
    #[serde(default)]
    pub legality: DeckLegality,
    /// Opaque id, the handle every other deck call takes.
    pub id: String,
    /// The name the owner gave it.
    pub name: String,
    /// What the deck plays, in the store's spelling (`commander`,
    /// `freeform`, …), and one key where the store has had two
    /// ([`format_key`]).
    #[serde(default, deserialize_with = "format_key")]
    pub format: String,
    /// Number of stored *lines* ("4 Llanowar Elves" is one), not cards.
    #[serde(default)]
    pub cards: usize,
    /// Number of stored sideboard lines.
    #[serde(default)]
    pub sideboard: usize,
    /// Cards in the deck, counting copies: what a player means by "cards".
    #[serde(default)]
    pub copies: u32,
    /// Cards in the sideboard, counting copies.
    #[serde(default)]
    pub side_copies: u32,
    /// The deck's colour identity as `WUBRG` letters; see
    /// [`baylee_core::deckdigest::Digest::identity`] for which cards it is
    /// read off.
    #[serde(default)]
    pub identity: String,
    /// The commanders, for the deck formats that name one — or two, under
    /// the partner rule.
    #[serde(default)]
    pub commanders: Vec<String>,
    /// The same commanders, each with the printing to picture it by.
    #[serde(default)]
    pub leaders: Vec<Leader>,
    /// The last save, in unix seconds (WG-3); zero from an older gateway.
    #[serde(default)]
    pub updated_at: u64,
    /// The copies in it no game takes yet, sideboard and commanders among them.
    #[serde(default)]
    pub unplayable: u32,
    /// The first of those cards by their place in the card ledger. Empty from
    /// a gateway before 0.6.1.
    #[serde(default)]
    pub missing: Vec<u32>,
    /// The picture of a deck without commanders: its signature card,
    /// shaped as a [`Leader`] (WG-3). `None` for a commander deck,
    /// whose [`Self::leaders`] are its picture.
    #[serde(default)]
    pub signature: Option<Leader>,
    /// A client-side estimate from the private deck, absent on gateway rows.
    #[serde(skip)]
    pub style: Option<shelf::portrait::Style>,
    /// Its cards blocked on the gateway that listed it
    /// (`docs/protocol/orders.md` §"Blocked cards"): the gateway refuses
    /// the deck for its tables while any is. Empty from an older gateway,
    /// and for a deck listed offline.
    #[serde(default)]
    pub blocked: Vec<BlockedCard>,
}

/// A card the gateway's operator took out of play there, as `GET
/// /cards/blocked` and a deck row's `blocked` say it
/// (`docs/protocol/orders.md` §"Blocked cards"). Only the gateway acts on
/// it; the client marks it, and a local game never looks.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct BlockedCard {
    /// The card's registry index.
    pub index: u32,
    /// Its English name.
    pub name: String,
    /// Why, in the operator's words.
    #[serde(default)]
    pub reason: String,
    /// When it ends by itself (RFC 3339, UTC); `None` for no end.
    #[serde(default)]
    pub until: Option<String>,
}

impl BlockedCard {
    /// The end as a reader takes it in: `2026-10-20 18:00 UTC`, read off
    /// the gateway's RFC 3339 (`2026-10-20T18:00:00Z`) as it is written;
    /// anything else as it came.
    #[must_use]
    pub fn until_said(&self) -> Option<String> {
        self.until.as_deref().map(|at| {
            match (
                at.get(..10),
                at.get(10..11),
                at.get(11..16),
                at.ends_with('Z'),
            ) {
                (Some(day), Some("T"), Some(time), true) => format!("{day} {time} UTC"),
                _ => at.to_owned(),
            }
        })
    }

    /// The sentence a player reads: which card, why and until when.
    #[must_use]
    pub fn sentence(&self, lang: Lang) -> String {
        match self.until_said() {
            Some(until) => Phrase::CardBlockedUntil.fill(lang, &[&self.name, &self.reason, &until]),
            None => Phrase::CardBlocked.fill(lang, &[&self.name, &self.reason]),
        }
    }
}

/// The fewest chairs a table may have.
pub const MIN_CHAIRS: usize = 2;
/// The most chairs a table may have. The gateway enforces the same bound —
/// which is `GamePreset::validate`'s — and this is what stops a client
/// offering a number that would be refused.
pub const MAX_CHAIRS: usize = 8;

/// Who a chair is meant for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SeatKind {
    /// A person, once one takes it.
    #[default]
    Human,
    /// The house AI, at a named difficulty.
    Ai,
}

/// A seated player's proposal to operate another chair, without any credentials.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct McpOffer {
    /// Opaque identifier bound to this specific proposal.
    pub id: uuid::Uuid,
    /// Index of the proposer in the room.
    pub from: u32,
    /// Whether a local API adapter will drive this seat.
    pub api: bool,
    /// Host consent. Claiming the chair still requires the proposer's session.
    pub approved: bool,
}

/// One room action, with decisions pinned to the exact proposal the user saw.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum McpOfferAction {
    /// Offer a local MCP companion.
    OfferMcp,
    /// Offer a local API connection.
    OfferApi,
    /// Accept this player's proposal.
    Approve {
        /// Offer identifier.
        id: uuid::Uuid,
    },
    /// Withdraw or refuse this proposal.
    Dismiss {
        /// Offer identifier.
        id: uuid::Uuid,
    },
}

/// A seat in a listed game.
#[expect(
    clippy::struct_excessive_bools,
    reason = "a wire DTO: the four flags are four independent answers the \
              gateway sends, and packing them into an enum here would only \
              move the decoding somewhere it cannot be checked against JSON"
)]
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct GameSeat {
    /// Seat number at the table.
    pub seat: u32,
    /// Whether this chair is for a person or for the AI.
    #[serde(default)]
    pub kind: SeatKind,
    /// The AI's difficulty, when it is one.
    #[serde(default)]
    pub ai: Option<String>,
    /// Whether somebody is already sitting there.
    pub taken: bool,
    /// Who is sitting there, by display name. Never an account id: knowing
    /// who is at a table does not require knowing their account.
    #[serde(default)]
    pub player: Option<String>,
    /// Whether a guest sits there, whom nobody can add.
    #[serde(default)]
    pub guest: bool,
    /// Whether the room's list would turn this chair's deck away.
    #[serde(default)]
    pub off_list: bool,
    /// Advisory format violations shared with the host and seated players.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deck_warning: Option<baylee_cardtext::DeckWarning>,
    /// Whether that is the player reading the list.
    #[serde(default)]
    pub you: bool,
    /// Whether the person in this chair arranges the room.
    #[serde(default)]
    pub host: bool,
    /// The deck this chair plays, as far as it is decided.
    #[serde(default)]
    pub deck: String,
    /// Deck format alongside its chosen name.
    #[serde(default, deserialize_with = "format_key")]
    pub format: String,
    /// Whether the chair is settled enough for the game to start.
    #[serde(default)]
    pub ready: bool,
    /// Which team the chair plays for. `None` is a chair on its own side,
    /// which is every chair at a table with no teams on it.
    #[serde(default)]
    pub team: Option<u8>,
    /// Whose seat bridge sits here, by handle: a host's language model on
    /// the host's chair ticket. `None` for every other chair.
    #[serde(default)]
    pub delegated_by: Option<String>,
    /// A participant's pending or accepted delegation proposal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mcp_offer: Option<McpOffer>,
    /// The host explicitly chose a deck. Automatic defaults remain replaceable.
    #[serde(default)]
    pub mcp_deck_locked: bool,
    /// A hosted model ordered for this chair (`hosted`), as the gateway
    /// says it stands; `None` for every other chair.
    #[serde(default)]
    pub hosted: Option<hosted::HostedChair>,
    /// Whether the player reading the list, who hosts the room, may remove
    /// who sits here ([`Lobby::remove_player`]). The gateway's word alone: an
    /// older one never gives it.
    #[serde(default)]
    pub removable: bool,
}

impl GameSeat {
    /// Whether a person could sit down here.
    #[must_use]
    pub fn open(&self) -> bool {
        self.kind == SeatKind::Human && !self.taken
    }
}

/// A table, as `GET /lobby/games` lists it.
#[expect(
    clippy::struct_excessive_bools,
    reason = "a wire DTO, for the reason GameSeat above gives: each flag is \
              one of the row's own answers, and the gateway is what decides \
              how many there are"
)]
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct GameSummary {
    /// Only the people at a Same deck table receive the list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shared_deck: Option<baylee_core::deckrow::SharedDeck>,
    /// Present on capable servers for the room's participants, even when unnamed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub team_names: Option<baylee_protocol::seating::TeamNames>,
    /// Legacy host-only display names. Never accepted from or sent to a gateway.
    #[serde(skip)]
    pub local_team_names: Option<baylee_protocol::seating::TeamNames>,
    /// Only available to a seated player in an ordinary waiting room.
    #[serde(default)]
    pub places: Option<baylee_protocol::seating::SeatLayout>,
    /// Opaque game id.
    pub id: String,
    /// What the host called it. May be empty.
    #[serde(default)]
    pub name: String,
    /// Who arranges it, by display name.
    #[serde(default)]
    pub host: Option<String>,
    /// Whether that is a guest, whom nobody can add.
    #[serde(default)]
    pub host_guest: bool,
    /// Whether the player reading the list is that host.
    #[serde(default)]
    pub yours: bool,
    /// `"waiting"`, `"playing"` or `"over"`.
    pub state: String,
    /// Whether the room asks for a password before letting anyone in. Never
    /// the password itself — the listing is public to every signed-in player.
    #[serde(default)]
    pub locked: bool,
    /// Whether every chair is ready, so the host's start button does
    /// something. Visible to everyone, because a player waiting to start
    /// should be able to see who they are waiting for.
    #[serde(default)]
    pub startable: bool,
    /// Whether this room is the next table of a game that finished.
    ///
    /// The one thing about such a room that cannot be worked out from the
    /// rest of the row: it looks like any other waiting table with this
    /// player's chair already in it, and the button on it has to be *play
    /// again* rather than *ready*. A chair there is reserved until its player
    /// claims it, and only `POST …/rematch` mints the seat token that claim
    /// consists of — pressing ready is answered `200` and changes nothing
    /// anyone can see.
    #[serde(default)]
    pub rematch: bool,
    /// Every seat at the table, taken or not.
    #[serde(default)]
    pub seats: Vec<GameSeat>,
    /// Rules and starting positions advertised by the host.
    #[serde(default)]
    pub setup: baylee_core::preset::RoomSetup,
    /// What the table holds a deck to.
    #[serde(default)]
    pub rules: TableRules,
    /// The pace it plays at; `None` from a gateway that does not say.
    #[serde(default)]
    pub clock: Option<play::TableClock>,
    /// How long a running table had been going when the gateway answered,
    /// in seconds; `None` for a waiting room or a gateway that does not say.
    #[serde(default)]
    pub running_secs: Option<u64>,
    /// Whether a player without a chair may watch it.
    #[serde(default)]
    pub spectators_allowed: bool,
    /// How many watch it now.
    #[serde(default)]
    pub spectators: u32,
    /// The host removed the player reading the list from this table, and
    /// they have not sat down there since: which removal it was, a later one
    /// having a higher number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub removed: Option<u64>,
}

impl GameSummary {
    /// Whether another player can still sit down here.
    #[must_use]
    pub fn joinable(&self) -> bool {
        self.state == "waiting" && self.seats.iter().any(GameSeat::open)
    }

    /// Whether this player could watch it: a table being played that
    /// allows spectators, with no chair of theirs at it.
    #[must_use]
    pub fn watchable(&self) -> bool {
        self.state == "playing"
            && !self.locked
            && self.spectators_allowed
            && self.my_seat().is_none()
    }

    /// Which seat is this player's, if any.
    #[must_use]
    pub fn my_seat(&self) -> Option<u32> {
        self.seats.iter().find(|s| s.you).map(|s| s.seat)
    }

    /// Only the host or the approved proposer of this adapter can claim the seat.
    #[must_use]
    pub fn can_claim_agent(&self, chair: &GameSeat, api: bool) -> bool {
        match chair.mcp_offer {
            None => self.yours,
            Some(offer) => {
                !self.yours
                    && !chair.mcp_deck_locked
                    && offer.api == api
                    && offer.approved
                    && self.my_seat() == Some(offer.from)
            }
        }
    }

    /// Check the displayed offer again before sending a decision. The gateway
    /// separately checks the actual accounts and current occupants.
    #[must_use]
    pub fn may_reply(&self, chair: &GameSeat, action: McpOfferAction) -> bool {
        let Some(me) = self.my_seat() else {
            return false;
        };
        if chair.taken
            || chair.mcp_deck_locked
            || chair.seat >= 8
            || chair.seat == me
            || chair
                .hosted
                .as_ref()
                .is_some_and(hosted::HostedChair::standing)
        {
            return false;
        }
        match (chair.mcp_offer, action) {
            (None, McpOfferAction::OfferMcp | McpOfferAction::OfferApi) => !self.yours,
            (Some(o), McpOfferAction::Approve { id }) => {
                self.yours && !o.approved && o.id == id && me != o.from
            }
            (Some(o), McpOfferAction::Dismiss { id }) => o.id == id && (self.yours || me == o.from),
            _ => false,
        }
    }

    /// This player's own chair, if they are at the table.
    #[must_use]
    pub fn mine(&self) -> Option<&GameSeat> {
        self.seats.iter().find(|s| s.you)
    }

    /// Whether this player has said they are ready.
    #[must_use]
    pub fn i_am_ready(&self) -> bool {
        self.mine().is_some_and(|s| s.ready)
    }

    /// Whether this is the room of the next game and keeps a chair for this
    /// player, who has not taken it: somebody else pressed *play again* first.
    /// There is no ticket to ask back for it. The chair is claimed
    /// ([`LobbyRequest::Rematch`]), which also says *ready*, so what leads
    /// there is called *play again*.
    #[must_use]
    pub fn keeps_my_chair(&self) -> bool {
        self.rematch && self.seated() && !self.i_am_ready()
    }

    /// Whether this player is at the table at all.
    #[must_use]
    pub fn seated(&self) -> bool {
        self.my_seat().is_some()
    }

    /// How the table reads in a list: what it is called, and how full it is.
    ///
    /// *Occupied*, not ready. It used to count ready chairs, which meant the
    /// same thing back when a chair with a deck in it was ready — and stopped
    /// meaning it the moment a player had to say so, at which point a full
    /// table read "0/4 seated".
    #[must_use]
    pub fn headline(&self) -> String {
        let taken = self
            .seats
            .iter()
            .filter(|s| s.taken || s.kind == SeatKind::Ai)
            .count();
        let name = if self.name.trim().is_empty() {
            "table".to_string()
        } else {
            self.name.clone()
        };
        format!("{name}  \u{b7}  {taken}/{} seated", self.seats.len())
    }
}

/// One page of the table list, as `GET /lobby/games` answers it.
///
/// `total` is what the search matched, not what this page holds — the two
/// differ by exactly the rows the client did not ask for, and a pager with no
/// idea how many there are is a Next button that has to be pressed to find
/// out it does nothing.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct GameListing {
    /// This page's tables, in the order the gateway ordered them.
    #[serde(default)]
    pub games: Vec<GameSummary>,
    /// How many tables the search matched altogether.
    #[serde(default)]
    pub total: usize,
    /// Where in that list this page starts.
    #[serde(default)]
    pub offset: usize,
    /// How many rows a page holds.
    #[serde(default)]
    pub limit: usize,
    /// Whether the gateway has an agent to start a game on. A gateway that
    /// predates the field says nothing, which reads as yes: it would answer
    /// `POST /lobby/games` itself.
    #[serde(default = "yes")]
    pub agents_available: bool,
    /// Three exact numbers for the lobby's header (`players_online`,
    /// `tables_waiting`, `games_running`), pushed with every `/lobby/ws` page.
    #[serde(default)]
    pub stats: Option<strips::LobbyStats>,
    /// The tables an administrator closed while this player sat there, for a
    /// while after.
    #[serde(default)]
    pub closed: Vec<ClosedTable>,
    /// What the gateway's administration tells everybody now, the newest
    /// first. The list comes with every push, so one that was put away is
    /// known by its id.
    #[serde(default)]
    pub announcements: Vec<crate::manage::notices::Announcement>,
    /// What the administration said to the table this player sits at, for a
    /// while after, the oldest first.
    #[serde(default)]
    pub lines: Vec<crate::manage::notices::TableLine>,
    /// The version the gateway runs. Only a reason to look for an update
    /// (`docs/client/update.md` §"Updating"); an older gateway says
    /// nothing.
    #[serde(default)]
    pub version: Option<String>,
    /// A newer release than its own that the gateway knows of.
    #[serde(default)]
    pub release: Option<String>,
}

/// A waiting room or a draft an administrator closed.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct ClosedTable {
    /// The id it had.
    pub id: String,
    /// Its name, empty for a room without one.
    #[serde(default)]
    pub name: String,
    /// Why, in the administrator's words.
    #[serde(default)]
    pub reason: String,
}

/// What the lobby last heard about the gateway itself, as opposed to its
/// tables. Both are stored as the bad news, so a lobby that has heard
/// nothing yet offers every door.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Health {
    /// The last listing said no agent is there to start a game on (a server
    /// being updated, say).
    no_agents: bool,
    /// The gateway stopped answering, and nothing has answered since.
    unreachable: bool,
}

/// The default of a field whose silence means yes.
fn yes() -> bool {
    true
}

impl Default for GameListing {
    fn default() -> Self {
        Self {
            games: Vec::new(),
            total: 0,
            offset: 0,
            limit: 0,
            agents_available: true,
            stats: None,
            closed: Vec::new(),
            announcements: Vec::new(),
            lines: Vec::new(),
            version: None,
            release: None,
        }
    }
}

impl GameListing {
    /// A single, whole page of these tables — what a test means when it is
    /// not about paging.
    #[must_use]
    pub fn of(games: Vec<GameSummary>) -> Self {
        let total = games.len();
        Self {
            games,
            total,
            offset: 0,
            limit: PAGE,
            ..Self::default()
        }
    }
}

/// What the client asks a page of the table list for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GameQuery {
    /// Free text, matched against a table's name and its host's.
    pub q: String,
    /// Where the page starts.
    pub offset: usize,
    /// How many rows it holds.
    pub limit: usize,
}

/// How many tables one page of the list holds.
///
/// Smaller than the gateway's own default, because a row here is four lines
/// of chairs rather than one line of text.
pub const PAGE: usize = 8;

/// What the gateway hands back when a seat is granted: everything a client
/// needs to open the duel socket, and nothing else.
#[derive(Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct SeatHandover {
    /// The game to connect to.
    pub game_id: String,
    /// Which seat of it is ours.
    pub seat: u32,
    /// The bearer of that seat. Not the account token — losing it costs one
    /// game, not the account.
    pub seat_token: String,
    /// Whether the game this seat belongs to runs in this process.
    ///
    /// The lobby itself never reads it: a seat is a seat, and every screen
    /// above here is written once. It is here because the *shell* installs a
    /// host for it and the two hosts are not interchangeable — an offline
    /// table has no socket to dial, no ticket a gateway would honour and
    /// nothing to reconnect to. Defaulted on the wire, so a gateway that has
    /// never heard of the field grants an ordinary networked seat.
    #[serde(default)]
    pub local: bool,
}

impl SeatHandover {
    /// The `seat` of a spectator's handover: no chair at all. Its
    /// `seat_token` is then the account's session, which buys the watch
    /// socket's ticket (`docs/protocol/watching.md` §"Spectators
    /// (protocol 26)").
    pub const WATCH: u32 = u32::MAX;

    /// Whether this handover watches rather than sits.
    #[must_use]
    pub const fn watching(&self) -> bool {
        self.seat == Self::WATCH
    }
}

/// What a new table is opened against.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameMode {
    /// The house AI takes the other seat and the game starts at once.
    Ai,
    /// The table waits for a second human.
    Open,
}

impl GameMode {
    /// The string the gateway expects in `mode`.
    #[must_use]
    pub fn wire(self) -> &'static str {
        match self {
            Self::Ai => "ai",
            Self::Open => "open",
        }
    }
}

/// A call the shell should make on the lobby's behalf.
#[derive(Clone, PartialEq, Eq)]
pub enum LobbyRequest {
    /// Account library operation.
    Library(library::Request),
    /// `POST /auth/register`.
    Register {
        /// The username to sign in with, as the rule folded it.
        username: String,
        /// The name other players will see.
        display_name: String,
        /// The password to set.
        password: String,
    },
    /// `POST /auth/login`.
    LogIn {
        /// The username, or until the end of 2026 an account's address.
        username: String,
        /// Its password.
        password: String,
    },
    /// `POST /auth/password` (beta.8): the account an admin reset chooses
    /// its own password, and is answered a session as a sign-in is.
    ChangePassword {
        /// The username, as it was signed in with.
        username: String,
        /// The password the admin gave.
        password: String,
        /// The one chosen.
        new_password: String,
    },
    /// `POST /auth/guest` (#269): a new guest, and its session.
    PlayAsGuest {
        /// The name to be seen by, or `None` for the gateway's `Guest`.
        display_name: Option<String>,
    },
    /// `POST /auth/logout`: the session that was just signed out of ends on
    /// the gateway too, and a guest's with the guest. Carries its token,
    /// because the lobby has already forgotten it; nothing comes back.
    LogOut {
        /// The session to end.
        token: String,
    },
    /// `POST /lobby/depart`: this player leaves every room and running
    /// game they sit in, on purpose (`docs/protocol/seat-socket.md`
    /// §"Leaving, and losing the connection"); the house takes a running
    /// chair at once. Sent when a player leaves a table from its game
    /// menu (report 33). Nothing comes back.
    Depart {
        /// The session that leaves.
        token: String,
    },
    /// `GET /decks`.
    ListDecks,
    /// `GET /pool` — every card a deck may be built from.
    LoadPool,
    /// `GET /printings` — every printing of one card, for the picker.
    LoadPrintings {
        /// Registry index of the card being picked for.
        card: u32,
    },
    /// `GET /decks/{id}` — one deck, with its rows, for editing.
    LoadDeck {
        /// Which deck.
        deck_id: String,
    },
    /// `GET /banlists`: the lists this account may use.
    ListBanlists,
    /// `GET /banlists/{id}`: one list and its cards.
    LoadBanlist {
        /// Which list.
        id: String,
        /// What it is asked for.
        into: ListFor,
    },
    /// `POST /banlists` with `copy_of`: a list of one's own from another.
    CopyBanlist {
        /// The list to copy.
        id: String,
        /// What the copy is called.
        name: String,
        /// The format it is for.
        format: String,
    },
    /// `POST /banlists`, or `PUT /banlists/{id}` for one that has an id.
    SaveBanlist {
        /// The list to overwrite, or `None` to make one.
        id: Option<String>,
        /// Its name.
        name: String,
        /// The format it is for.
        format: String,
        /// Every card on it, by oracle id.
        entries: Vec<(String, baylee_cardtext::ListStatus)>,
    },
    /// `DELETE /banlists/{id}`.
    DeleteBanlist {
        /// Which list.
        id: String,
    },
    /// `POST /lobby/games/{id}/list`: what a room holds a deck to.
    ChooseRoomList {
        /// The room.
        game_id: String,
        /// The list, or `None` for a table that takes every deck.
        list_id: Option<String>,
    },
    /// `POST /lobby/games/{id}/list` with all a host can say of it.
    ChooseRoomRules {
        /// The room.
        game_id: String,
        /// The formats, whose bans and whether they must be kept.
        rules: baylee_cardtext::RulesPick,
    },
    /// `GET /lobby/games/{id}/list`: the table's list, for those at it.
    LoadRoomList {
        /// The room.
        game_id: String,
        /// For which of several admitted formats.
        format: Option<String>,
    },
    /// `GET /lobby/games/{id}/decks`: which decks its AIs draw from.
    LoadChairDecks {
        /// The room.
        game_id: String,
    },
    /// `POST /lobby/games/{id}/chairs/{seat}/decks`: the decks a chair
    /// without a person draws one of at the start.
    SetChairDecks {
        /// The room.
        game_id: String,
        /// The chair.
        seat: u32,
        /// This account's own decks and the shared shelf's, by id.
        decks: Vec<String>,
    },
    /// `POST /decks`, or `PUT /decks/{id}` when editing an existing one.
    SaveDeck {
        /// The deck to overwrite, or `None` to create one.
        deck_id: Option<String>,
        /// The deck's name.
        name: String,
        /// Its rows, each `"N Card Name"`.
        cards: Vec<String>,
        /// Its sideboard rows, in the same form.
        sideboard: Vec<String>,
        /// The cards that lead it, when it is a commander deck.
        commanders: Vec<String>,
        /// What it plays, by Scryfall's key; `None` leaves that to the gateway.
        format: Option<String>,
    },
    /// `DELETE /decks/{id}`.
    DeleteDeck {
        /// Which deck.
        deck_id: String,
    },
    /// `DELETE /account` (#292): the signed-in account, for good.
    DeleteAccount {
        /// A registered account's password, asked again. A guest sends none.
        password: Option<String>,
    },
    /// `GET /lobby/games` — one page of it.
    ListGames(GameQuery),
    /// `GET /lobby/seats` — this account's resumable chairs, regardless of
    /// public lobby search and pagination.
    ListSeats,
    /// `POST /lobby/games`.
    CreateGame {
        /// The deck to sit down with.
        deck_id: String,
        /// Against the house, or against whoever shows up.
        mode: GameMode,
        /// How many chairs the table has. Ignored for [`GameMode::Ai`],
        /// which is a whole table decided in one request.
        chairs: usize,
        /// What to call it in the list.
        name: String,
        /// A password for the room. Empty leaves it open.
        password: String,
        /// A preset name or an exact duration. None uses the gateway default.
        clock: Option<play::ClockChoice<String>>,
        /// The house AI's difficulty for [`GameMode::Ai`]; `None` is the
        /// gateway's (steady).
        ai: Option<String>,
        /// Whether players without a chair may watch
        /// (`docs/protocol/watching.md` §"Spectators (protocol 26)").
        spectators: bool,
    },
    /// `POST /lobby/games/{id}/join`.
    JoinGame {
        /// The table to sit down at.
        game_id: String,
        /// The deck to bring.
        deck_id: String,
        /// Which chair, or the first free one.
        seat: Option<u32>,
        /// The room's password, for a locked room.
        password: String,
        /// A friend's table invite (beta.8 social §8.3): it stands in for
        /// the password and is spent by the join. Additive: an older
        /// gateway ignores it.
        invite: Option<String>,
    },
    /// `POST /lobby/games/{id}/seat` — the ticket for a chair this player is
    /// already sitting in.
    ///
    /// Not a join: it brings no deck and takes no chair, because the chair is
    /// already theirs. A seat token is issued once and the gateway keeps only
    /// its hash, so a client that restarts has lost it — and `join` then
    /// refuses, which is how a player came to watch their own table run
    /// without them. Its reply is a [`LobbyEvent::Seated`] like any other, so
    /// everything downstream of a seat ticket is already written.
    TakeSeat {
        /// The table this player has a chair at.
        game_id: String,
    },
    /// Offer or approve a participant-run companion.
    McpOffer {
        /// Current waiting room.
        game_id: String,
        /// Empty chair.
        seat: u8,
        /// The participant's request or the host's decision.
        command: McpOfferAction,
    },
    /// Request a move, decide a swap or arrange the table's seats.
    Seating {
        /// The waiting room.
        game_id: String,
        /// A choice bound to a specific seating revision.
        command: baylee_protocol::seating::SeatCommand,
    },
    /// Rename an existing team on a gateway that advertises support for labels.
    RenameTeam {
        /// The host's current waiting room.
        game_id: String,
        /// Display change bound to the current team revision.
        command: baylee_protocol::seating::TeamNameCommand,
    },
    /// `POST /lobby/games/{id}/seats/{seat}` — arrange one chair.
    SetSeat {
        /// The table.
        game_id: String,
        /// The chair.
        seat: u32,
        /// Make it a person's or the AI's. `None` leaves it alone.
        kind: Option<SeatKind>,
        /// Which difficulty an AI chair plays at.
        ai: Option<String>,
        /// The deck the chair plays.
        deck_id: Option<String>,
        /// Which team the chair plays for. Teams are numbered from 1 and
        /// `0` puts the chair back on its own side, so that "leave it alone"
        /// stays the absent field it is for everything else here.
        team: Option<u8>,
    },
    /// Atomically updates the shared room configuration.
    ConfigureRoom {
        /// Waiting room id.
        game_id: String,
        /// Host settings; server checks authority and all bounds.
        update: baylee_core::preset::RoomUpdate,
    },
    /// `POST /lobby/games/{id}/ready` — say whether this player is ready.
    SetReady {
        /// The table.
        game_id: String,
        /// Ready, or taking it back.
        ready: bool,
    },
    /// `POST /lobby/games/{id}/start` — the host's go.
    StartGame {
        /// The table to start.
        game_id: String,
    },
    /// `POST /lobby/games/{id}/host` — hand the room to another chair.
    HandOver {
        /// The table.
        game_id: String,
        /// The chair that takes it over.
        seat: u32,
    },
    /// `POST /lobby/games/{id}/remove` — take a seated player's chair back.
    RemovePlayer {
        /// The table.
        game_id: String,
        /// The chair.
        seat: u32,
        /// Who sits there, as the listing the host read had it: a chair
        /// that has changed hands since is left alone.
        player: String,
    },
    /// `POST /lobby/games/{id}/leave` — give up a chair, or close the room.
    LeaveGame {
        /// The table to get up from.
        game_id: String,
    },
    /// `POST /lobby/games/{id}/rematch` — take a chair at the next table.
    ///
    /// It answers a seat ticket like a join does, so its reply is
    /// [`LobbyEvent::Seated`] and everything downstream of that is already
    /// written. `game_id` is either end of the pair — the game that just
    /// finished, which is what the player pressing it from the veil has, or
    /// the room it opened, which is what a player back in the lobby sees.
    Rematch {
        /// The finished game, or the room opened from it.
        game_id: String,
    },
    /// `GET /lobby/llm-profiles`: the hosted models the gateway offers.
    HostedProfiles,
    /// `POST /lobby/games/{id}/chairs/{seat}/hosted`: the host orders one.
    OrderHosted {
        /// The table.
        game_id: String,
        /// The chair.
        seat: u32,
        /// The profile's id.
        profile: String,
    },
    /// `DELETE /lobby/games/{id}/chairs/{seat}/hosted`: the host takes the
    /// chair back.
    CancelHosted {
        /// The table.
        game_id: String,
        /// The chair.
        seat: u32,
    },
}

pub use chairdecks::{ChairDecks, ListedDeck, Reading, ShelfVerdict, Support, TableDecks};
mod event;
pub use event::LobbyEvent;

/// Who performs the requests this lobby produces.
///
/// Three states, not a token beside a flag, which is four — and the fourth
/// is a lobby holding an account it never sends anything to. It also splits
/// the two questions the token alone was answering: "is there an account"
/// (a keymap and standing orders to attach, which the shell asks) and "is
/// there anybody at all to ask", which every intent method here asks. Online
/// those are one question. Offline they are not, and reading the first as
/// the second left the deck list as the last screen offline — the builder,
/// the room, ready and start one dead button each.
#[derive(Clone, Default)]
enum Performer {
    /// Nobody yet: the sign-in screen.
    #[default]
    Nobody,
    /// A gateway, holding the account's bearer token.
    Gateway(String),
    /// A gateway, holding a guest's (#269): the session that is the whole of
    /// the guest.
    Guest(String),
    /// This process, with no account behind it.
    Offline,
    /// Signed in to Baylee Central before a gateway is chosen: local decks
    /// and builder work while the Play tab shows the gateway list.
    Central,
}

/// Who may make an account on a gateway, as its `GET /auth/config` (and
/// `GET /info`) says: `registration`, `open` or `off`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Registration {
    /// Anybody.
    #[default]
    Open,
    /// Nobody.
    Off,
}

impl Registration {
    /// What a gateway said: its `registration`, when it names one of the
    /// two, else its older `registration_enabled`, which a gateway from
    /// before the word sends alone. A word this client does not know is
    /// read by that older answer as well, so a gateway newer than this
    /// client is never taken for a closed one it is not. An older gateway's
    /// `invite` is such a word: this client offers what the flag and the
    /// gateway's other fields say, sends no key, and a refusal the gateway
    /// then sends is said as the gateway's own sentence.
    #[must_use]
    pub fn read(registration_enabled: bool, registration: Option<&str>) -> Self {
        match registration {
            Some("open") => Self::Open,
            Some("off") => Self::Off,
            _ if registration_enabled => Self::Open,
            _ => Self::Off,
        }
    }
}

/// Who a gateway lets in, from its `GET /auth/config`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Doors {
    /// Who may register.
    registration: Registration,
    /// Whether it takes guests (#269).
    guests: bool,
    /// Whether guests are all it takes: no sign-in and no sign-up reach it.
    guests_only: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum GatewaySelection {
    #[default]
    Missing,
    Selected,
}

/// The lobby's whole state.
///
/// One request is in flight at a time ([`Lobby::busy`]): every intent method
/// returns `None` while one is, so a double click cannot open two tables.
#[derive(Clone, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent facts about the session and the request in flight"
)]
pub struct Lobby {
    /// Moves at each sign-in and not when a bearer renews: what tells a new
    /// session from the same one under a new token.
    session_serial: u64,
    /// Seconds until the bearer wants renewing; `None` for one that does not.
    renew_in: Option<f32>,
    /// Why a table's list last turned a deck away, until it is put away.
    refusal: Option<baylee_cardtext::DeckRefusal>,
    /// The list of the table this player sits at, as last read: what those
    /// at the table may see.
    room_list: Option<baylee_cardtext::ListBody>,
    /// Which decks this table's AIs draw from, as last read.
    sets: chairdecks::Sets,
    library: library::Library,
    copied_deck: Option<String>,
    /// A deck was asked for from its tile and has not landed: a failure takes
    /// the player back to the list instead of leaving an empty builder.
    opening_deck: bool,
    /// The list of the deck being played, for the table.
    own_list: ownlist::OwnList,
    /// A house deck just copied by **Add and use**: once the list names it,
    /// it becomes the next game's deck.
    use_once_listed: Option<String>,
    /// A deck whose deletion waits for its Undo (S-10): off the shelf, not
    /// yet off the gateway.
    staged_delete: Option<String>,
    /// This session's finished games, newest first (Play's Recent games).
    recent: Vec<play::RecentGame>,
    /// Only counters from finished games in this session, never serialized.
    observations: observations::Session,
    /// The clocks the gateway offers (`GET /auth/config`'s `clocks`).
    clocks: Vec<play::ClockPreset>,
    /// What tables the gateway in use opens (`GET /info`).
    hosts: gateway_info::Hosts,
    /// Rules the Create-table sheet chose, applied once the room is open.
    pending_setup: Option<baylee_core::preset::RoomSetup>,
    /// What that table holds a deck to, sent after its setup.
    pending_rules: Option<baylee_cardtext::RulesPick>,
    /// Each chair's team there, dealt last, from the last chair down.
    pending_sides: Vec<u8>,
    screen: Screen,
    focus: Field,
    username: TextBuffer,
    guest_name: TextBuffer,
    gateway_url: TextBuffer,
    gateway_search: TextBuffer,
    gateway_selection: GatewaySelection,
    display_name: TextBuffer,
    password: TextBuffer,
    password_again: TextBuffer,
    room_password: TextBuffer,
    /// The password of the player's table, while they have a chair there, for the
    /// friends they invite; and the one a request on its way was sent with.
    key: Option<(String, crate::social::Key)>,
    key_asked: Option<crate::social::Key>,
    room_name: TextBuffer,
    /// The assistant's prompt over the Create-table form, at most
    /// [`crate::assistant::MAX_PROMPT_CHARS`] characters.
    table_assist: TextBuffer,
    room_assist: TextBuffer,
    table_life: TextBuffer,
    table_time: TextBuffer,
    room_counter: TextBuffer,
    team_name: TextBuffer,
    room_print_target: Option<(u8, usize)>,
    room_boards: [TextBuffer; 8],
    room_edit: Option<room::Draft>,
    room_saving: bool,
    /// The hosted models the gateway last listed.
    hosted_profiles: Vec<hosted::HostedProfile>,
    /// Whether that list answered since it was last asked.
    hosted_listed: bool,
    /// The room of this host's the list was asked for as it opened
    /// ([`Lobby::hosted_for_room`]): asked once per room.
    hosted_asked_room: Option<String>,
    search: TextBuffer,
    deck_search: TextBuffer,
    deck_folder: TextBuffer,
    deck_tags: TextBuffer,
    /// The Replays screen's search ([`Field::ReplaySearch`]).
    replay_search: TextBuffer,
    /// The draft door's search ([`Field::DraftSearch`]).
    draft_search: TextBuffer,
    /// The settings screen's search ([`Field::SettingsSearch`]).
    settings_search: TextBuffer,
    /// The account page's display name ([`Field::OwnName`]).
    own_name: TextBuffer,
    /// The settings screen stands over whatever screen this is: its search
    /// is then the one box typed into.
    settings_open: bool,
    /// The page of ban lists, which stands over any screen as well.
    bans: bans::Bans,
    performer: Performer,
    decks: Vec<DeckSummary>,
    games: Vec<GameSummary>,
    /// How many tables the current search matched, of which `games` is a page.
    total: usize,
    /// Whether the gateway answers, and whether it can start a game.
    health: Health,
    /// Where that page starts.
    offset: usize,
    deck: Option<usize>,
    /// The one masked field the player has asked to see, if any.
    ///
    /// One at a time, and never for long: the account's password and a room's
    /// are two different secrets and showing one is no reason to show the
    /// other. It is dropped whenever the caret leaves the field it names, so
    /// a box that was revealed is never found revealed later.
    revealed: Option<Field>,
    status: String,
    /// How that line reads. Written with it and never apart from it, which
    /// is what [`Lobby::write`] is for.
    tone: Tone,
    /// The client's own sentence the line says and its arguments, if it is
    /// one; `None` for a gateway's words. [`Lobby::status_quiet`] and
    /// [`Lobby::set_lang`] read it.
    status_source: Option<(Phrase, Vec<String>)>,
    busy: bool,
    /// Whether what is in flight only re-reads lists already on screen
    /// (refresh, search, a page, the watch). See [`Lobby::refreshing`].
    refreshing: bool,
    /// Who this gateway lets in, as `GET /auth/config` said.
    doors: Doors,
    /// The guest this device holds for this gateway, if any.
    kept_guest: Option<KeptGuest>,
    /// The deck builder. Kept across visits so its pool is fetched once a
    /// session.
    builder: DeckBuilder,
    /// An isolated editor owned by a minigame. Ordinary gateway replies keep
    /// updating `builder`, so a late pool/save reply cannot replace this deck.
    scoped_builder: Option<Box<DeckBuilder>>,
    /// Whether the pool has been asked for. See [`Lobby::needs_pool`].
    pool_requested: bool,
    /// Bumped every time the caret is placed, including onto the field it is
    /// already in. A shell that has to *do* something when a field is picked —
    /// raise a keyboard, say — cannot tell that from the field alone.
    focus_epoch: u64,
    /// The language everything this lobby speaks is said in.
    ///
    /// Held here rather than passed to each method because the status line is
    /// written *at* the moment something happens, and the shell that renders
    /// it a frame later has no idea what was meant. Changing the language
    /// re-renders any status line said from a client [`Phrase`] in the new
    /// language while keeping verbatim gateway prose as it arrived.
    lang: crate::i18n::Lang,
    /// A table of ours that is open and has nobody in the other chair yet.
    awaiting: Option<SeatHandover>,
    /// The last removal this player was told of, by table and number: a list
    /// older than the seat they have taken since still carries it.
    removal: Option<(String, u64)>,
    /// The last list lacked the waiting room this player holds a ticket for
    /// ([`Self::own_table`]).
    room_missed: bool,
    /// Getting up from a table is asked for and not answered yet: the feed may
    /// show the room closed first, which is then no news.
    leaving: bool,
    /// The table whose chair was asked for in vain: the next list says what
    /// became of it.
    vanished: Option<String>,
    /// The table whose end this player was told of last, whatever ended it.
    ended: Option<String>,
    /// The closed tables the last list named, which this player was told of.
    closed: Vec<String>,
    /// What the administration told players in the last list.
    heard: heard::Heard,
    /// The tables whose chairs we have already asked to be handed back.
    ///
    /// One request per table, not one per listing: the ask fires off a
    /// listing, so without this a refusal — a table that turned `over`
    /// between two pages, a gateway older than this client that has no such
    /// route — would be re-sent every time the lobby refreshed. A list rather
    /// than one id because a player may hold chairs at several rooms, and
    /// remembering only the last would let two of them ask about each other
    /// for ever.
    reclaimed: Vec<String>,
    /// The account's own chairs, discovered independently of the public list.
    resume_candidates: Vec<resume::Seat>,
    /// A fresh sign-in discovers surviving chairs once the deck list arrives.
    discover_seats: bool,
    /// The chair a client restarted into an update goes back to
    /// ([`Lobby::resume_seat`]), asked for before any other, and whether
    /// its game was being played (a table) or not yet (a waiting room).
    resuming: Option<(String, bool)>,
    /// The table whose chair was asked for by [`Lobby::return_to_game`], until
    /// the answer is here.
    returning_to: Option<String>,
    /// What the seat now being granted was asked for.
    asked_for: Option<GameMode>,
    /// A game the player has asked to play again, not yet asked for.
    ///
    /// The press happens on the veil over a finished game and the request has
    /// to go out after the shell has left it, because that shell tears the
    /// seat down on the way — a request sent first would have its `busy` flag
    /// and its status line cleared out from under it, and the seat screen
    /// would still be pointing at the game that ended. So the button records
    /// the intent and [`Lobby::take_rematch`] is what turns it into a
    /// request, on the other side of the unseating. Deliberately *not*
    /// cleared by [`Lobby::unseat`], which is the whole reason it exists.
    rematch_wanted: Option<String>,
    /// The account's deletion, while the player is confirming it (#292).
    deleting: Option<Deletion>,
    /// The gateway session was opened through Baylee Central: its account
    /// has no password here, so deleting its data here names none, and its
    /// terms are accepted at Central (`docs/protocol/accounts.md` §"Terms
    /// of use").
    central_bound: bool,
    /// The password typed to confirm it.
    account_password: TextBuffer,
    /// `GET /me`: the handle the account pill names (WP0b-3).
    me: Option<strips::Me>,
    /// `GET /lobby/stats`: the gateway pill's counts (WP0b-3).
    stats: Option<strips::LobbyStats>,
    /// Advances even for an identical snapshot. A slower HTTP read issued
    /// before the snapshot may no longer replace the displayed totals.
    stats_generation: u64,
    /// The password the admin gave, held while the new-password face asks
    /// for the player's own (beta.8); `None` otherwise.
    password_change: Option<String>,
    /// The front door shows the guest's face (WP1): a name to play under.
    /// Only read on the sign-in screen while not registering; see
    /// [`Lobby::face`].
    guest_face: bool,
    /// No field has the caret: the keyboard's focus stands on a control
    /// (a button, the eye) instead, so a typed letter goes nowhere (WP1, the
    /// shell's focus walker). Any placement of the caret ends it.
    caret_parked: bool,
    /// The focus epoch the caret was parked at: a placement after it (a
    /// new epoch) is what [`Lobby::placed_since_parking`] reports.
    parked_at: u64,
}

/// Which face the front door's account card shows (the shell design, §3).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Face {
    /// Username, password, Sign in; Create account and Play as guest under.
    #[default]
    SignIn,
    /// Username, display name, the password twice.
    Create,
    /// A display name.
    Guest,
    /// The password twice, after an admin reset it (beta.8): the player
    /// chooses their own before anything else.
    NewPassword,
}

/// The signed-in account's deletion, while it is being confirmed (#292).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Deletion {
    /// What the gateway said to the last try: a wrong password, or too many
    /// tries. The session is still good after either, so the confirmation
    /// stays up and shows it.
    pub refusal: Option<String>,
    /// Whether the deletion has been sent and not answered.
    sent: bool,
    /// Where the caret was before the confirmation took it.
    was: Field,
}

impl Lobby {
    /// An empty lobby at the sign-in screen.
    ///
    /// Registration is assumed to be open until `GET /auth/config` says
    /// otherwise: a gateway that refuses sign-ups will refuse the request too,
    /// and hiding the button on a guess is the worse failure of the two.
    #[must_use]
    pub fn new() -> Self {
        Self {
            doors: Doors {
                registration: Registration::Open,
                guests: false,
                guests_only: false,
            },
            gateway_selection: GatewaySelection::Selected,
            ..Self::default()
        }
    }

    /// Whether a new game can start: the last listing named an agent to
    /// start it on. Opening and starting a room wait for it.
    #[must_use]
    pub fn games_can_start(&self) -> bool {
        !self.health.no_agents
    }

    /// Whether the gateway has stopped answering. Cleared by the next
    /// answer, whatever it says.
    #[must_use]
    pub fn unreachable(&self) -> bool {
        self.health.unreachable
    }

    /// The screen to draw.
    #[must_use]
    pub fn screen(&self) -> &Screen {
        &self.screen
    }

    /// Watches a game again: the shell installs a replay host for it. Only
    /// from the hub (a seat is given up first, as the end screen does).
    pub fn watch_replay(&mut self, handover: ReplayHandover) {
        if matches!(self.screen, Screen::Table | Screen::Replay(_)) {
            self.screen = Screen::Replay(handover);
        }
    }

    /// The replay was left: back to the hub (the shell shows its Replays
    /// tab).
    pub fn leave_replay(&mut self) {
        if matches!(self.screen, Screen::Replay(_)) {
            self.screen = Screen::Table;
        }
    }

    /// Which sign-in field has the caret.
    #[must_use]
    pub fn focus(&self) -> Field {
        self.focus
    }

    /// How many times the caret has been placed.
    #[must_use]
    pub fn focus_epoch(&self) -> u64 {
        self.focus_epoch
    }

    /// Replaces a field wholesale, caret to the end.
    ///
    /// For a shell whose platform owns the text — a browser's own input, where
    /// autofill, paste and an IME all change the value without a keystroke the
    /// client ever sees. Use [`Lobby::set_field_at`] where that platform can
    /// also say where its caret is.
    pub fn set_field(&mut self, field: Field, value: &str) {
        if self.field(field) == value {
            return;
        }
        self.buffer_mut(field).set(value, value.len(), None);
    }

    /// The same, with the caret and selection the platform reports.
    ///
    /// Unlike [`Lobby::set_field`] this writes even when the text has not
    /// changed, because moving the caret inside unchanged text is exactly what
    /// an arrow key in a browser's own `<input>` does.
    pub fn set_field_at(
        &mut self,
        field: Field,
        value: &str,
        cursor: usize,
        anchor: Option<usize>,
    ) {
        self.buffer_mut(field).set(value, cursor, anchor);
    }

    /// Moves the caret inside a field whose text a platform owns, leaving the
    /// text alone — an arrow key pressed inside a browser's own `<input>`.
    pub fn set_caret(&mut self, field: Field, cursor: usize, anchor: Option<usize>) {
        self.buffer_mut(field).place(cursor, anchor);
    }

    /// What kind of text a field holds, for a platform that can help with it.
    ///
    /// It hangs off the lobby rather than off [`Field`] because one field is
    /// two different things depending on the form it is on: the password box
    /// asks a password manager to *fill a password in* on the sign-in form
    /// and to *offer a new one* on the sign-up form, and those are opposite
    /// requests. Only the form knows which is being asked.
    #[must_use]
    pub fn field_kind(&self, field: Field) -> FieldKind {
        match field {
            Field::Username => FieldKind::Username,
            Field::Gateway => FieldKind::Url,
            Field::DisplayName
            | Field::OwnName
            | Field::GuestName
            | Field::GatewaySearch
            | Field::Search
            | Field::DeckSearch
            | Field::DeckFolder
            | Field::DeckTags
            | Field::ReplaySearch
            | Field::DraftSearch
            | Field::SettingsSearch
            | Field::BanSearch
            | Field::RoomName
            | Field::TableAssist
            | Field::RoomAssist
            | Field::TableLife
            | Field::TableTime
            | Field::RoomBoard(_)
            | Field::RoomCounter
            | Field::TeamName => FieldKind::Name,
            Field::Password | Field::PasswordAgain
                if self.registering() || self.password_change.is_some() =>
            {
                FieldKind::NewPassword
            }
            Field::Password | Field::PasswordAgain => FieldKind::Password,
            Field::RoomPassword | Field::AccountPassword => FieldKind::Secret,
        }
    }

    /// The text in one field.
    #[must_use]
    pub fn field(&self, field: Field) -> &str {
        self.buffer(field).text()
    }

    /// One field's whole state — text, caret and selection — for a shell that
    /// draws the caret rather than letting a platform draw it.
    #[must_use]
    pub fn buffer(&self, field: Field) -> &TextBuffer {
        match field {
            Field::Gateway => &self.gateway_url,
            Field::GatewaySearch => &self.gateway_search,
            Field::Username => &self.username,
            Field::GuestName => &self.guest_name,
            Field::DisplayName => &self.display_name,
            Field::Password => &self.password,
            Field::PasswordAgain => &self.password_again,
            Field::RoomPassword => &self.room_password,
            Field::RoomName => &self.room_name,
            Field::TableAssist => &self.table_assist,
            Field::RoomAssist => &self.room_assist,
            Field::TableLife => &self.table_life,
            Field::TableTime => &self.table_time,
            Field::RoomCounter => &self.room_counter,
            Field::TeamName => &self.team_name,
            Field::RoomBoard(at) => &self.room_boards[usize::from(at).min(7)],
            Field::Search => &self.search,
            Field::DeckSearch => &self.deck_search,
            Field::DeckFolder => &self.deck_folder,
            Field::DeckTags => &self.deck_tags,
            Field::ReplaySearch => &self.replay_search,
            Field::DraftSearch => &self.draft_search,
            Field::SettingsSearch => &self.settings_search,
            Field::BanSearch => &self.bans.search,
            Field::OwnName => &self.own_name,
            Field::AccountPassword => &self.account_password,
        }
    }

    /// Which session this is. Compare this, never the token, to ask whether
    /// a session is new: a Central session's bearer changes every minute or two.
    #[must_use]
    pub const fn session_serial(&self) -> u64 {
        self.session_serial
    }

    /// The bearer wants renewing on the next frame, for a client that took up a
    /// session and cannot know how long its bearer has left.
    pub const fn renew_the_bearer_now(&mut self) {
        self.renew_in = Some(0.0);
    }

    /// Counts `seconds` down and answers `true` once, when the bearer wants
    /// renewing. [`LobbyEvent::BearerRenewed`] sets the next time.
    pub fn bearer_due(&mut self, seconds: f32) -> bool {
        let Some(left) = self.renew_in.as_mut() else {
            return false;
        };
        *left -= seconds;
        if *left > 0.0 {
            return false;
        }
        self.renew_in = None;
        true
    }

    /// The account bearer token, once there is one.
    #[must_use]
    pub fn token(&self) -> Option<&str> {
        match &self.performer {
            Performer::Gateway(token) | Performer::Guest(token) => Some(token),
            Performer::Nobody | Performer::Offline | Performer::Central => None,
        }
    }

    /// Whether the requests this lobby produces are performed in this
    /// process.
    ///
    /// The screen asks because several of its controls are questions only a
    /// gateway can answer — a search over other people's tables, a room
    /// password, the address being dialled. Offline they are not merely
    /// inert, they are untrue, so the shell leaves them out.
    #[must_use]
    pub fn offline(&self) -> bool {
        matches!(self.performer, Performer::Offline)
    }

    /// Whether this session is connected to a live gateway (registered account or guest).
    #[must_use]
    pub fn can_play_online(&self) -> bool {
        !self.offline() && self.token().is_some()
    }

    /// Whether this session is signed into a gateway with a registered (non-guest) account.
    #[must_use]
    pub fn has_registered_gateway_account(&self) -> bool {
        matches!(self.performer, Performer::Gateway(_))
    }

    /// Whether Contacts, Friends, and Social chat are available in this session.
    ///
    /// Offline play and Guest sessions never have contacts or friends.
    #[must_use]
    pub fn can_use_contacts(&self, central_ready: bool) -> bool {
        !self.offline() && !self.guest() && (central_ready || self.has_registered_gateway_account())
    }

    /// Whether Central-account features (Daily/Weekly Challenges, Tower Echoes,
    /// Central E2EE Vault) are available in this session.
    #[must_use]
    pub fn has_central_account(&self, central_ready: bool) -> bool {
        !self.offline() && !self.guest() && central_ready
    }

    /// Whether Daily and Weekly Challenges can be entered.
    #[must_use]
    pub fn can_enter_challenges(&self, central_ready: bool) -> bool {
        self.has_central_account(central_ready)
    }

    /// Whether Tower Echoes expeditions can be entered.
    #[must_use]
    pub fn can_enter_tower(&self, central_ready: bool) -> bool {
        self.has_central_account(central_ready)
    }

    /// Whether server-hosted replays (`GET /replays`) are available.
    #[must_use]
    pub fn can_use_server_replays(&self) -> bool {
        self.can_play_online()
    }

    /// Whether gateway-stored deck version history (`GET /decks/{id}/history`) is available.
    #[must_use]
    pub fn can_use_deck_history(&self) -> bool {
        self.can_play_online()
    }

    /// Whether gateway banlists (`GET /banlists`) are available.
    #[must_use]
    pub fn can_use_banlists(&self) -> bool {
        self.can_play_online()
    }

    /// Whether a request is in flight.
    #[must_use]
    pub fn busy(&self) -> bool {
        self.busy
    }

    /// A question of the sign-in's is out: the form's buttons wait for
    /// [`Self::stop_waiting`] or the next answer.
    pub fn wait(&mut self) {
        self.busy = true;
    }

    /// It was answered, and nobody is signed in.
    pub fn stop_waiting(&mut self) {
        self.busy = false;
    }

    /// Erase typed authentication secrets after transferring them to the native account worker.
    pub fn clear_credentials(&mut self) {
        // The caret is placed anew: a platform's own input still holds what was
        // typed, and would write it back with the next letter.
        if !self.password.is_empty() && matches!(self.focus, Field::Password | Field::PasswordAgain)
        {
            self.focus_epoch += 1;
        }
        self.password.clear();
        self.password_again.clear();
        if let Some(mut password) = self.password_change.take() {
            zeroize::Zeroize::zeroize(&mut password);
        }
    }

    /// The line of text under the form.
    #[must_use]
    pub fn status(&self) -> &str {
        &self.status
    }

    /// Whether the line is no news to the player: progress the screen
    /// already shows, or the plain outcome of what they just did ([`QUIET`]).
    /// It still stands on the front door's status line; it is never a toast.
    #[must_use]
    pub fn status_quiet(&self) -> bool {
        self.status_source
            .as_ref()
            .is_some_and(|(phrase, _)| QUIET.contains(phrase))
    }

    /// How that line should read — see [`Tone`].
    #[must_use]
    pub fn tone(&self) -> Tone {
        self.tone
    }

    /// The account's decks.
    #[must_use]
    pub fn decks(&self) -> &[DeckSummary] {
        &self.decks
    }

    /// Visits every picture on `decks` and `library.house` whose `artist` is
    /// still blank, without mutating `self`.
    pub fn visit_missing_artists(&self, mut visit: impl FnMut(&str, &str)) {
        for deck in &self.decks {
            for picture in deck.leaders.iter().chain(deck.signature.iter()) {
                if picture.artist.trim().is_empty() {
                    visit(&picture.name, &picture.scryfall_id);
                }
            }
        }
        for deck in &self.library.house {
            for picture in deck.leaders.iter().chain(deck.signature.iter()) {
                if picture.artist.trim().is_empty() {
                    visit(&picture.name, &picture.scryfall_id);
                }
            }
        }
    }

    /// Fills any missing artist credits on `decks` and `library.house` from a
    /// local/cached artist lookup (`(name, scryfall_id) -> Option<String>`).
    /// Returns `true` if any deck's picture artist was filled in.
    pub fn fill_missing_artists(
        &mut self,
        mut lookup: impl FnMut(&str, &str) -> Option<String>,
    ) -> bool {
        let mut changed = false;
        for deck in &mut self.decks {
            for picture in deck.leaders.iter_mut().chain(deck.signature.as_mut()) {
                if picture.artist.trim().is_empty()
                    && let Some(artist) = lookup(&picture.name, &picture.scryfall_id)
                {
                    picture.artist = artist;
                    changed = true;
                }
            }
        }
        for deck in &mut self.library.house {
            for picture in deck.leaders.iter_mut().chain(deck.signature.as_mut()) {
                if picture.artist.trim().is_empty()
                    && let Some(artist) = lookup(&picture.name, &picture.scryfall_id)
                {
                    picture.artist = artist;
                    changed = true;
                }
            }
        }
        changed
    }

    /// The tables that are open.
    #[must_use]
    pub fn games(&self) -> &[GameSummary] {
        &self.games
    }

    /// Which deck is picked, if any.
    #[must_use]
    pub fn selected(&self) -> Option<usize> {
        self.deck
    }

    /// Our own table that is open and still waiting for an opponent.
    ///
    /// A seat we hold but cannot use yet: the gateway builds the game's
    /// session when the second player joins, so a socket opened before that
    /// would be closed again with nothing on it.
    #[must_use]
    pub fn awaiting(&self) -> Option<&SeatHandover> {
        self.awaiting.as_ref()
    }

    /// The table this client is at: the one it waits at, or the one whose
    /// seat it has been handed since the table started. The same table
    /// before and after its start, where [`Self::awaiting`] lets go of it at
    /// the start: what lives as long as the table (the language-model
    /// chairs this client seats, `llmseat::seating`) asks this.
    #[must_use]
    pub fn table(&self) -> Option<&SeatHandover> {
        match &self.screen {
            Screen::Seated(handover) => Some(handover),
            _ => self.awaiting.as_ref(),
        }
    }

    /// Whether this gateway takes sign-ups, with a key or without.
    #[must_use]
    pub fn registration_enabled(&self) -> bool {
        self.doors.registration != Registration::Off
    }

    /// Who may register on this gateway.
    #[must_use]
    pub fn registration(&self) -> Registration {
        self.doors.registration
    }

    /// Records what `GET /auth/config` said, and leaves the sign-up form if
    /// it is no longer on offer.
    pub fn set_registration(&mut self, registration: Registration) {
        self.doors.registration = registration;
        if registration == Registration::Off
            && self.screen == (Screen::SignIn { registering: true })
        {
            self.screen = Screen::SignIn { registering: false };
        }
        self.leave_hidden_fields();
    }

    /// The caret out of a field the sign-in form no longer draws.
    fn leave_hidden_fields(&mut self) {
        let hidden = match self.focus {
            Field::GuestName => !self.guest_name_offered(),
            _ => false,
        };
        if hidden {
            self.focus = Field::Username;
            self.focus_epoch += 1;
        }
    }

    /// Whether this gateway takes guests (#269).
    #[must_use]
    pub fn guests_enabled(&self) -> bool {
        self.doors.guests
    }

    /// Records what `GET /auth/config` said about guests. Off until it has
    /// said so: a gateway from before guests has no route to offer, and a
    /// button that could only fail is worse than none.
    pub fn set_guests_enabled(&mut self, enabled: bool) {
        self.doors.guests = enabled;
        self.doors.guests_only &= enabled;
        if !enabled && self.guest_face {
            self.guest_face = false;
        }
        self.leave_hidden_fields();
    }

    /// Whether guests are all this gateway takes.
    #[must_use]
    pub fn guests_only(&self) -> bool {
        self.doors.guests_only
    }

    /// Records that this gateway has no sign-in to offer: guests, if it takes
    /// them, are all it takes. Whether it takes them does not come into it, or
    /// a gateway could ask for a password by saying it takes none.
    pub fn set_guests_only(&mut self, only: bool) {
        self.doors.guests_only = only;
    }

    /// Whether the sign-in form offers to play as a guest.
    #[must_use]
    pub fn guest_offered(&self) -> bool {
        self.doors.guests && self.gateway_chosen()
    }

    /// Whether it asks for a guest's name: offered, and no guest kept here,
    /// whose name is already its own.
    #[must_use]
    pub fn guest_name_offered(&self) -> bool {
        self.guest_offered() && self.kept_guest.is_none() && self.face() == Face::Guest
    }

    /// Which face the account card shows (WP1): signing in, creating an
    /// account, or playing as a guest. [`Face::SignIn`] off the sign-in
    /// screen.
    #[must_use]
    pub fn face(&self) -> Face {
        match self.screen {
            Screen::SignIn { registering: true } => Face::Create,
            Screen::SignIn { registering: false } if self.password_change.is_some() => {
                Face::NewPassword
            }
            Screen::SignIn { registering: false } if self.guest_face => Face::Guest,
            _ => Face::SignIn,
        }
    }

    /// The sign-in face's Play as guest: a guest kept here plays at once
    /// (its session is the whole of it); otherwise the guest's face opens,
    /// the caret in its name.
    pub fn open_guest_face(&mut self) -> Option<LobbyRequest> {
        if !matches!(self.screen, Screen::SignIn { .. }) || self.busy {
            return None;
        }
        if !self.guest_offered() {
            self.refuse(Phrase::NoGuests);
            return None;
        }
        if self.kept_guest.is_some() {
            return self.play_as_guest();
        }
        self.screen = Screen::SignIn { registering: false };
        self.guest_face = true;
        self.clear_status();
        self.focus_on(Field::GuestName);
        None
    }

    /// Back from the create-account or guest face to the sign-in face
    /// (`‹ Back`, Esc). `false` when the sign-in face is already up.
    pub fn back_to_sign_in(&mut self) -> bool {
        if !matches!(self.screen, Screen::SignIn { .. }) || self.face() == Face::SignIn {
            return false;
        }
        self.guest_face = false;
        self.password_change = None;
        self.screen = Screen::SignIn { registering: false };
        self.clear_status();
        let field = if self.username.text().trim().is_empty() {
            Field::Username
        } else {
            Field::Password
        };
        self.focus_on(field);
        true
    }

    /// Takes the caret out of every field: the keyboard's focus is on a
    /// control instead (the shell's focus walker, WP1). Typing then goes
    /// nowhere until a field is focused again.
    pub fn park_caret(&mut self) {
        if !self.caret_parked {
            self.caret_parked = true;
            self.parked_at = self.focus_epoch;
            self.revealed = None;
        }
    }

    /// Whether the caret is parked and the lobby has placed it again since
    /// (a placement that did not go through [`Lobby::focus_on`]); a placement
    /// from before the park is not one.
    #[must_use]
    pub fn placed_since_parking(&self) -> bool {
        self.caret_parked && self.focus_epoch != self.parked_at
    }

    /// Whether no field has the caret (see [`Lobby::park_caret`]).
    #[must_use]
    pub fn caret_parked(&self) -> bool {
        self.caret_parked
    }

    /// Whether `field` shows the caret: it has the focus and the caret is
    /// not parked on a control.
    #[must_use]
    pub fn caret_in(&self, field: Field) -> bool {
        !self.caret_parked && self.focus == field
    }

    /// Whether the session held is a guest's (#269).
    #[must_use]
    pub fn guest(&self) -> bool {
        matches!(self.performer, Performer::Guest(_))
    }

    /// The guest this device holds for the chosen gateway.
    #[must_use]
    pub fn kept_guest(&self) -> Option<&KeptGuest> {
        self.kept_guest.as_ref()
    }

    /// Hands the lobby the guest the shell keeps for the chosen gateway, or
    /// none.
    pub fn keep_guest(&mut self, kept: Option<KeptGuest>) {
        self.kept_guest = kept;
        self.leave_hidden_fields();
    }

    /// Plays as a guest (#269): the one kept for this gateway, straight to
    /// the tables with the session it has, or a new one under the name in
    /// [`Field::GuestName`].
    ///
    /// A kept guest is not asked about first. Its session is either live, and
    /// the deck list that follows answers, or it has ended and that answer is
    /// a `401`, which the shell hands to [`Lobby::session_ended`]; asking
    /// `/me` first would be the same question twice.
    pub fn play_as_guest(&mut self) -> Option<LobbyRequest> {
        if !matches!(self.screen, Screen::SignIn { .. }) || self.busy {
            return None;
        }
        if !self.guest_offered() {
            self.refuse(Phrase::NoGuests);
            return None;
        }
        self.busy = true;
        if let Some(kept) = self.kept_guest.clone() {
            self.enter_as_guest(kept);
            return Some(LobbyRequest::ListDecks);
        }
        self.note(Phrase::JoiningAsGuest);
        let name = self.guest_name.text().trim();
        Some(LobbyRequest::PlayAsGuest {
            display_name: (!name.is_empty()).then(|| name.to_string()),
        })
    }

    /// Takes up a guest's session: the tables next, the passwords typed so
    /// far dropped, and the player told what a guest is.
    fn enter_as_guest(&mut self, kept: KeptGuest) {
        self.invalidate_stats();
        self.forget_chair_decks();
        self.performer = Performer::Guest(kept.token.clone());
        // Central's record came along to this gateway, and this is not that
        // account. Without it the shell asks `GET /me` who the guest is.
        self.me = None;
        self.discover_seats = true;
        self.reclaimed.clear();
        self.resume_candidates.clear();
        self.kept_guest = Some(kept);
        self.password.clear();
        self.password_again.clear();
        self.screen = Screen::Table;
        self.note(Phrase::PlayingAsGuest);
    }

    /// Says something to the player without touching anything else.
    ///
    /// Words the *gateway* chose come through here: it is the gateway that
    /// knows why it said no, and translating its refusals means sending a
    /// code beside the prose, which is a protocol change and not this. A
    /// refusal, because that is what a gateway sends prose for.
    pub fn say(&mut self, message: impl Into<String>) {
        self.write(message.into(), Tone::Refusal, None);
    }

    /// Writes a sentence of this client's own that is news, not a refusal
    /// (a replay archived), already in the player's language.
    pub fn note_said(&mut self, message: impl Into<String>) {
        self.write(message.into(), Tone::Note, None);
    }

    /// Says one of the client's own sentences, in the language it is set to.
    pub(crate) fn note(&mut self, phrase: Phrase) {
        let said = phrase.text(self.lang).to_string();
        self.write(said, Tone::Note, Some((phrase, Vec::new())));
    }

    /// The same, for a sentence that is a *no* — see [`Tone`].
    pub(crate) fn refuse(&mut self, phrase: Phrase) {
        let said = phrase.text(self.lang).to_string();
        self.write(said, Tone::Refusal, Some((phrase, Vec::new())));
    }

    /// The same, for the shell — which has its own sentences to say and no
    /// business knowing which language this lobby is in.
    pub fn tell(&mut self, phrase: Phrase, args: &[&str]) {
        let said = phrase.fill(self.lang, args);
        let kept = args.iter().map(|arg| (*arg).to_owned()).collect();
        self.write(said, Tone::Note, Some((phrase, kept)));
    }

    /// The shell's own refusals: a change it will not throw away unasked, a
    /// deck with no room left in it.
    pub fn tell_refusal(&mut self, phrase: Phrase, args: &[&str]) {
        let said = phrase.fill(self.lang, args);
        let kept = args.iter().map(|arg| (*arg).to_owned()).collect();
        self.write(said, Tone::Refusal, Some((phrase, kept)));
    }

    /// The one door the status line is written through, so that a line and
    /// its tone can never be set apart from each other.
    fn write(&mut self, said: String, tone: Tone, source: Option<(Phrase, Vec<String>)>) {
        self.status = said;
        self.tone = tone;
        self.status_source = source;
    }

    /// Takes the line away. A blank line has no tone to read.
    pub fn clear_status(&mut self) {
        self.write(String::new(), Tone::Note, None);
    }

    /// The language this lobby speaks.
    #[must_use]
    pub fn lang(&self) -> Lang {
        self.lang
    }

    /// Changes it. The shell does this when the setting is read at startup
    /// and whenever the player picks another language. Any status line said
    /// from a client [`Phrase`] is re-rendered in the new language.
    pub fn set_lang(&mut self, lang: Lang) {
        self.lang = lang;
        self.builder.relabel_lists(lang);
        if let Some((phrase, args)) = &self.status_source {
            let refs: Vec<&str> = args.iter().map(String::as_str).collect();
            self.status = if refs.is_empty() {
                phrase.text(lang).to_string()
            } else {
                phrase.fill(lang, &refs)
            };
        }
    }

    /// Puts the caret in a field.
    pub fn focus_on(&mut self, field: Field) {
        if field == Field::DisplayName && !self.registering() {
            return;
        }
        // The password again: creating an account, or choosing a new
        // password after an admin's reset.
        if field == Field::PasswordAgain && !self.registering() && self.password_change.is_none() {
            return;
        }
        if field == Field::GuestName && !self.guest_name_offered() {
            return;
        }
        if field == Field::RoomPassword && self.offline() {
            return;
        }
        if self.revealed != Some(field) {
            self.revealed = None;
        }
        self.focus = field;
        self.caret_parked = false;
        self.focus_epoch += 1;
        if matches!(
            field,
            Field::Gateway | Field::GatewaySearch | Field::TableLife | Field::TableTime
        ) {
            self.buffer_mut(field).select_all();
        }
    }

    /// Whether a masked field is being shown in the clear.
    #[must_use]
    pub fn showing(&self, field: Field) -> bool {
        self.revealed == Some(field)
    }

    /// Shows a masked field, or covers it again.
    ///
    /// The caret goes into it: pressing the eye beside a box is a way of
    /// saying *this box*, and a player who reveals a password does it to read
    /// what they are typing there. It moves only when it was somewhere else,
    /// though. Naming a field the caret is already in is a real event — it is
    /// what a tap on that field means, and a browser answers it by pointing
    /// its own `<input>` at the value again, which leaves the caret after the
    /// text. The eye pressed halfway through a word would then send the caret
    /// to the end there and leave it where it was on the desktop.
    pub fn toggle_reveal(&mut self, field: Field) {
        self.revealed = (self.revealed != Some(field)).then_some(field);
        if self.focus != field {
            self.focus_on(field);
        }
    }

    /// Moves the caret to the next or previous field — Tab and ⇧Tab. The
    /// display name and the repeated password are not in the ring when the
    /// form is logging in, because they are not shown.
    ///
    /// The table screen is its own ring of two — the search box and the room
    /// password — because those two are the fields on it, and Tab between
    /// screens would move the caret somewhere nobody can see it. A ring of two
    /// reverses to itself, which is why the direction only reads on the
    /// sign-in form.
    ///
    /// The field arrived at has all of its text selected, as tabbing into a
    /// field in a browser does: the next character typed replaces what is
    /// there, which is what a player correcting an address expects and what
    /// append-only fields could never do.
    pub fn cycle_focus(&mut self, dir: Tab) {
        if self.deleting.is_some() {
            // The confirmation's one box is a ring of one.
            self.focus = Field::AccountPassword;
        } else if self.screen == Screen::Table && self.awaiting.is_some() {
            if !self.room_edit.as_ref().is_some_and(|d| d.host) {
                return;
            }
            let chairs = self.room_edit.as_ref().map_or(0, |d| d.update.chairs);
            let ring: Vec<Field> = [Field::RoomName]
                .into_iter()
                .chain((!self.offline()).then_some(Field::RoomPassword))
                .chain((0..chairs).map(|at| Field::RoomBoard(at as u8)))
                .collect();
            let at = ring.iter().position(|f| *f == self.focus).unwrap_or(0);
            self.focus = ring[match dir {
                Tab::Next => at + 1,
                Tab::Back => at + ring.len() - 1,
            } % ring.len()];
        } else if self.screen == Screen::Table {
            if self.offline() {
                return;
            }
            self.focus = match self.focus {
                Field::Search => Field::RoomPassword,
                _ => Field::Search,
            };
        } else if !self.gateway_chosen() {
            // The gateway form has one field, and a ring of one is that field.
            self.focus = Field::Gateway;
        } else {
            // Logging in: two fields, and a ring of two reverses to itself.
            // Signing up: four, in the order they are drawn, and the direction
            // finally reads. The display name and the repeated password are
            // drawn only for signing up, so only that ring has them.
            // One face at a time (WP1), each in the order it is drawn.
            let ring: &[Field] = match self.face() {
                Face::Create => &[
                    Field::Username,
                    Field::DisplayName,
                    Field::Password,
                    Field::PasswordAgain,
                ],
                Face::Guest => &[Field::GuestName],
                Face::SignIn => &[Field::Username, Field::Password],
                Face::NewPassword => &[Field::Password, Field::PasswordAgain],
            };
            self.focus = match ring.iter().position(|field| *field == self.focus) {
                Some(at) => {
                    let next = match dir {
                        Tab::Next => at + 1,
                        Tab::Back => at + ring.len() - 1,
                    };
                    ring[next % ring.len()]
                }
                // Neither of the table screen's two fields is on this one, but
                // the caret survives a change of screen, so Tab has to answer.
                None => match self.focus {
                    Field::RoomPassword => Field::Search,
                    Field::Search => Field::RoomPassword,
                    _ => Field::Username,
                },
            };
        }
        // Tab always leaves the field it was in, and a reveal belongs to the
        // field it was asked for.
        self.revealed = None;
        self.caret_parked = false;
        let focus = self.focus;
        self.buffer_mut(focus).select_all();
        self.focus_epoch += 1;
    }

    /// Says whether the settings screen stands over this one: while it does,
    /// its own boxes ([`Field::SettingsSearch`], [`Field::OwnName`]) are the
    /// ones a key types into, and when it goes their caret goes with it.
    pub fn set_settings_open(&mut self, open: bool) {
        self.settings_open = open;
    }

    /// Whether the settings screen stands over this one.
    #[must_use]
    pub fn settings_open(&self) -> bool {
        self.settings_open
    }

    /// Whether the caret is in a field the screen on show actually draws.
    ///
    /// A shell asks this before typing: the caret survives a change of
    /// screen, and characters going into a field nobody can see is how a
    /// password ends up half-typed into a search box.
    #[must_use]
    pub fn typing_here(&self) -> bool {
        // The confirmation stands over every screen and has the one box.
        if self.deleting.is_some() {
            return self.focus == Field::AccountPassword;
        }
        if self.caret_parked {
            return false;
        }
        // The settings screen stands over every screen and has these alone.
        let of_settings = matches!(self.focus, Field::SettingsSearch | Field::OwnName);
        if self.settings_open || of_settings {
            return self.settings_open && of_settings;
        }
        // So does the page of ban lists, and has its search.
        if self.bans_open() || self.focus == Field::BanSearch {
            return self.bans_open() && self.focus == Field::BanSearch;
        }
        match self.screen {
            // One form at a time: the address without a gateway, the
            // account's fields with one.
            Screen::SignIn { registering } => match self.focus {
                Field::Gateway | Field::GatewaySearch => !self.gateway_chosen(),
                Field::GuestName => self.guest_name_offered(),
                Field::Username => {
                    self.gateway_chosen() && !matches!(self.face(), Face::Guest | Face::NewPassword)
                }
                Field::Password => self.gateway_chosen() && self.face() != Face::Guest,
                Field::DisplayName => registering && self.gateway_chosen(),
                Field::PasswordAgain => {
                    (registering || self.password_change.is_some()) && self.gateway_chosen()
                }
                Field::RoomPassword
                | Field::RoomName
                | Field::TableAssist
                | Field::RoomAssist
                | Field::TableLife
                | Field::TableTime
                | Field::RoomBoard(_)
                | Field::RoomCounter
                | Field::TeamName
                | Field::Search
                | Field::DeckSearch
                | Field::DeckFolder
                | Field::DeckTags
                | Field::ReplaySearch
                | Field::DraftSearch
                | Field::SettingsSearch
                | Field::BanSearch
                | Field::OwnName
                | Field::AccountPassword => false,
            },
            Screen::Table => match self.focus {
                // The gateway picker: a Central session's Play tab, until a
                // gateway is chosen. Which tab is up is the shell's to ask.
                Field::Gateway | Field::GatewaySearch => {
                    matches!(self.performer, Performer::Central) && !self.gateway_chosen()
                }
                // The Create-table sheet's name and the assistant's prompt
                // over it, before there is a room.
                Field::RoomName | Field::TableAssist | Field::TableLife | Field::TableTime
                    if self.awaiting.is_none() =>
                {
                    true
                }
                Field::RoomName
                | Field::RoomAssist
                | Field::TableLife
                | Field::RoomBoard(_)
                | Field::RoomCounter
                | Field::TeamName => {
                    self.awaiting.is_some() && self.room_edit.as_ref().is_some_and(|d| d.host)
                }
                Field::RoomPassword => {
                    !self.offline()
                        && (self.awaiting.is_none()
                            || self.room_edit.as_ref().is_some_and(|d| d.host))
                }
                Field::Search | Field::DraftSearch => !self.offline(),
                Field::DeckSearch | Field::DeckFolder | Field::DeckTags | Field::ReplaySearch => {
                    true
                }
                _ => false,
            },
            Screen::Build | Screen::Seated(_) | Screen::Replay(_) => false,
        }
    }

    /// What has been typed into the room password box.
    #[must_use]
    pub fn room_password(&self) -> &str {
        self.room_password.text()
    }

    /// Empties the room password box.
    ///
    /// Called once a room has been opened or joined: a password left lying in
    /// a text box is the next room's password by accident.
    pub fn clear_room_password(&mut self) {
        self.room_password.clear();
        if self.focus == Field::RoomPassword {
            self.focus = Field::Username;
        }
    }

    /// Types one character into the focused field, at the caret.
    pub fn type_char(&mut self, ch: char) {
        let mut buf = [0u8; 4];
        self.insert(ch.encode_utf8(&mut buf));
    }

    /// Types a run of text into the focused field — a paste, or an IME
    /// committing several characters at once. Control characters are dropped.
    pub fn insert(&mut self, text: &str) {
        let focus = self.focus;
        let buffer = self.buffer_mut(focus);
        buffer.insert(text);
        // Central refuses a longer prompt whole: the box holds no more.
        let limit = crate::assistant::MAX_PROMPT_CHARS;
        if matches!(focus, Field::TableAssist | Field::RoomAssist)
            && buffer.text().chars().count() > limit
        {
            let kept: String = buffer.text().chars().take(limit).collect();
            let caret = buffer.cursor().min(kept.len());
            buffer.set(&kept, caret, None);
        }
    }

    /// Selects everything in the focused field — ⌘A.
    pub fn select_all(&mut self) {
        let focus = self.focus;
        self.buffer_mut(focus).select_all();
    }

    /// Moves the caret in the focused field, extending the selection when
    /// `select` is set — the arrow keys, Home and End, with or without shift.
    pub fn move_caret(&mut self, reach: Reach, dir: Dir, select: bool) {
        let focus = self.focus;
        self.buffer_mut(focus).move_caret(reach, dir, select);
    }

    /// Deletes the character after the caret, or the selection — Delete.
    pub fn delete_forward(&mut self) {
        let focus = self.focus;
        self.buffer_mut(focus).delete_forward();
    }

    /// Deletes the character before the caret, or the selection — Backspace.
    pub fn backspace(&mut self) {
        let focus = self.focus;
        self.buffer_mut(focus).delete_back();
    }

    /// Swaps the form between log-in and sign-up.
    pub fn toggle_registering(&mut self) {
        let Screen::SignIn { registering } = self.screen else {
            return;
        };
        if registering || self.registration_enabled() {
            self.guest_face = false;
            self.screen = Screen::SignIn {
                registering: !registering,
            };
            self.clear_status();
            if registering && matches!(self.focus, Field::DisplayName | Field::PasswordAgain) {
                self.focus = Field::Password;
                self.focus_epoch += 1;
            } else if self.focus == Field::Password {
                // The caret has not moved, but the field under it has become
                // a different *kind* of field — see [`Lobby::field_kind`] —
                // and a platform holding it was told the old one. Counting
                // this as a placement is what makes it ask again.
                self.focus_epoch += 1;
            }
        } else {
            self.refuse(Phrase::NoSignUps);
        }
    }

    /// The shell controls whether an explicit gateway has been selected.
    ///
    /// The front door shows one form at a time, and this is what picks it:
    /// the gateway form without a gateway, the account form with one. The
    /// caret goes with the form. On the account form it lands on the
    /// password when the username is already filled in, because that is
    /// where the one thing still missing is.
    pub fn set_gateway_ready(&mut self, ready: bool) {
        self.gateway_selection = if ready {
            GatewaySelection::Selected
        } else {
            GatewaySelection::Missing
        };
        self.guest_face = false;
        let field = if !ready {
            Field::Gateway
        } else if self.username.text().trim().is_empty() {
            Field::Username
        } else {
            Field::Password
        };
        self.focus_on(field);
    }

    /// Whether a gateway is chosen, which is whether the front door shows the
    /// account form rather than the gateway form.
    #[must_use]
    pub fn gateway_chosen(&self) -> bool {
        self.gateway_selection == GatewaySelection::Selected
    }

    /// Submits the sign-in form — the Enter key, or the button.
    pub fn submit(&mut self) -> Option<LobbyRequest> {
        // Enter in the confirmation's box is its button.
        if self.deleting.is_some() {
            return self.delete_account();
        }
        let Screen::SignIn { registering } = self.screen else {
            return None;
        };
        if self.busy || (self.guests_only() && self.face() == Face::SignIn) {
            return None;
        }
        if self.gateway_selection == GatewaySelection::Missing {
            self.refuse(Phrase::ChooseGatewayFirst);
            return None;
        }
        // Enter in the guest's name is the guest's button, not the form's;
        // so is Enter in the key on the sign-in tab, where only a new guest
        // has a use for one.
        if self.face() == Face::Guest {
            return self.play_as_guest();
        }
        if self.face() == Face::NewPassword {
            return self.choose_password();
        }
        if self.username.text().trim().is_empty() || self.password.is_empty() {
            self.refuse(Phrase::NeedUsernameAndPassword);
            self.focus_on(if self.username.text().trim().is_empty() {
                Field::Username
            } else {
                Field::Password
            });
            return None;
        }
        // The gateway's own rule, so that what is wrong with a name is said
        // before anything is sent, and said in the player's language. Only
        // for a name being chosen: signing in, a name that breaks the rule is
        // nobody's, and the gateway says so the way it says every other
        // wrong answer.
        let username = if registering {
            match names::username(self.username.text().trim()) {
                Ok(name) => name.shown,
                Err(fault) => {
                    self.refuse(Phrase::username_fault(fault));
                    self.focus_on(Field::Username);
                    self.username.select_all();
                    return None;
                }
            }
        } else {
            self.username.text().trim().to_string()
        };
        if registering && self.display_name.text().trim().is_empty() {
            self.refuse(Phrase::NeedDisplayName);
            self.focus_on(Field::DisplayName);
            return None;
        }
        // Compared exactly, spaces and all: the gateway takes the password
        // as typed, so two that differ only in a space are two passwords.
        if registering && self.password_again.text() != self.password.text() {
            self.refuse(Phrase::PasswordsDiffer);
            self.focus_on(Field::PasswordAgain);
            self.password_again.select_all();
            return None;
        }
        self.busy = true;
        if registering {
            self.note(Phrase::CreatingAccount);
            Some(LobbyRequest::Register {
                username,
                display_name: self.display_name.text().trim().to_string(),
                password: self.password.text().to_string(),
            })
        } else {
            self.note(Phrase::SigningIn);
            Some(LobbyRequest::LogIn {
                username,
                password: self.password.text().to_string(),
            })
        }
    }

    /// The new-password face's button: the password twice, not the one
    /// the admin gave, sent with that one (beta.8).
    fn choose_password(&mut self) -> Option<LobbyRequest> {
        let current = self.password_change.clone()?;
        if self.password.is_empty() {
            self.refuse(Phrase::NeedUsernameAndPassword);
            self.focus_on(Field::Password);
            return None;
        }
        if self.password_again.text() != self.password.text() {
            self.refuse(Phrase::PasswordsDiffer);
            self.focus_on(Field::PasswordAgain);
            self.password_again.select_all();
            return None;
        }
        if self.password.text() == current {
            self.refuse(Phrase::NewPasswordIsTheOld);
            self.focus_on(Field::Password);
            self.password.select_all();
            return None;
        }
        self.busy = true;
        self.note(Phrase::SettingPassword);
        Some(LobbyRequest::ChangePassword {
            username: self.username.text().trim().to_string(),
            password: current,
            new_password: self.password.text().to_string(),
        })
    }

    /// Picks a deck to sit down with.
    pub fn select_deck(&mut self, index: usize) {
        if index < self.decks.len() && self.deck != Some(index) {
            self.deck = Some(index);
        }
    }

    /// The deck the next game is played with (Play's hero).
    #[must_use]
    pub fn next_deck(&self) -> Option<&DeckSummary> {
        self.deck.and_then(|i| self.decks.get(i))
    }

    /// The deck the seat held now is playing, as far as this client can
    /// tell: what the table lists in the chair, by name, which is all a
    /// listing says. That is what plays, whatever was picked for the next
    /// game since. A table the listing does not hold (the house's, say) was
    /// sat down at with the deck picked, and nothing picks another during a
    /// game. A chair handed back after a restart was not, and answers
    /// nothing: a game counted for no deck beats one counted for the wrong
    /// deck.
    #[must_use]
    pub fn played_deck(&self) -> Option<&DeckSummary> {
        let Screen::Seated(handover) = &self.screen else {
            return None;
        };
        let chair = self
            .games
            .iter()
            .find(|game| game.id == handover.game_id)
            .and_then(|game| game.seats.iter().find(|seat| seat.seat == handover.seat))
            .filter(|chair| !chair.deck.is_empty());
        match chair {
            Some(chair) => self
                .next_deck()
                .filter(|deck| deck.name == chair.deck)
                .or_else(|| self.decks.iter().find(|deck| deck.name == chair.deck)),
            None if self.reclaimed.contains(&handover.game_id) => None,
            None => self.next_deck(),
        }
    }

    /// [`Self::played_deck`], where it is certain which deck that is: two
    /// decks may carry one name, and then only the picked one is known. For
    /// what is kept by deck, where a wrong one is worse than none.
    #[must_use]
    pub fn certain_deck(&self) -> Option<&DeckSummary> {
        let deck = self.played_deck()?;
        let picked = self.next_deck().is_some_and(|next| next.id == deck.id);
        let mut named = self.decks.iter().filter(|other| other.name == deck.name);
        (picked || (named.next().is_some() && named.next().is_none())).then_some(deck)
    }

    /// Takes a deck off the shelf until its Undo runs out (S-10): it is
    /// hidden at once and deleted only by [`Self::flush_delete`]. A deck
    /// already waiting is flushed first, and that request is handed back.
    pub fn stage_delete(&mut self, index: usize) -> Option<LobbyRequest> {
        let id = self.decks.get(index)?.id.clone();
        if self.staged_delete.as_deref() == Some(id.as_str()) {
            return None;
        }
        let earlier = self.flush_delete();
        if self.deck == Some(index) {
            self.deck = self
                .decks
                .iter()
                .position(|d| d.id != id && Some(&d.id) != self.staged_delete.as_ref());
        }
        self.staged_delete = Some(id);
        earlier
    }

    /// The deck waiting for its Undo, by id.
    #[must_use]
    pub fn staged_delete(&self) -> Option<&str> {
        self.staged_delete.as_deref()
    }

    /// Undo: the deck is back on the shelf, and nothing was sent.
    pub fn undo_delete(&mut self) {
        self.staged_delete = None;
    }

    /// Sends the waiting deletion now: its Undo ran out, or the screen
    /// changed, or the client is closing (S-10). Sent whatever else is in
    /// flight, because a player who saw the deck go must not see it again.
    pub fn flush_delete(&mut self) -> Option<LobbyRequest> {
        let deck_id = self.staged_delete.take()?;
        if !self.has_a_performer() {
            return None;
        }
        self.busy = true;
        Some(LobbyRequest::DeleteDeck { deck_id })
    }

    /// Saves a deck outright. `cards` are gateway rows, each `"N Card Name"`.
    ///
    /// This is the starter-deck button; the builder's saves stand in a line
    /// of their own ([`crate::deckbuilder::saves`]).
    pub fn create_deck(&mut self, name: &str, cards: Vec<String>) -> Option<LobbyRequest> {
        if self.busy || !self.has_a_performer() || cards.is_empty() {
            return None;
        }
        self.busy = true;
        self.note(Phrase::SavingDeck);
        Some(LobbyRequest::SaveDeck {
            deck_id: None,
            name: name.to_string(),
            cards,
            sideboard: Vec::new(),
            commanders: Vec::new(),
            format: None,
        })
    }

    /// The deck builder, whatever screen is showing.
    #[must_use]
    pub fn builder(&self) -> &DeckBuilder {
        self.scoped_builder.as_deref().unwrap_or(&self.builder)
    }

    /// The deck builder, to type into.
    pub fn builder_mut(&mut self) -> &mut DeckBuilder {
        self.scoped_builder
            .as_deref_mut()
            .unwrap_or(&mut self.builder)
    }

    /// Reuses the normal builder screen without cloning or replacing its library
    /// pool. The session owner handles saving; normal replies remain isolated.
    pub fn open_scoped_builder(&mut self, builder: DeckBuilder) {
        self.scoped_builder = Some(Box::new(builder));
        self.close_library_for_the_builder();
        self.screen = Screen::Build;
    }

    /// Returns from a minigame editor without requesting a normal deck refresh.
    pub fn close_scoped_builder(&mut self) -> bool {
        if self.scoped_builder.take().is_none() {
            return false;
        }
        // A revocation or a late seat handover can already own the screen.
        if matches!(self.screen, Screen::Build) {
            self.screen = Screen::Table;
        }
        true
    }

    /// Whether the visible editor belongs to a minigame session.
    #[must_use]
    pub const fn scoped_builder(&self) -> bool {
        self.scoped_builder.is_some()
    }

    /// The library editor targeted by a late normal auto-save acknowledgement,
    /// even when a separate minigame editor is currently visible.
    pub fn library_builder_mut(&mut self) -> &mut DeckBuilder {
        &mut self.builder
    }

    /// Opens the builder on a new deck, fetching the pool the first time.
    ///
    /// The pool outlives a visit deliberately: it is the same few hundred
    /// cards every time, and a player who steps out to look at the tables
    /// should not pay for it again on the way back. It does not outlive the
    /// session it was fetched under (#270; `forget_the_session`).
    pub fn build_deck(&mut self) -> Option<LobbyRequest> {
        if !self.has_a_performer() {
            return None;
        }
        self.scoped_builder = None;
        self.builder.start_new();
        self.close_library_for_the_builder();
        self.screen = Screen::Build;
        self.needs_pool()
    }

    /// Opens the builder on a saved deck.
    pub fn edit_deck(&mut self, index: usize) -> Option<LobbyRequest> {
        if self.busy || !self.has_a_performer() {
            return None;
        }
        let deck_id = self.decks.get(index)?.id.clone();
        self.scoped_builder = None;
        self.close_library_for_the_builder();
        // The deck last edited stands in the builder until this one lands, and
        // an answer that never comes would leave it there under this tile:
        // what the player then edits is saved over the wrong deck.
        self.builder.start_new();
        self.opening_deck = true;
        self.screen = Screen::Build;
        self.busy = true;
        self.note(Phrase::OpeningDeck);
        Some(LobbyRequest::LoadDeck { deck_id })
    }

    /// Deletes a saved deck.
    pub fn delete_deck(&mut self, index: usize) -> Option<LobbyRequest> {
        if self.busy || !self.has_a_performer() {
            return None;
        }
        let deck_id = self.decks.get(index)?.id.clone();
        self.busy = true;
        self.note(Phrase::DeletingDeck);
        Some(LobbyRequest::DeleteDeck { deck_id })
    }

    /// Leaves the builder for the tables.
    pub fn close_builder(&mut self) -> Option<LobbyRequest> {
        if self.close_scoped_builder() {
            return None;
        }
        self.screen = Screen::Table;
        self.busy = false;
        self.refresh()
    }

    /// Updates the in-memory deck list and selected deck without clearing
    /// `busy` or triggering side-effect requests (`ListSeats` / `ListGames`).
    pub fn update_decks_in_place(&mut self, decks: Vec<DeckSummary>, select_id: Option<&str>) {
        let chosen = select_id.map(str::to_owned).or_else(|| {
            self.deck
                .and_then(|i| self.decks.get(i))
                .map(|d| d.id.clone())
        });
        self.decks = decks;
        let at = |id: &str| self.decks.iter().position(|d| d.id == id);
        self.deck = chosen
            .as_deref()
            .and_then(at)
            .or_else(|| self.use_once_listed.take().and_then(|id| at(&id)))
            .or_else(|| (!self.decks.is_empty()).then_some(0));
    }

    /// Selects `deck_id` the next time `ListDecks` refreshes the deck list.
    pub fn remember_saved_deck(&mut self, deck_id: &str) {
        self.use_once_listed = Some(deck_id.to_string());
    }

    /// The pool, for a table: naming a card searches it in the client's own
    /// language, and a player may reach a table without ever opening the
    /// builder.
    pub fn pool_for_the_table(&mut self) -> Option<LobbyRequest> {
        self.needs_pool()
    }

    /// The pool request, when the builder has not got one yet.
    ///
    /// Guarded by its own flag rather than by [`Lobby::busy`]: the lobby polls
    /// the table list every couple of seconds, so `busy` is true far too often
    /// for it to mean "do not open a screen" — a player clicking *new deck*
    /// while a poll was in flight would have found nothing happening. The flag
    /// says what is actually meant, which is that the pool is fetched once.
    fn needs_pool(&mut self) -> Option<LobbyRequest> {
        if self.builder.loaded() || self.pool_requested {
            return None;
        }
        self.pool_requested = true;
        self.note(Phrase::LoadingPool);
        Some(LobbyRequest::LoadPool)
    }

    /// Whether the sign-in form is creating an account.
    fn registering(&self) -> bool {
        self.screen == (Screen::SignIn { registering: true })
    }

    /// Whether there is anybody to perform a request — see [`Performer`].
    fn has_a_performer(&self) -> bool {
        !matches!(self.performer, Performer::Nobody)
    }

    fn buffer_mut(&mut self, field: Field) -> &mut TextBuffer {
        match field {
            Field::Gateway => &mut self.gateway_url,
            Field::GatewaySearch => &mut self.gateway_search,
            Field::Username => &mut self.username,
            Field::GuestName => &mut self.guest_name,
            Field::DisplayName => &mut self.display_name,
            Field::Password => &mut self.password,
            Field::PasswordAgain => &mut self.password_again,
            Field::RoomPassword => &mut self.room_password,
            Field::RoomName => &mut self.room_name,
            Field::TableAssist => &mut self.table_assist,
            Field::RoomAssist => &mut self.room_assist,
            Field::TableLife => &mut self.table_life,
            Field::TableTime => &mut self.table_time,
            Field::RoomCounter => &mut self.room_counter,
            Field::TeamName => &mut self.team_name,
            Field::RoomBoard(at) => &mut self.room_boards[usize::from(at).min(7)],
            Field::Search => &mut self.search,
            Field::DeckSearch => &mut self.deck_search,
            Field::DeckFolder => &mut self.deck_folder,
            Field::DeckTags => &mut self.deck_tags,
            Field::ReplaySearch => &mut self.replay_search,
            Field::DraftSearch => &mut self.draft_search,
            Field::SettingsSearch => &mut self.settings_search,
            Field::BanSearch => &mut self.bans.search,
            Field::OwnName => &mut self.own_name,
            Field::AccountPassword => &mut self.account_password,
        }
    }

    /// The id of the selected deck, or `None` with a nudge on the status line.
    fn picked_deck(&mut self) -> Option<String> {
        if self.busy || !self.has_a_performer() {
            return None;
        }
        let Some(deck) = self.deck.and_then(|i| self.decks.get(i)) else {
            self.refuse(Phrase::PickADeckFirst);
            return None;
        };
        Some(deck.id.clone())
    }
}

/// The sentence a ban is told in (beta.8): the admin's reason, and the
/// end when there is one ([`ban_end`]).
#[must_use]
pub fn ban_sentence(lang: crate::i18n::Lang, reason: &str, until: Option<&str>) -> String {
    // Both are the gateway's words inside this client's sentence.
    let clean = |text: &str| baylee_protocol::refusal::clean_text(text).unwrap_or_default();
    let reason = clean(reason);
    match until {
        Some(until) => Phrase::BannedUntil.fill(lang, &[&ban_end(&clean(until)), &reason]),
        None => Phrase::BannedForGood.fill(lang, &[&reason]),
    }
}

/// A ban's end as a player reads it: `2026-10-20T18:00:00Z` is
/// `2026-10-20 18:00 UTC`. Said in UTC, as the gateway said it: the client
/// reads no time zone here. Anything not of that shape is shown as it came.
#[must_use]
pub fn ban_end(until: &str) -> String {
    let shaped = until.len() >= 16
        && until.is_char_boundary(10)
        && until.is_char_boundary(16)
        && until.as_bytes().get(10) == Some(&b'T');
    if shaped && until.ends_with('Z') {
        format!("{} {} UTC", &until[..10], &until[11..16])
    } else {
        until.to_string()
    }
}

/// What a gateway's refusal of a sign-in or a session says about the
/// account (beta.8), read off a `403`'s body: a ban
/// ([`LobbyEvent::Banned`]) or a password an admin reset
/// ([`LobbyEvent::PasswordChangeNeeded`]). `None` for any other refusal,
/// which is shown as the gateway worded it.
#[must_use]
pub fn account_refusal(status: u16, body: &[u8]) -> Option<LobbyEvent> {
    #[derive(Deserialize)]
    struct Refused {
        #[serde(default)]
        ban: Option<BanBody>,
        #[serde(default)]
        password_change: bool,
    }
    #[derive(Deserialize)]
    struct BanBody {
        reason: String,
        #[serde(default)]
        until: Option<String>,
    }
    if status != 403 {
        return None;
    }
    let refused: Refused = serde_json::from_slice(body).ok()?;
    if let Some(ban) = refused.ban {
        return Some(LobbyEvent::Banned {
            reason: ban.reason,
            until: ban.until,
        });
    }
    refused
        .password_change
        .then_some(LobbyEvent::PasswordChangeNeeded)
}

#[cfg(test)]
mod tests;
