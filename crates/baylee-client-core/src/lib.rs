//! baylee-client-core — everything a duel client decides, with no renderer,
//! no transport, and no I/O but one: the language-model seat's settings
//! file and spend book ([`llmseat`]), on native targets only.
//!
//! # Why the brain is a separate crate
//!
//! The platform plans two very different applications on top of the same duel:
//! the standalone Bevy table client, and later an open world in which a duel
//! happens inside a larger game. Those share every interesting decision — how
//! seats are arranged, when identical permanents may be drawn as one card,
//! which answers a pending choice will accept, how much texture memory a board
//! is allowed — and share none of the plumbing.
//!
//! Keeping the decisions here has two payoffs. Reuse is the obvious one. The
//! bigger one is that all of it is testable as arithmetic: a headless test can
//! assert that a tapped token never hides inside an untapped stack, or that an
//! eight-seat board fits a phone's texture budget, without starting a window.
//!
//! # Layers
//!
//! ```text
//!   baylee-view        wire types (no rules kernel)
//!        ^
//!   baylee-client-core layout · board model · interaction · image policy
//!        ^
//!   baylee-client      Bevy plugin: meshes, UI, input, asset loading
//! ```
//!
//! Nothing in this crate knows what a frame is.

#![warn(missing_docs)]
// Layout and threat arithmetic converts small counts (seats, cards in a lane,
// permanents on a board) into floats. Every one of them is bounded by what
// fits on a table, orders of magnitude below the point where an f32 mantissa
// loses a whole number, so the conversions are exact in practice.
#![allow(clippy::cast_precision_loss)]

// The tests look cards up, so their binary holds the pool.
#[cfg(test)]
use baylee_cards_pool as _;

pub mod abilitysheet;
pub mod administrator;
pub mod aiplayers;
pub mod airborne;
pub mod aisaid;
pub mod annotations;
pub mod arrange;
pub mod assistant;
pub mod atmosphere;
pub mod audiomix;
pub mod automation;
pub mod avatar;
pub mod awards;
pub mod banlist;
pub mod bans;
pub mod board;
pub mod browser;
pub mod bugreport;
pub mod cachefill;
pub mod calls;
pub mod card_face;
pub mod cardcrest;
pub mod cardplate;
pub mod cardquery;
pub mod cardrail;
pub mod cardsearch;
pub mod caretspot;
pub mod challenges;
/// Words for the options of a choice made while something resolves or enters.
pub mod choicewords;
pub mod combat;
pub mod combat_auto;
pub mod commanderdamage;
pub mod controls;
pub mod cue;
pub mod damage;
pub mod decisionclock;
pub mod deckbuilder;
pub mod deckcheck;
pub mod deckled;
pub mod deeplink;
pub mod depart;
pub mod deployment;
pub mod dial;
pub mod dice;
pub mod division;
pub mod dungeonmap;
pub mod echoes;
pub mod feltcut;
pub mod feltveins;
pub mod feltwarp;
pub mod filterdialog;
pub mod firewheel;
pub mod funding;
pub mod gamelog;
pub mod granted;
pub mod graphics;
pub mod guard;
pub mod halves;
pub mod handdrawer;
pub mod handshare;
pub mod i18n;
pub mod images;
pub mod interaction;
pub mod keep_targets;
pub mod layout;
pub mod ledge;
pub mod lifeflash;
pub mod llmseat;
pub mod lobby;
pub mod lostbanner;
pub mod manage;
pub mod manapip;
pub mod manaplan;
pub mod manapool;
pub mod memorial;
pub mod modepick;
pub mod music;
pub mod notices;
pub mod padfamily;
pub mod padmap;
pub mod passage;
pub mod paystage;
pub mod peekchips;
pub mod phasepace;
pub mod phonemarks;
pub mod phyrexian;
pub mod picker;
pub mod picture;
pub mod planeworld;
pub mod portrait;
pub mod prefs;
pub mod prose;
pub mod quiet;
pub mod ranks;
pub mod reconnect;
pub mod refusal;
pub mod replay;
pub mod resume;
pub mod reveals;
pub mod ringsign;
pub mod roomplan;
pub mod rowscroll;
pub mod season;
pub mod seatbar;
pub mod seatplate;
pub mod settings_map;
pub mod shellkeys;
pub mod sizewords;
pub mod sky;
pub mod social;
pub mod source_choice;
pub mod strike;
pub mod tabletop;
pub mod tableview;
pub mod terms;
pub mod textbuf;
pub mod textface;
pub mod tilenoise;
pub mod timing;
pub mod touch;
pub mod tower;
pub mod type_names;
pub mod typechange;
pub mod typechooser;
pub mod unprinted_mode;
pub mod updating;
pub mod usage;
pub mod userdirs;
pub mod waiting;
pub mod webpage;
pub mod wsticket;
pub mod zones;

/// View builders for tests.
///
/// Reachable from a crate above this one through the `test-support` feature,
/// which only a dev-dependency ever turns on: `baylee-client` has tests that
/// need a `PlayerView` and no way to spell one, and a second builder written
/// out there would drift from this one.
#[cfg(any(test, feature = "test-support"))]
pub mod test_support;

pub use automation::{AutoAnswer, AutoPilot, PhaseOrders};
pub use board::{
    BoardModel, CardGroup, FannedCard, Lane, SeatPod, StackItem, ThreatSummary, TokenChip, ZonePile,
};
pub use browser::{BrowseRow, BrowseZone, Browser};
pub use card_face::{
    CardFace, CardText, CardTextEntry, Characteristics, FaceText, Stats, TextBlock,
};
pub use deckbuilder::{
    BuildField, Counts, Coverage, DeckBuilder, Entry, Group, PoolCard, Problem, Sort, Zone,
};
pub use i18n::{Lang, Phrase};
pub use images::{ArtSize, ImageKey, ImageRequest, TextureBudget};
pub use interaction::{CombatFocus, Interaction, Prompt, SelectionOutcome, Turn};
pub use layout::{FanPose, LaneKind, PileKind, SeatSlot, TableLayout};
pub use lobby::{
    DeckSummary, Field, FieldKind, GameListing, GameMode, GameQuery, GameSeat, GameSummary, Lobby,
    LobbyEvent, LobbyRequest, Screen, SeatHandover, Tone,
};
pub use prefs::{Action, AutoRule, AutoRules, Chord, Keymap, Preferences};

/// Re-exported wire types, so a downstream crate needs one dependency to talk
/// to a host and render the result.
pub use baylee_view as view;

pub mod tableicons;

/// Explicit targeting shortcuts and selectable identities.
pub mod targeting;

/// Which exiled cards are suspended and how long they still wait.
pub mod suspended;

/// Explicit old/new word choices for resolving text changes.
pub mod text_choice;

/// Separate decision actor, resource owner and entitled private hands.
pub mod decision;
pub mod decisionfold;
/// What the client remembers of a player's answers to their triggers.
pub mod recall;
pub mod searched;
/// The order a player's own simultaneous triggers go on the stack.
pub mod triggerorder;

/// Whose chair the bottom of the table is shown from while this seat
/// controls another player (CR 724.5), and who decides for whom.
pub mod perspective;
