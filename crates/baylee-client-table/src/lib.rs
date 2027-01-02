//! baylee-client-table — the duel half of the Bevy client.
//!
//! # Shape
//!
//! Everything that *decides* lives in `baylee-client-core` and is tested
//! headlessly. This crate is the part that cannot be: meshes, textures, input
//! devices, and a camera.
//!
//! ```text
//!   host          a socket, or an engine in this process
//!     |  HostMessage
//!     v
//!   Duel          the client's state: static payload, latest view, board model
//!     |  BoardModel
//!     v
//!   table/hud     3D pods and cards, 2D overlay
//! ```
//!
//! # Embedding
//!
//! [`DuelPlugin`] is a plugin, not an application. The open-world client adds it
//! to an app it already owns, installs a host, and pushes [`DuelCommand::Open`]
//! when two players sit down — the duel takes over the screen and hands it back
//! on [`DuelCommand::Close`]. Nothing here creates a window or a schedule of its
//! own: `baylee-client`, the crate above this one, owns the app and its
//! `main.rs`, and adds this plugin to it.

#![warn(missing_docs)]
// The client converts small counts (seats, cards in a lane, list indices) to
// floats for layout. All are bounded by what fits on a table.
#![allow(clippy::cast_precision_loss)]
// Bevy's system-param contract takes `Res`, `Query` and friends by value —
// they *are* the parameter, and a reference to one is not a system param at
// all. The lint cannot see that, and firing it on every system would bury the
// cases where it is right.
#![allow(clippy::needless_pass_by_value)]
// macOS's linker says the test binary's `__eh_frame` is past the 16 MB a
// compact unwind entry can point into (`baylee-client`'s `main.rs` has the
// measurement and the reason). It slows a panic's unwinding and nothing
// else, and the cure would change every macOS build's codegen, so the linker
// is heard everywhere but in this crate's unwinding macOS test binary.
#![cfg_attr(
    all(test, target_os = "macos", panic = "unwind"),
    allow(linker_messages)
)]

// The tests look cards up, so their binary holds the pool.
#[cfg(test)]
use baylee_cards_pool as _;

// PLATFORM(browser): the harness is a loopback HTTP server, and a page cannot listen. Said once
// here, so that what belongs to the harness asks for the feature alone.
#[cfg(all(feature = "dev-control", target_arch = "wasm32"))]
compile_error!("the `dev-control` harness needs a socket to listen on; build the page without it");

pub mod abilities;
mod administrator;
pub mod aibadge;
pub mod ambience;
#[cfg(target_os = "macos")]
pub mod app_icon;
pub mod arrangement;
pub mod arrowmat;
#[cfg(not(target_arch = "wasm32"))]
pub mod artreader;
pub mod aside;
pub mod badgemat;
pub mod beside;
pub mod boards;
pub mod cachefill;
pub mod card_loading;
pub mod cardart;
pub mod cardmat;
pub mod cardtext;
pub mod castmodes;
pub mod challenge_art;
pub mod chatglass;
pub mod chatter;
pub mod choices;
pub mod combatfx;
pub mod combatlines;
/// The console a Windows release build opens only on `--console`.
pub mod console;
pub mod deck_frame;
pub mod depart;
pub mod dial;
pub mod dice;
pub mod elimination;
pub mod event_cosmetics;
pub mod face;
pub mod feltmat;
pub mod files;
pub mod filterui;
pub mod flip;
pub mod floormat;
pub mod free;
pub mod frontal;
pub mod gpu;
pub mod grasp;
pub mod hand_order;
/// What the harness's environment says below it.
#[cfg(all(feature = "dev-control", not(target_arch = "wasm32")))]
pub mod harness;
pub mod host;
pub mod hud;
pub mod sizes;
#[cfg(all(feature = "dev-control", not(target_arch = "wasm32")))]
mod upkeep_dice;
pub use hud::logpanel::citations::{LogCitations, LogMarkKind};
pub mod input;
pub mod insignia;
pub mod itemart;
pub mod journey;
/// The keyboard stays with the active window, or Windows beeps at every key.
#[cfg(windows)]
pub mod keyboard_focus;
pub mod keys;
pub mod lan;
pub mod leaving;
mod lifecycle;
pub mod lifeflash;
pub mod loading;
pub mod mana_ai;
mod mana_hooks;
pub mod mana_stream;
pub mod manasources;
pub use baylee_client_kit::manaui;
pub mod markatlas;
pub mod marksmat;
pub mod matmat;
pub mod media;
pub mod memory;
pub mod modesheet;
pub mod net;
#[cfg(test)]
pub(crate) mod offscreen;
pub mod outside;
pub mod pad;
pub mod participant_names;
pub mod passing;
pub mod pipelines;
pub mod pixels;
pub mod planeworld;
pub mod platemat;
pub mod prefs;
pub mod quality;
pub mod rank_art;
pub mod recall;
pub mod records;
pub mod replay;
pub mod rowbar;
pub mod scenepass;
pub mod searched;
pub mod settings;
pub mod sheen;
pub mod shellkit;
pub mod shellmat;
pub mod shellui;
pub mod sky;
pub mod softkeys;
pub mod softshadow;
pub mod sound;
#[cfg(feature = "dev-control")]
pub mod staged;
pub mod table;
pub mod targeting;
#[cfg(test)]
mod test_hand;
#[cfg(any(test, feature = "test-support"))]
pub mod test_pointer;
pub mod textures;
pub mod tilenoise;
pub mod tokenart;
pub mod touch;
pub mod towerprints;
pub mod towerui;
pub mod transport;
pub mod ui_button;
pub mod unlit;
pub mod vista;
pub mod wallclock;
pub mod window_icon;

use baylee_client_core::automation::{self, AutoPilot, Situation};
use baylee_client_core::board::BoardModel;
use baylee_client_core::browser::Placement;
use baylee_client_core::i18n::{Phrase, Refusal};
use baylee_client_core::interaction::Interaction;
use baylee_client_core::layout::TableLayout;
use baylee_client_core::reconnect::{LinkNote, Retry, Window, gave_up};
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_view::{GameStatic, PlayerView};
use bevy::prelude::*;
use host::{DuelHost, HostMessage, LinkState};

#[cfg(any(
    test,
    feature = "embedded-host",
    target_arch = "wasm32",
    target_os = "android",
    target_os = "ios"
))]
pub use host::LocalHost;
pub use net::{NetworkHost, SeatTicket};

/// Requests the outer client's assistant for the current seat's log.
#[derive(Message)]
pub struct OpenLogAssistant;

/// Whether a duel is on screen.
///
/// A state rather than a flag so that an embedding application can run its own
/// systems in [`DuelPhase::Closed`] and have every duel system stop cleanly,
/// without the duel having to know what else exists.
#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum DuelPhase {
    /// No duel; the host application owns the screen.
    #[default]
    Closed,
    /// The table is prepared beneath its loading cover. Input remains
    /// disabled until render readiness and the shared entrance complete.
    Opening,
    /// A duel is on screen.
    Playing,
    /// The game has ended and the result is being shown.
    Finished,
}

/// How the client's own update stands, from the embedding application: what a
/// table that is too new for this client says about it.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OwnUpdate(pub baylee_client_core::updating::Updating);

/// Asks the duel to open or close, from an embedding application.
#[derive(Message, Clone, Debug)]
pub enum DuelCommand {
    /// Take over the screen; a host must already be installed.
    Open,
    /// Tear the duel down and return the screen.
    Close,
}

/// The format of the game that the next [`DuelCommand::Open`] opens, as
/// `FormatId as u8`; `None` where the opener does not know it. Written by
/// the opener just before `Open`, and read with it ([`Duel::mana_format`]):
/// an `Open` with no such message opens with `None`, so one game's format
/// never carries into the next.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpeningFormat(pub Option<u8>);

impl OpeningFormat {
    /// The format a lobby table's rules name by key (`"commander"`,
    /// `"highlander"`, `"freeform"`, `"standard"`); any other key (a Scryfall
    /// format the host picked) is not a format the engine plays by, so `None`.
    /// Standard plays Freeform, as in the gateway's ranked pairing
    /// (`ranked/deck.rs`) and the Mana net's training rows (#604).
    #[must_use]
    pub fn of_key(key: Option<&str>) -> Self {
        use baylee_core::preset::FormatId;
        let id = match key.map(str::to_ascii_lowercase).as_deref() {
            Some("commander") => Some(FormatId::Commander),
            Some("highlander") => Some(FormatId::Highlander),
            Some("freeform" | "standard") => Some(FormatId::Freeform),
            _ => None,
        };
        Self(id.map(|id| id as u8))
    }
}

/// Something the duel tells the embedding application.
#[derive(Message, Clone, Debug)]
pub enum DuelReport {
    /// The game ended.
    Finished,
    /// Something went wrong; the string is safe to show a player.
    ///
    /// Not necessarily fatal, and deliberately not the signal to leave a
    /// table. The gateway's `Error` envelope carries the engine's refusal of
    /// a *single action* — "illegal action for your seat" — through the same
    /// door, so a shell that returned to the lobby on every one of these
    /// would eject a player for a misclick.
    Failed(String),
    /// The table cannot be reached and this client has stopped trying.
    ///
    /// The one report that does mean the duel is over as far as this client
    /// is concerned, which is why it is its own variant rather than another
    /// [`DuelReport::Failed`] string for a reader to pattern-match prose on.
    Unreachable,
}

/// What became of the actions this client sent, in order, for whoever keeps a
/// trace of them: an Advent puzzle's winning trace is what the gateway
/// replays (`advent_duel`, above the table, reads these).
#[derive(Message, Clone, Debug, PartialEq)]
pub enum Sent {
    /// An action left for the host.
    Submitted(PlayerAction),
    /// The host answered with a view or a question: the last action stood.
    Accepted,
    /// The host refused the last action.
    Refused,
}

/// The installed source of duel state.
#[derive(Resource)]
pub struct InstalledHost(pub Box<dyn DuelHost>);

/// The retry schedule for a table whose socket went away.
///
/// A resource rather than a field on [`Duel`] because it survives what `Duel`
/// does not: `Duel::default()` is written over the whole struct when a duel
/// **opens**, and a schedule that reset there would forget how long it had
/// been trying every time anything else about the duel changed.
///
/// It said "closes" until 20.09.2026 and the code has always said `Open`
/// (`handle_commands`). The difference is load-bearing now rather than
/// pedantic: `lobby::systems::came_back` reads the finished game's verdict
/// off `Duel` *after* the close, which is only sound because nothing clears
/// it there.
#[derive(Resource, Default)]
pub struct Reconnect {
    /// Native suspension stops work until the app returns to the foreground.
    suspended: bool,
    /// When to dial next.
    schedule: Retry,
    /// Whether the player has already been told this one is hopeless, so the
    /// report goes out once rather than once a frame.
    told: bool,
}

/// A tap that has been made and not yet sent.
///
/// There is no undo in the engine and there should not be one — a journaled,
/// deterministic kernel does not roll back — so the client's job is to make
/// the irreversible **two-stage**. The first tap arms; a second tap on the
/// same card, the confirm key, or the button in the prompt bar sends it;
/// cancel disarms with nothing on the wire.
///
/// Mana abilities are the exception and stay one tap. Floating mana is the
/// one cheap mistake in the game: it empties at end of step, and a wrong
/// colour is fixed by tapping another land. Confirming those would put a
/// second click on the most common action a player makes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Armed {
    /// The card or permanent the player tapped.
    pub object: ObjectId,
    /// What the second tap will do with it.
    pub deed: Deed,
}

/// What this client is currently proposing the player tap, and on whose
/// authority.
///
/// An enum with a variant per source rather than an `Option<&Armed>` beside an
/// `Option<&Plan>`: two options are four states, two of which are nonsense,
/// and the third source this grows in six months would arrive as a third
/// `Option` that every reader could go on ignoring. A `match` here has to name
/// it.
///
/// The two are not the same claim, which is the point of telling them apart at
/// all. [`Self::Armed`] is a **commitment** — the player picked something and
/// a second tap sends it, because the deed cannot be taken back.
/// [`Self::Paying`] is a **draft**: the taps a payment would make, which the
/// player corrects before saying Pay — the planner's suggestion, the taps
/// the player chose, and the sources the player struck. It is the same draft
/// whether the payment is for a deed armed before it is cast (`armed` names
/// it) or for a CR 605.3a window the engine holds open, where nothing is
/// armed, because tapping a land for mana is one tap by the rule at the top
/// of this file — mana abilities are the exemption the arming contract was
/// written with, and a payment window is made of nothing else.
///
/// Which of the two a frame is in is [`Duel::proposing`]'s to say, and it says
/// the commitment: **an armed deed wins over an open window**, because a
/// window opening underneath a choice the player already made does not get to
/// relight the board around it.
#[derive(Debug, Clone, Copy)]
pub enum Proposing<'a> {
    /// Nothing at all: the ordinary state of the game.
    Nothing,
    /// A deed waiting on its second tap that taps nothing for its mana.
    Armed(&'a Armed),
    /// A payment's draft ([`baylee_client_core::paystage::Staging`]).
    Paying {
        /// The deed the payment is for, when it was armed; `None` in an
        /// open window.
        armed: Option<&'a Armed>,
        /// What the suggestion adds to the chosen taps, when anything plans
        /// the rest.
        plan: Option<&'a baylee_client_core::manaplan::Plan>,
        /// The taps the player chose, in the order they will be made.
        staged: &'a [baylee_client_core::manaplan::Step],
        /// The sources the player struck from the payment.
        struck: &'a [ObjectId],
    },
}

/// Whom [`Duel::pay_staged`] is a draft for.
///
/// A draft belongs to one payment and starts empty for the next: arming a
/// different deed, a window opening, a window owing a different cost.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PayFor {
    /// The taps of an armed deed ([`Deed::Run`]), before anything is sent.
    Armed(ObjectId, RunEnd),
    /// This seat's open payment window, by what it owes.
    Window(baylee_core::mana::ManaCost),
}

/// Who is offering this seat a card that lies in a pile, if anyone.
///
/// The hand's two lights, asked of the cards the hand does not hold — a
/// graveyard, an exile pile, the command zone — which the table draws on the
/// pile and the zone browser on its rows (#242). Two answers rather than a
/// flag for the hand's reason: one is the game saying yes, the other is this
/// client offering to tap lands first, and a player who cannot tell them
/// apart cannot tell a click that acts from a click that spends the mana.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reach {
    /// The engine: a click plays it, casts it, or activates something on it,
    /// with what is already floating. Gold in the hand.
    Offered,
    /// This client: a click taps lands first and then casts it
    /// ([`Duel::reachable`]). Indigo in the hand.
    Taps,
    /// Nobody yet: the spell being cast could target it at the X now on the
    /// dial ([`xpreview`]). A light and no click; the colour of a card a
    /// question takes.
    AtThisX,
}

/// What an [`Armed`] tap is waiting to do.
///
/// Some variants are *intents* rather than built actions; an ability carries
/// its action so it can be re-checked. That is the same rule
/// [`ManaRun`] follows step by step: between the two taps the engine may have
/// withdrawn the option, so every path that fires one of these resolves it
/// against the *current* `LegalActions` and disarms instead of guessing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Deed {
    /// Cast the spell, or play the land — `Interaction::play_card`.
    Play,
    /// Activate exactly this ability.
    ///
    /// The action and not its position in the chooser: a list rebuilt after
    /// the engine withdrew an earlier entry would shift under a stored
    /// index and fire the neighbour. Membership in the rebuilt list is
    /// checked before it is sent, so an ability that is gone disarms.
    Ability(PlayerAction),
    /// Suspend the card — `Interaction::suspend`.
    ///
    /// Its own deed rather than a shape of [`Self::Play`], because it is not
    /// playing the card: "rather than cast this card from your hand, pay {U}
    /// and exile it with four time counters on it" (CR 702.62a).
    Suspend,
    /// Exile a card face down for later — `Interaction::foretell` (CR 702.143a).
    Foretell,
    /// Tap the sources of this plan, then do `then` — see [`ManaRun`].
    Run {
        /// The taps, and the cost they are for.
        plan: baylee_client_core::manaplan::Plan,
        /// What the floated mana is spent on when the last tap is made.
        then: RunEnd,
    },
}

/// What a mana run does once the mana is up.
///
/// The run makes mana for a particular cast, suspend, foretell or activation.
/// That action is remembered from confirmation and rechecked against the engine's
/// actual offer after the final tap; it is never guessed from the new list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunEnd {
    /// Activate this exact ability after its mana has been made.
    Ability(u32),
    /// `PlayerAction::CastSpell`.
    Cast,
    /// `PlayerAction::Suspend`.
    Suspend,
    /// `PlayerAction::Foretell`.
    Foretell,
    /// Nothing at all: the taps **are** the point.
    ///
    /// A mana bubble pours one mana into the pool and the player spends it
    /// themselves, so the run is a single step with a colour already in its
    /// hand. That is also the whole of how "the card taps only once the mana
    /// has been chosen" is arranged — the activation is not sent until the
    /// pip is pressed, and `asking` answers the engine's `ChooseColor` on the
    /// very next frame.
    Float,
}

/// The client's own question: what to do with a card offering several plays.
///
/// It is the same chooser the engine's own `Pending::ChooseCastMode` opens —
/// [`Self::prompt`] builds a real `Prompt::CastMode` and the prompt bar draws
/// it through [`crate::choices::options`] like any other — asked one step
/// earlier. The engine counts a spell's ways against the mana that is already
/// floating and cannot do otherwise; this client is what floats that mana, so
/// it is the one that has to ask first. [`crate::castmodes`] is where the ways
/// come from, and its module doc is what will not be offered.
///
/// The answer is remembered in [`Duel::cast_answer`] rather than here, because
/// it outlives the menu: the menu closes on the press that picks a row, and
/// the engine asks its own question several round trips later.
#[derive(Debug, Clone)]
pub struct CastMenu {
    /// The card in hand the chooser is about.
    pub card: ObjectId,
    /// The ways, in the order they are drawn.
    pub modes: Vec<crate::castmodes::ReachableMode>,
    /// The cost of a suspend action, drawn after the casting rows.
    pub suspend_cost: Option<baylee_core::mana::ManaCost>,
    /// Which row the cursor is on.
    pub pick: usize,
}

impl CastMenu {
    /// The cast rows, in the shape the prompt bar already knows how to draw.
    /// The sheet draws the client's suspend row from [`Self::suspend_cost`].
    ///
    /// Built on demand rather than stored beside [`Self::modes`]: two copies
    /// of one list are two things that can disagree, and this one is cheap —
    /// it is read only while the chooser stands.
    ///
    /// # Panics
    /// If more than `u32::MAX` casting options were constructed.
    #[must_use]
    pub fn prompt(&self) -> baylee_client_core::interaction::Prompt {
        baylee_client_core::interaction::Prompt::CastMode {
            object: self.card,
            options: self
                .modes
                .iter()
                .enumerate()
                .map(|(i, m)| baylee_engine::choice::CastModeDesc {
                    // This client's own numbering, and it never leaves the
                    // client: the answer travels as a `CastModeKind` and is
                    // matched against the engine's list when the engine
                    // finally asks, because the engine's index is a position
                    // in a list built against the pool at that instant — the
                    // very pool this chooser is about to change.
                    index: u32::try_from(i).expect("option index fits the protocol"),
                    kind: m.kind,
                    cost: m.cost,
                })
                .collect(),
        }
    }

    /// The way row `at` stands for, if the list still has that row.
    #[must_use]
    pub fn mode(&self, at: usize) -> Option<&crate::castmodes::ReachableMode> {
        self.modes.get(at)
    }

    /// The number of selectable rows, including the suspend action.
    #[must_use]
    pub fn row_count(&self) -> usize {
        self.modes.len() + usize::from(self.suspend_cost.is_some())
    }
}

/// What the hover preview has to stand beside.
///
/// A tooltip stands beside the thing it describes, and the two variants are
/// the two qualities of answer the client can give to "where is that thing".
///
/// For a permanent on the felt the answer is exact: the card is a quad with a
/// `GlobalTransform`, so its four corners project to a screen rectangle and
/// the panel can open at its edge. That is [`Self::Card`], and it is what the
/// pointer's own position could never be — the pointer enters a card at its
/// rim, so a panel opened beside *the pointer* opens on top of the card it is
/// describing, which is exactly what it did.
///
/// For a row in the zone browser or an entry in the stack panel there is no
/// such rectangle to hand at the moment the hover is recorded, so the panel
/// falls back to standing beside the pointer, the way an ordinary tooltip
/// does.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum HoverSpot {
    /// Beside the pointer, in logical pixels.
    Point(Vec2),
    /// Beside the card's own screen rectangle, in logical pixels.
    Card(Rect),
}

/// How long another seat's turn must last before *Tisch folgt dem Zug*
/// shows it, in seconds: the house's turns that pass in a blink are skipped
/// and the camera lands where something happens (the owner, 08.10.2026).
pub const FOLLOW_DWELL: f32 = 1.0;

/// The friend this client visited, from the contacts drawer.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WatchingFriend {
    /// The public tag of the friend.
    pub tag: String,
    /// The name shown in contacts.
    pub name: String,
    /// Ranked duels require a named ticket even on reconnect.
    pub ranked: bool,
}

/// The client's own state for one duel.
#[derive(Resource, Default)]
// This is the client's bag of screen state, and each bool is a different
// thing standing open or not: a menu, a preview, a run of taps. They are not
// a mode — most pairs of them occur together — so an enum would have to
// enumerate the product and would be read back through the same number of
// comparisons.
#[allow(clippy::struct_excessive_bools)]
pub struct Duel {
    /// What a filmed scene stages over the host's views (`staged`).
    #[cfg(feature = "dev-control")]
    pub past: staged::Past,
    /// Keep a waiting view on screen while the harness photographs the shelf.
    #[cfg(feature = "dev-control")]
    pub hold_house_turn: bool,
    /// The names the table shows for its participants.
    pub participant_names: participant_names::Names,
    /// What the client remembers of the player's answers, and the runs of
    /// equal triggers being answered.
    pub recall: recall::Recall,
    /// What this seat found in its own library, by deck and searching card.
    pub searches: searched::Searches,
    /// The one-shot automatic combat instruction the player gave, if any.
    pub combat_auto: Option<baylee_client_core::combat_auto::CombatAuto>,
    /// "Keep all remaining" on a copy's new-target questions (report 10).
    pub keep_targets: Option<baylee_client_core::keep_targets::KeepTargets>,
    /// Page of the current legal target list.
    pub target_page: usize,
    /// Whether the attack chooser's rows are folded away (report 25): with
    /// many defenders and creatures they stand over the player's own board.
    /// The player's, for the whole game: the fold row toggles it.
    pub attack_list_folded: bool,
    /// Show legal targets controlled by this seat; `None` shows every seat.
    pub target_filter: Option<PlayerId>,
    /// Stable random surface for this local duel lifetime.
    pub table_pattern: feltmat::TablePattern,
    /// Local, explicit ordering of the visible hand.
    pub hand_order: hand_order::HandOrder,
    /// Group boundaries in the sorted presentation hand.
    pub hand_groups: Vec<hand_order::HandGroup>,
    /// The once-per-game payload.
    pub statics: Option<GameStatic>,
    /// The most recent snapshot.
    pub view: Option<PlayerView>,
    /// Mana colours contributed by the visible battlefield, derived at the
    /// snapshot boundary in `receive_view`. The firewheel animates towards
    /// these values without rereading card abilities every rendered frame.
    pub table_mana: [f32; 5],
    /// Public protection colours for the table and hover preview, read once per view.
    pub protections: shellmat::Protections,
    /// The render model derived from it.
    pub board: Option<BoardModel>,
    /// The choice being answered, if any.
    pub interaction: Option<Interaction>,
    /// What the player had built of the question the link was lost on, until
    /// the question is asked again ([`Interaction::new_keeping`]).
    pub kept_draft: Option<Interaction>,
    /// The answer that has left and that nobody has said a word about yet:
    /// refused, it is the draft again.
    pub in_flight: Option<Interaction>,
    /// What is remembered of a question put aside, and of the last time the
    /// house answered in this seat's place.
    pub aside: aside::Aside,
    /// The last line of the log that says the house answered for this seat.
    pub answered_for: aside::AnsweredFor,
    /// The document that keeps the choice over a restart.
    pub written: aside::restart::Written,
    /// Counts the questions this seat was asked, so that a press can tell
    /// a new one from the same one sent again.
    pub question_number: u64,
    /// This seat's opening-mulligan questions, which the keep question
    /// reads what keeping costs off ([`Prompt::with_mulligans`]).
    ///
    /// [`Prompt::with_mulligans`]: baylee_client_core::interaction::Prompt::with_mulligans
    pub mulligans: baylee_client_core::interaction::MulliganTally,
    /// Seat geometry for the current table.
    pub layout: Option<TableLayout>,
    /// Ongoing change in the number of seats on a free-for-all table.
    pub regroup: Option<arrangement::Regroup>,
    /// The seat the camera is visiting (DESIGN-v7 §2): `None` is home, the
    /// whole ring. A visit moves the camera and nothing else — no card, no
    /// lane, no seat: it never reaches the layout ([`rebuild_board`] seats
    /// the ring without it), so every `Motion` target stands still through
    /// it. Set by a seat's button and `F`/`Shift+F`
    /// ([`input::navigate_to_player`]); cleared by `H`, `Esc`, my own button,
    /// the visited button again, my turn beginning and my own combat
    /// question ([`input::navigate_home`]); read by [`table::frame_table`].
    pub visiting: Option<PlayerId>,
    /// An explicit look at part of the battlefield, relative to the current shot.
    pub inspection: table::Inspection,
    /// One public battlefield group temporarily spread into individual cards.
    pub permanent_fan: Option<baylee_client_core::board::PermanentFan>,
    /// How the seats are placed at this table — the arrangement in
    /// **effect**: this game's switch, else the device's choice for this
    /// seat count, else its default, refused to the ring where it is not
    /// offered and resolved where it is a rule (DESIGN-v8 §2.5–§2.6).
    /// Written by [`arrangement::choose`], read by [`rebuild_board`] (which
    /// has no settings) and by the camera.
    pub arrangement: baylee_client_core::tableview::Arrangement,
    /// The arrangement chosen for this game only: a switch made in the menu
    /// with *remember for this seat count* unticked (DESIGN-v8 §2.6). Wins
    /// over the device's settings until the game ends.
    pub arrangement_game: Option<baylee_client_core::tableview::Arrangement>,
    /// The arrangement menu, while it is open: the row the keyboard stands
    /// on (DESIGN-v8 §2.1, §2.3). The player's, like [`Self::game_menu`].
    pub arrangement_menu: Option<usize>,
    /// The menu's last row, *remember for this seat count*: ticked, a
    /// choice is written to the device's per-count memory; unticked, it is
    /// this game's alone.
    pub arrangement_remember: bool,
    /// *Tisch folgt dem Zug*, as this device's settings say (copied by
    /// [`arrangement::choose`]; DESIGN-v8 §1.1).
    pub follow: bool,
    /// A seat the follow switch is waiting to show: a turn changed hands
    /// while a question was open for me or the pointer was reading the
    /// board shown; shown at the first view that allows it, dropped at the
    /// next turn's start.
    pub follow_pending: Option<PlayerId>,
    /// When the seat in [`Self::follow_pending`] began its turn, on
    /// [`Self::follow_now`]'s clock: the follow switch moves only to a turn
    /// that has lasted [`FOLLOW_DWELL`] (the owner, 08.10.).
    pub follow_since: f32,
    /// The follow switch's clock, in seconds, told once a frame
    /// ([`arrangement::follow_after_the_dwell`]).
    pub follow_now: f32,
    /// The follow switch moved the table and it has not settled yet: a
    /// `Space` pressed now is dropped (DESIGN-v8 §1.1 — a card that moved
    /// under the finger is not the card the finger meant).
    pub follow_settling: bool,
    /// Whose chair the bottom of the table is shown from while this seat
    /// controls another player (CR 724.5): the hand row, and the chip
    /// marked shown (`client-core::perspective`). The question is never
    /// hidden by it; it is named for the player it is asked for.
    pub perspective: baylee_client_core::perspective::Perspective,
    /// How many times [`Self::perspective`] has changed, so the hand that
    /// arrives from another chair is eased in once per change
    /// (`hud::hand::arrive`).
    pub perspective_epoch: u32,
    /// *Dem gesteuerten Spieler folgen* is off on this device (copied by
    /// [`arrangement::choose`]): a decision for a controlled player leaves
    /// the perspective where the player put it. Off by its negative so a
    /// `Duel::default()` follows, as the setting does by default.
    pub control_follow_off: bool,
    /// Whether a land in the hand is only chosen by the first press and
    /// played by the second, as every spell is: a finger's way, unless the
    /// device's settings say otherwise (`TableView::one_tap_lands`).
    pub lands_take_two: bool,
    /// Whose payment a click on a card arms: the Mana-AI's pick or the
    /// heuristic planner's (*Mana-Bezahlung*, copied from the device's settings
    /// by [`arrangement::choose`]). The other is computed beside it and the
    /// two are compared ([`mana_ai`]).
    pub mana_payment: baylee_ai::mana::Payment,
    /// Read-only proposed taps for the hovered hand card, never a draft.
    pub mana_preview: Option<mana_ai::Preview>,
    /// The format of the game at this table, `FormatId as u8`, where whoever
    /// opened the table knows it. The Mana-AI reads it as an input; without
    /// it the heuristic pays.
    pub mana_format: Option<u8>,
    /// The game menu's arrangement row was pressed: the menu opens on the
    /// next frame ([`arrangement::choose`], which holds the settings).
    pub arrangement_menu_asked: bool,
    /// What [`Self::arrangement`] was resolved from, and at how many seats:
    /// the Turntable with rows is decided once per table and held, so a
    /// resize never flips it while the game goes on.
    pub arrangement_latch: Option<(
        baylee_client_core::tableview::Arrangement,
        usize,
        baylee_client_core::tableview::Arrangement,
    )>,
    /// The tear under way, if one is (the owner's of 07.10.2026: a layout
    /// arrangement's change of seat tears the table open, swings the new
    /// seat across and docks it — `layout::transition`). While it runs,
    /// [`Self::layout`] is the stage the cards glide to and the tear holds
    /// the instant layout the stages end on.
    pub tear: Option<Tear>,
    /// The seat of interest the layout was last solved round
    /// ([`rebuild_board`]): a layout arrangement whose [`Self::visiting`]
    /// differs from it is seated again ([`arrangement::lay_the_interest`]),
    /// whoever moved the interest.
    pub interest_laid: Option<PlayerId>,
    /// What a phone's table, which shows one board at a time, shows by
    /// itself ([`boards`]).
    pub boards: boards::Boards,
    /// The free table (the owner, 16.12.2026; [`free`]): the player's
    /// placements of the boards in effect at this table, the ring they are
    /// laid over, how high each board lies, and whether the pointer is
    /// arranging them. Boxed: the duel is moved and copied whole in tests
    /// and replays, and this is the one part of it most tables never use.
    pub free: Box<free::FreeTable>,
    /// The hand's drawer on a phone (DESIGN-v8 WA11,
    /// `client-core::handdrawer`): what the player last did with it.
    pub hand_drawer: baylee_client_core::handdrawer::HandDrawer,
    /// How far open the drawer is drawn, 0 to 1 (`hud::hand_drawer`).
    pub hand_shown: f32,
    /// Whether the question's sheet is folded to its pill (the owner,
    /// 08.10.2026): the fold belongs to the question it was made on.
    pub decision_fold: baylee_client_core::decisionfold::DecisionFold,
    /// Whether another seat's reveal is folded to its pill, keyed on the
    /// reveal's number: the next reveal stands up open.
    pub reveal_fold: baylee_client_core::decisionfold::DecisionFold,
    /// Whether the drawer stands open as drawn — the player's choice and
    /// the question's, and open while the table is still being prepared —
    /// which is what the table's canvas is framed against
    /// (`Canvas::with_drawer`). Written by `hud::hand_drawer::slide_the_hand`.
    pub hand_drawn_open: bool,
    /// How much of the hand stays up when the drawer is shut
    /// (`hud::hand_drawer::keeps`), as drawn.
    pub hand_keeps: f32,
    /// Whether a finger carries a card out of the hand just now
    /// (`hud::hand_drawer::carry`).
    pub hand_carried: bool,
    /// The card the pointer or keyboard cursor is on.
    pub hovered: Option<ObjectId>,
    /// The *place* the pointer is on, for a pile that is drawn through no
    /// card of its own.
    ///
    /// A second field rather than a second meaning for [`Self::hovered`],
    /// because the two are different kinds of thing and only one of them can
    /// be previewed. In practice it is only ever a library: every other pile
    /// is found through its top card, which is an object like any other, and
    /// a library is face down to everybody — its owner included, CR 401.2 —
    /// so it has no card to be found by.
    pub hovered_pile: Option<(PlayerId, baylee_client_core::PileKind)>,
    /// What the preview should stand beside, in logical pixels.
    ///
    /// `None` when the hover came from the keyboard cursor, which has no
    /// position on the screen at all.
    pub hovered_at: Option<HoverSpot>,
    /// A card a line of the game log names, under the pointer in the log
    /// (#300): previewed as the line showed it, in place of [`Self::hovered`]
    /// while it lasts.
    pub hovered_log: Option<hud::LogHover>,
    /// The order of this seat's triggers, while it is being asked
    /// ([`triggersheet`]).
    pub trigger_sheet: Option<baylee_client_core::triggerorder::sheet::Sheet>,
    /// The order just sent, for [`triggersheet::keep_up`] to learn from.
    pub trigger_answer: Option<Vec<baylee_core::ids::ObjectId>>,
    /// What this device keeps about sorting triggers, and what the sheet is
    /// in the middle of ([`triggersheet`]).
    pub triggers: triggersheet::Triggers,
    /// The aspect ratio of the part of the window the table is *seen*
    /// through, once anything has measured it.
    ///
    /// Not the window's. The HUD is on top of the battlefield rather than
    /// beside it and covers about a fifth of it, so a table laid out against
    /// the window is a table the camera then has to fit into something else.
    /// `TableLayout` is built from this; until a frame has been drawn there
    /// is no window to ask, and `None` means "assume a wide screen", which is
    /// the hard-coded `16.0 / 9.0` this replaces.
    pub canvas_aspect: Option<f32>,
    /// The window's class, measured with [`Self::canvas_aspect`]: a phone's
    /// ring is laid on the ellipse, every other window's may be packed on a
    /// frame (`TableLayout::arranged_in`). `None` until measured, read as
    /// a wide window.
    pub canvas_frame: Option<baylee_client_core::tableview::TableFrame>,
    /// The engaged autopilot, if any ("next phase" / "end turn").
    pub autopilot: Option<AutoPilot>,
    /// A private stop for this game only. Never a standing order on the host.
    pub keep_reveal_ready: bool,
    /// Stack entry chosen as the next manual response boundary.
    pub stack_selected: Option<ObjectId>,
    /// A requested boundary must also suppress the client's phase autopilot.
    pub stack_stop_requested: bool,
    /// The standing orders the engine has been sent this game: the ones for
    /// cards in [`Duel::known_cards`], as they stood when last sent.
    ///
    /// Not cleared when a `GameStatic` arrives. The engine keeps a seat's
    /// automation for the whole game, and that payload is re-sent every time
    /// the seat earns a printing, so clearing it re-sent every order each
    /// time a new card came into view, and every one made the engine
    /// re-offer its question (#285).
    pub ability_orders_applied: Vec<automation::AbilityOrder>,
    /// A setting that went out on its own and has no question back yet.
    ///
    /// The host answers a setting with the question still standing, sent
    /// again. An automatic pass made before that copy arrives answers the
    /// copy a second time, and the second pass is taken for whatever
    /// priority comes next, even a main phase with a hard stop on it. So the
    /// standing orders wait for it.
    pub setting_in_flight: Option<SettingInFlight>,
    /// Per-game stops for automatic priority passes, never sent to the host.
    pub priority_stops: automation::stops::Stops,
    /// Every card this game has shown this seat, from each view's own walk
    /// ([`PlayerView::cards`]); it only grows.
    ///
    /// A standing order goes out only for a card in here (#285). The host is
    /// told nothing about the account's other decks, and a join sends the
    /// orders this table can use rather than every one the account holds.
    /// An order about an opponent's card goes out the view that card first
    /// shows up in, which is before its ability can be on the stack.
    pub known_cards: std::collections::BTreeSet<baylee_core::ids::CardIndex>,
    /// Whether the table is open (#256). Until it is, the engine reads
    /// nothing this seat sends, so the outbox is held rather than sent:
    /// the standing ability orders go out the moment there is a view, and
    /// would otherwise be dropped. Set by `HostMessage::Curtain` and never
    /// cleared for the rest of the game.
    pub curtain_up: bool,
    /// Whether this seat has said it has drawn its table since it last
    /// attached; set only after the renderer acknowledges the prepared table.
    pub ready_sent: bool,
    /// Hand bar scroll offset in pixels.
    pub hand_scroll: f32,
    /// The first card each scrolled battlefield row shows
    /// (`table::follow_the_rows`, `hud::scrolls`).
    pub rows: baylee_client_core::rowscroll::RowScroll,
    /// Whether the preview resize handle is being dragged.
    pub resize_drag: bool,
    /// The zone browser's sheet being moved or stretched, and where the
    /// pointer was on the frame before.
    ///
    /// The cursor is recorded at the press rather than the delta being read
    /// from `MouseMotion`, because the two are different units: motion events
    /// are raw device counts and a `Node`'s `left` is logical pixels. The
    /// preview's resize gets away with the raw ones only because it multiplies
    /// them by an arbitrary constant and clamps; a sheet that has to end up
    /// under the pointer cannot.
    pub tray_drag: Option<crate::hud::TrayDrag>,
    /// Where the sheet stood before it was maximised, so the ⤢ corner can put
    /// it back.
    ///
    /// In memory and not in `ClientSettings`, deliberately: what is worth
    /// carrying to the next session is where the player *left* the sheet, and
    /// that is what `zone_browser` already holds. A restore target is a fact
    /// about this click and the one that undoes it.
    pub tray_restore: Option<Placement>,
    /// Where the dialog of the question that waits stands.
    pub tray_stand: hud::tray::Stand,
    /// The taps the client is making on the player's behalf, if any.
    pub mana_run: Option<ManaRun>,
    /// Cards in hand that are not castable yet and would be after tapping.
    ///
    /// Kept beside the board model rather than in it: it is a *client*
    /// judgement, not something the engine said, and the difference is worth
    /// keeping visible at the type level.
    pub reachable: std::collections::HashSet<ObjectId>,
    /// Cards in hand that are not suspendable yet and would be after tapping.
    ///
    /// [`Self::reachable`] for the other thing a hand card can be paid for.
    /// The two are kept apart because a card in both is two deeds and the
    /// click has to ask which, and because the run that spends the mana must
    /// know which list to look in when it finishes.
    pub suspend_reach: std::collections::HashSet<ObjectId>,
    /// Cards whose {2} foretell action this client can fund by tapping sources.
    pub foretell_reach: std::collections::HashSet<ObjectId>,
    /// Permanents whose unpaid ability this client can fund automatically.
    pub ability_reach: std::collections::HashSet<ObjectId>,
    /// Permanents the engine listed at least one activatable ability for.
    ///
    /// The engine's own answer, unlike [`Self::reachable`] — `LegalActions`
    /// names every source whose ability may be activated right now, mana
    /// abilities included. Kept here so the table can draw it and the board
    /// model does not have to recompute it per frame.
    pub activatable: std::collections::HashSet<ObjectId>,
    /// What the answer being built proposed when the board was last built.
    ///
    /// A proposal is part of what the board merges on
    /// (`baylee_client_core::board::Proposal`), so `table::track_proposals`
    /// compares the answer against this every frame and rebuilds when they
    /// part.
    pub proposed: std::collections::HashMap<ObjectId, baylee_client_core::board::Proposal>,
    /// What the spell whose X is being dialled could target at that number
    /// ([`xpreview`]).
    pub x_targets: xpreview::Lit,
    /// The permanent whose abilities the prompt bar is offering.
    ///
    /// Only ever set for one with more than one thing to do: a single
    /// ability activates on the click that found it, because a menu of one is
    /// a menu that only ever wastes a tap.
    pub ability_menu: Option<ObjectId>,
    /// Explicit temporary-action selection; life is never spent by opening it.
    pub granted_menu: baylee_client_core::granted::Draft,
    /// The card whose *ways to be cast* the prompt bar is offering.
    ///
    /// [`ability_menu`](Self::ability_menu)'s sibling, on the same rule: only
    /// ever set for a card with more than one way, because a chooser of one
    /// row only ever costs a press. See [`CastMenu`] for why the client asks
    /// this at all and [`crate::castmodes`] for what it may ask about.
    pub cast_menu: Option<CastMenu>,
    /// What the cast chooser of a "choose one or more" spell has ticked,
    /// and where its cursor stands ([`crate::modesheet`]). Held for one card
    /// and read through [`baylee_client_core::modepick::Ticks::for_card`], so
    /// a chooser about another card starts afresh.
    pub mode_ticks: baylee_client_core::modepick::Ticks,
    /// The way the player picked, and the card they picked it for.
    ///
    /// It outlives the chooser on purpose. Between the press that answers
    /// this client's question and the engine asking its own there is a whole
    /// mana run — several round trips, each one a fresh `Pending` — and the
    /// answer has to survive all of it. It is **not** carried on the
    /// [`ManaRun`]: `advance_mana_run` clears the run on the frame it sends
    /// `CastSpell`, and the `ChooseCastMode` arrives after that, to no run at
    /// all. The other half of the same argument is the free alternative cost,
    /// which has no run in the first place.
    ///
    /// A [`baylee_engine::choice::CastModeKind`] and never an index: the
    /// engine numbers its options by position in a list it rebuilds against
    /// the pool of the moment, and the moment has moved.
    pub cast_answer: Option<(ObjectId, baylee_engine::choice::CastModeKind)>,
    /// The price that way was picked at, for a spell with two ways of one
    /// kind ([`castmodes::way_at_price`]). Read only beside `cast_answer`.
    pub cast_price: Option<baylee_core::mana::ManaCost>,
    /// The answers the player gave on the pay row to the "pay 2 life?"
    /// questions of the deed just sent ([`phyrexian::take_the_chosen_life`]).
    pub life_answers: Option<phyrexian::LifeAnswers>,
    /// The deed whose Phyrexian symbols were settled just before it is sent
    /// ([`phyrexian::settle`]); any other with such symbols is not sent.
    pub settled_deed: Option<(ObjectId, RunEnd)>,
    /// Which entry of that menu the keyboard is on.
    ///
    /// A menu the pointer can answer and the keyboard cannot is not a menu,
    /// it is a trap — and it was one: the chooser used to swallow every key
    /// except cancel. Reset whenever the menu opens, and clamped to the list
    /// as it is rebuilt, because the engine may withdraw an ability while
    /// the menu stands.
    pub ability_pick: usize,
    /// Which page of that menu the sheet is showing.
    ///
    /// Nine rows fit, because a row is sent by the digit drawn on it and
    /// there are nine digits that are not zero
    /// ([`baylee_client_core::abilitysheet`]). A tenth ability is real —
    /// a land under a Chromatic Lantern is granted a mana ability on top of
    /// what it prints — and turns the page rather than taking a key nobody
    /// would guess. Reset with [`Self::ability_pick`] when the sheet opens.
    pub ability_page: usize,
    /// Which tap of that permanent the sheet has stepped *into*.
    ///
    /// The sheet is then a bubble of that tap's colours and nothing else —
    /// the owner's third point, *"wenn man den Effekt auswählt … es wird
    /// wieder der Mana Dialog angezeigt"*. It is set by pressing a mana row
    /// the pips could not stand for, because such a row pours a number this
    /// side cannot count and the only question it has left is which colour.
    ///
    /// Read through [`Self::asking_tap`] and never directly: it is only ever
    /// meaningful about the permanent [`Self::ability_menu`] names, so a
    /// value left behind by a sheet that has closed is inert rather than
    /// something every write site of that field has to remember to clear.
    pub ability_tap: Option<u32>,
    /// The zone browser: every zone a choice can reach that the table
    /// cannot draw.
    ///
    /// Beside the interaction rather than inside it, and holding no
    /// selection of its own: the interaction is the one truth about the
    /// answer being assembled, and two copies of a selection are two things
    /// that can disagree. What lives here is only what the *player* said
    /// about the panel — open, which tab, what is typed.
    pub browser: baylee_client_core::browser::Browser,
    /// What every seat's life total was last time a view arrived, and what
    /// is being drawn about the ones that have changed since.
    ///
    /// Beside the view for the reason the browser is beside the interaction:
    /// it is a reading *of* the view and has no truth of its own. It has to
    /// live somewhere that outlives the seat bar, which is rebuilt by the
    /// very change it is animating — see [`crate::lifeflash`].
    pub life_flash: baylee_client_core::lifeflash::Ledger,
    /// How often the Ring had tempted every seat last time a view arrived,
    /// and the signs of the times since, for the same reason beside the view.
    pub ring_signs: baylee_client_core::ringsign::Ledger,
    /// The map of a dungeon opened to look at, and the markers moving on it.
    pub dungeons: crate::hud::dungeonmap::Dungeons,
    /// What this seat's hand and the table's counters were last time a view
    /// arrived — the ear's half of the same idea.
    ///
    /// A second reader beside [`Self::life_flash`] rather than a field inside
    /// it, because the two answer to different masters: the ledger's numbers
    /// are *drawn*, so it carries a clock and merges hits that arrive
    /// together, and this one is only ever heard, so it carries neither. See
    /// [`baylee_client_core::cue::Tally`] for why a draw of three needs no
    /// merge window at all.
    pub tally: baylee_client_core::cue::Tally,
    /// What this frame has decided is worth hearing.
    ///
    /// Beside the ledger it mostly reads, for the same reason the ledger is
    /// beside the view: it is a reading *of* the game and has no truth of its
    /// own. Filled on the edges — a view arriving, a question arriving, the
    /// engine refusing something — and emptied once per frame by
    /// [`crate::sound::play_the_cues`]. Nothing about audio is in it; see
    /// [`baylee_client_core::cue`].
    pub cues: baylee_client_core::cue::Cues,
    /// How long the awaited seat has left, counted between views.
    ///
    /// Kept here beside [`Duel::cues`] and [`Duel::tally`] because it is the
    /// same kind of thing: a reading of the view that only a *sequence* of
    /// views can produce. `decision_remaining_ms` is relative to the moment
    /// its view was built, so somebody has to hold the number and count, and
    /// the counting is what makes it a second of arc rather than a figure
    /// that changes when the table does.
    pub clock: baylee_client_core::decisionclock::DecisionClock,
    /// Whether Central is charging time in the protected ranked duel.
    pub ranked_clock_running: Option<bool>,
    /// Every seat's decision clock, counted between views: what each
    /// player's plate draws beside it (`PlayerView::clocks`, owner
    /// 08.10.2026). [`Self::clock`] is the awaited seat's and rings; this
    /// one only counts.
    pub seat_clocks: baylee_client_core::decisionclock::SeatClocks,
    /// Every other player whose connection is lost, counted between views:
    /// what the banner over the table draws (`PlayerView::lost`).
    pub lost_seats: baylee_client_core::lostbanner::LostSeats,
    /// Strikes waiting for their visual presentation, read at snapshot edges.
    pub strikes: Vec<baylee_client_core::strike::Strike>,
    /// Confirmed public damage events waiting for a visible impact.
    pub impacts: combatfx::Hits,
    /// This game's log, as far as the host has told it (#262).
    ///
    /// One book per game, and this is where that is kept: `DuelCommand::Open`
    /// replaces the whole `Duel`, so the next game starts with an empty book
    /// rather than one that would read its log as a rewrite of the last
    /// game's. A reconnect keeps it, and the host's retelling from the start
    /// adds only what is missing.
    pub log: baylee_client_core::gamelog::LogBook,
    /// Cards another seat revealed, held up for this seat (`hud::revealed`).
    ///
    /// Read off the log as it arrives ([`baylee_client_core::reveals`]), so
    /// it lives and dies with [`Self::log`]: a new game starts with none, and
    /// a reconnect's telling of the log from its first line stands none up.
    pub reveals: baylee_client_core::reveals::Reveals,
    /// The public history on the plane's plate and the current passage.
    pub planes: baylee_client_core::planeworld::Planes,
    /// Artwork and delivery for the current face-up plane.
    pub glass: planeworld::Glass,
    /// The dice and coins of this game that wait to be thrown on the table,
    /// read off the log as [`Self::reveals`] is. Another source hands its
    /// own to `throws.throw`.
    pub throws: baylee_client_core::dice::Throws,
    /// The first player of this game was not rolled for, as far as the host
    /// can tell: a recorded game says so itself.
    pub starter_given: bool,
    /// Who begins, kept back until the table has rolled for it.
    pub opening: baylee_client_core::dice::opening::Opening,
    /// What came with the first turn while the dice were still in the air,
    /// in the order it came ([`Duel::keep_back`]).
    pub kept_back: Vec<host::HostMessage>,
    /// The game menu's "report a problem" was pressed: `report` opens its
    /// form on the next frame (#309). A flag rather than a call, because the
    /// menu's handler holds only the duel.
    pub report_asked: bool,
    /// The game menu's Settings was pressed: the lobby stands its settings
    /// screen over the table on the next frame (`lobby::table_settings`),
    /// for the reason [`Self::report_asked`] is a flag.
    pub settings_asked: bool,
    /// What has been typed into the creature-type filter.
    ///
    /// It lives here and not on the `Interaction` because the interaction is
    /// rebuilt from scratch on every `HostMessage::Choice`, and a re-sent
    /// snapshot (a print table earned, a seat reattaching) would empty the
    /// box under the player's fingers. It is cleared when an action is sent
    /// and when a choice arrives that is not asking for a type.
    pub subtype_filter: String,
    /// The name chooser's search: the deck builder's box and builder, and
    /// the pool in the client's language the lobby lends it. Cleared with
    /// `subtype_filter`, all but the pool.
    pub naming: choices::NameSearch,
    /// The gateway's table (`GET /pool/facts`), lent by the lobby: what the
    /// zone dialog's and the name chooser's `r:`, `s:` and `f:` read. `None`
    /// offline, and those keys then say they are not available.
    pub pool_facts: Option<std::sync::Arc<baylee_client_core::cardquery::PoolFacts>>,
    /// The ban lists the lobby holds, lent the same way: what `list:` reads.
    pub list_shelf: Option<std::sync::Arc<baylee_client_core::cardquery::ListShelf>>,
    /// Which letter group the creature-type chooser's full list shows while
    /// nothing is typed (`typechooser::GROUPS`). Kept with the filter, and
    /// cleared with it.
    pub subtype_group: usize,
    /// This seat's own decklist, one entry per card, where this client knows
    /// it: from the game it hosts (`DuelHost::own_deck`), else lent by the
    /// lobby. The creature-type chooser's quick list counts it
    /// (`choices::type_lists`), and the zone dialog's chances do.
    pub own_deck: Vec<baylee_core::ids::CardIndex>,
    /// Whether the concede button is waiting for its second press.
    ///
    /// There is no undo in the engine and conceding is the most irreversible
    /// thing in the game, so it is the one menu item that takes two presses.
    /// Any other click, any bound key and any choice arriving from the host
    /// disarm it — an armed button left standing across a turn would be a
    /// worse trap than no confirmation at all.
    pub concede_armed: bool,
    /// Whether *Leave the table* is waiting for its second press, disarmed by
    /// everything that disarms [`Self::concede_armed`].
    pub leave_armed: bool,
    /// The player left a running table from the game menu (report 33): the
    /// lobby tells the gateway on the way back (`POST /lobby/depart`), so
    /// the house takes the chair at once rather than after the reconnect
    /// window.
    pub departing: bool,
    /// Whether the game menu is open.
    ///
    /// The burger at the shelf's right end, and the two ways out plus the
    /// version line behind it — `hud::ledge::menu`. Entirely the client's own
    /// state, like [`Self::ability_menu`], and cleared by `Esc`, by a second
    /// press of the button, by a press outside the panel and by either entry
    /// answering.
    ///
    /// It does **not** close when a new question arrives, which is the one
    /// place it parts company with the ability chooser. That chooser belongs
    /// to a choice and is meaningless once the choice has gone; this panel
    /// belongs to the *player*, the same way the zone browser does — it holds
    /// what this client is and the two ways out of the game, neither of which
    /// the engine's next question has anything to say about. A menu taken
    /// away because the opponent passed priority is a menu a player cannot
    /// read.
    pub game_menu: bool,
    /// Whether a phone's sheet of the turn's steps is open.
    pub steps_open: bool,
    /// Independent run items, public opponent equipment and private owned potions.
    pub tower_inventory: bool,
    /// Whether the game log's panel is open (#262).
    ///
    /// The player's, like [`Self::game_menu`]: no question opens or closes
    /// it, and it stays up while the game goes on under it, because a log is
    /// read beside the table and not instead of it.
    pub log_open: bool,
    /// A door to the log's panel pressed this frame, for the chat (the
    /// beta.8 chat window design §4): with a social session the panel is the
    /// chat window and the log one of its tabs, so the chat decides what a
    /// door does. `crate::social::window` takes it.
    pub chat_door: Option<ChatDoor>,
    /// Whether the panel is the chat window this frame (a social session):
    /// `Esc` then never closes it (§2.3).
    pub chat_panel: bool,
    /// Whether the AI log's panel is open.
    pub ai_log_open: bool,
    /// Whether an AI seat's mind has said anything this game: the AI log's
    /// door stands in the tray only from then on. Never in a release build,
    /// which has no AI log (`docs/protocol/seats.md` §"An AI seat's
    /// reasoning").
    pub ai_log_heard: bool,
    /// Whether this client only watches the table
    /// (`docs/protocol/watching.md` §"Spectators (protocol 26)"), as
    /// its host says.
    pub watching: bool,
    /// Dismissed the choice to stay after elimination. This is purely local.
    /// The socket still belongs to this seat, not to an external spectator.
    pub stayed_after_loss: bool,
    /// How many watch the table, as the engine last said.
    pub spectators: u32,
    /// A named spectator visit, held only by its viewer.
    pub watching_friend: Option<WatchingFriend>,
    /// What an administrator who follows the game unseen is shown beside the
    /// public table, and nobody else (`administrator`).
    pub administrator: Option<baylee_client_core::administrator::Administrator>,
    /// An admin or a technical interruption ended the table without a game
    /// result: the end screen explains this instead of naming a winner.
    pub closed: Option<host::Closure>,
    /// A spectator asked to stop watching, or a player to leave the table;
    /// `hud::spectators::leave_watching` closes it.
    pub leave_asked: bool,
    /// What an AI seat's mind said and the AI log has not drawn yet:
    /// filled by `poll_host`, drained by `hud::update_ai_log`. A queue on
    /// the duel rather than a Bevy message, so every harness that runs
    /// `poll_host` runs it without registering anything.
    pub ai_said: Vec<baylee_protocol::v1::AiLog>,
    /// The tap that has been made and not sent — see [`Armed`].
    ///
    /// Deliberately *not* cleared when a choice arrives: `pump` hands the
    /// acting seat its question again whenever anybody says anything, an
    /// opponent's priority hold included, and a spell that disarmed itself
    /// because the other player pressed `F6` would be a worse trap than no
    /// confirmation at all. It is cleared on cancel, on firing, on arming
    /// something else, and when the game asks a question that is not this
    /// seat's priority — and it heals itself everywhere it is read, because
    /// every one of those paths re-resolves it first.
    pub armed: Option<Armed>,
    /// The suggestion of the payment being drafted ([`Self::pay_staged`]):
    /// the taps that pay what the pool and the chosen taps leave owing, over
    /// the sources neither chosen nor struck. For an armed deed nobody has
    /// corrected it is exactly the plan the deed was armed with.
    ///
    /// Cached rather than derived at the four places that draw a land,
    /// because it depends on **both** edges — the view carries `owed` and the
    /// pool, the pending carries the mana abilities that could pay it — and
    /// the two arrive in either order. [`Self::refresh_owed_plan`] is called
    /// from both for that reason, and neither one alone is enough; and from
    /// every edit of the draft.
    pub owed_plan: Option<baylee_client_core::manaplan::Plan>,
    /// The plan a cast-first cast was armed with, kept for the payment window
    /// the cast opens (#614): an untouched draft of that window suggests it,
    /// so the lands tapped are the ones the player was shown (the net's pick
    /// where the net chose), not the heuristic's own suggestion. Set when the
    /// window opens, dropped when it closes, and passed over once the player
    /// edits the draft.
    pub carried_plan: Option<baylee_client_core::manaplan::Plan>,
    /// The draft of the payment this client proposes taps for
    /// (`client-core::paystage`): the taps the player chose, in the order
    /// they will be sent, and the sources the player struck. Nothing in it
    /// has reached the engine. An armed deed's draft goes out with the deed
    /// when the player says Pay; a window's goes whole as one
    /// `PlayerAction::PayWindow`. Kept across a refused payment — the engine
    /// hands the same window back, and the player corrects the draft rather
    /// than building it again.
    pub pay_staged: baylee_client_core::paystage::Staging,
    /// The payment [`Self::pay_staged`] is a draft for: another starts with
    /// nothing chosen and nothing struck.
    pub pay_for: Option<PayFor>,
    /// The colours a source chosen by hand may still be tapped for, while
    /// its mana bubble asks: only those the payment still misses
    /// (`Staging::colour_for`). Read only while that permanent's sheet
    /// stands ([`Self::bubble_colours`]); every edit of the draft clears it.
    pub pay_colours: Option<(ObjectId, Vec<baylee_core::mana::ManaColor>)>,
    /// The taps the client suggested for this payment while the player had
    /// not touched its draft: the suggestion as the player saw it, which
    /// the draft itself no longer holds once it is corrected
    /// ([`Self::first_suggestion`]). Carried into the window a cast-first
    /// cast opens, when the player corrected the draft before the cast.
    pub pay_first: Option<(PayFor, Vec<baylee_client_core::manaplan::Step>)>,
    /// What this seat said yes to just before its window opened — a pact's
    /// debt, a tax — so "Don't pay" can say what declining costs. The window
    /// itself is a bare priority and carries none of it.
    pub pay_reason: Option<baylee_engine::choice::YesNoPrompt>,
    /// What this seat could tap the last time it held priority, kept past
    /// it for a cast's X question: that question carries no mana abilities
    /// of its own (only priority does), and the mana it is paid with is made
    /// after it is answered (CR 601.2b, 601.2g). See [`Self::cap_x`].
    ///
    /// Kept with the player that priority was answered for: this seat, or
    /// the player it controls (CR 724.5a), whose lands are not its own.
    pub priority_legal: Option<(PlayerId, baylee_engine::choice::LegalActions)>,
    /// Actions waiting to be sent.
    pub outbox: Vec<PlayerAction>,
    /// How the player paid for things, for the Mana-AI (#574): the stream
    /// the table writes ([`mana_stream`]) and the interface around it sends.
    pub mana_stream: mana_stream::ManaStream,
    /// When the mana stream began counting, on this client's own clock.
    pub mana_clock: Option<web_time::Instant>,
    /// Seat-level settings (`ShareHand`, `ShareHandOnce`, `RequestHand`,
    /// `DeclineHand`) waiting to be sent over `SeatSettingMsg`.
    pub seat_settings_outbox: Vec<baylee_view::SeatSetting>,
    /// The last thing that went wrong, shown in the prompt bar.
    ///
    /// A [`Refusal`] and not a `String`, because two different authorities
    /// write here: this client, whose sentences are its own and are
    /// translated, and the engine process, whose sentence is a fact about
    /// the game and arrives as prose. A `String` could hold only the second
    /// and so made the first English — #121. `Refusal`'s own doc has the
    /// argument and names `link_note` four fields down as the precedent.
    pub last_error: Option<Refusal>,
    /// What the connection to the table is doing, when that is worth saying.
    ///
    /// A phrase rather than a rendered string so the decision stays in
    /// [`keep_the_table_connected`], where a test can read it, and the words
    /// stay in the overlay, which is the only thing that knows the language.
    /// Deliberately not `last_error`: that clears in [`Duel::submit`], a call
    /// a disconnected player cannot make, so the notice would have outlived
    /// the disconnection it described.
    pub link_note: Option<LinkNote>,
    /// Where the replay this table plays stands (`docs/client/replay.md`
    /// §"Replays"), as its host last said; `None` at a live table. Written
    /// by `poll_host` only when it differs: the transport bar reads it.
    pub replay: Option<replay::ReplayStatus>,
}

pub mod duel;
pub mod early;

pub mod duel_plugin;

/// Which door to the log's panel was pressed ([`Duel::chat_door`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChatDoor {
    /// The log's scroll, its cross, or `L`.
    Log,
    /// The chat's bubble.
    Chat,
}
pub use duel_plugin::*;

/// Opens and closes the duel on request.
fn handle_commands(
    mut commands: MessageReader<DuelCommand>,
    mut formats: MessageReader<OpeningFormat>,
    phase: Res<State<DuelPhase>>,
    mut next: ResMut<NextState<DuelPhase>>,
    mut duel: ResMut<Duel>,
) {
    let format = formats.read().last().and_then(|f| f.0);
    for command in commands.read() {
        match command {
            DuelCommand::Open if *phase.get() == DuelPhase::Closed => {
                *duel = Duel::default();
                duel.mana_format = format;
                next.set(DuelPhase::Opening);
            }
            DuelCommand::Close => next.set(DuelPhase::Closed),
            DuelCommand::Open => {}
        }
    }
}

/// An admin or a technical interruption ended the table: nobody
/// won or lost, and the end screen says why ([`Duel::closed`]). The game is
/// over as any other is, so its question becomes `GameOver` with no winner.
/// Whether it ended now; a game already over stays as it ended.
fn close_without_result(duel: &mut Duel, reason: host::Closure) -> bool {
    if duel.ending().is_some() {
        return false;
    }
    duel.closed = Some(reason);
    duel.receive_choice(Pending::GameOver(baylee_engine::win::GameResult {
        winner: None,
        reason: baylee_engine::win::EndReason::Draw,
    }));
    true
}

fn interrupt_local(duel: &mut Duel, journey: Option<&mut crate::journey::Journey>) -> bool {
    if let Some(journey) = journey.filter(|journey| journey.active()) {
        journey.fail_local(baylee_client_core::i18n::Phrase::LocalGameInterrupted);
    }
    close_without_result(duel, host::Closure::Interrupted)
}

fn receive_static(
    duel: &mut Duel,
    host: &dyn DuelHost,
    textures: &mut textures::CardTextures,
    mut statics: baylee_view::GameStatic,
) {
    #[cfg(feature = "dev-control")]
    duel.past.lay_over_roster(&mut statics);
    let seed = statics.surface_seed();
    if seed != 0 {
        duel.table_pattern = feltmat::TablePattern::from_seed(seed);
    }
    if let Some(administrator) = &duel.administrator {
        administrator.lend_prints(&mut statics);
    }
    duel.participant_names.refresh(&statics);
    // A game this client hosts or plays back from its record says itself
    // whether its first player was drawn.
    if duel.statics.as_ref().map(|held| &held.game_id) != Some(&statics.game_id) {
        duel.starter_given = host
            .local_record()
            .and_then(replay::local::preset)
            .is_some_and(|preset| preset.house_rules.starting_player.is_some());
    }
    duel.statics = Some(statics);
    duel.remember_the_question(host);
    // The seat's own decklist, where this host knows it.
    if duel.own_deck.is_empty() {
        duel.own_deck = host.own_deck();
    }
    // Every attach opens with this payload. One before the
    // curtain is up is a seat the engine may not have heard
    // from, so it is told again once the view is built.
    if !duel.curtain_up {
        duel.ready_sent = false;
    }
    // A print table arriving is the one event that can turn an
    // unresolvable printing into a resolvable one: this payload is
    // re-sent, before the view that needs it, whenever the seat
    // earns an entry it did not have. Without this the first ask
    // decided the answer for the whole game, and a permanent whose
    // entry arrived a frame late never drew its art again.
    textures.forget_unresolved();
}

fn collect_projection(
    host: &mut dyn DuelHost,
    duel: &mut ResMut<Duel>,
) -> (Vec<HostMessage>, bool) {
    let watching = host.watching();
    if let Some(friend) = host.watching_friend()
        && duel.watching_friend.as_ref() != Some(friend)
    {
        duel.watching_friend = Some(friend.clone());
    }
    if duel.watching != watching {
        duel.watching = watching;
    }
    let last_position = host.ranked_cursor();
    let messages = host.poll();
    let new_view = messages
        .iter()
        .any(|message| matches!(message, HostMessage::View(..)));
    if last_position != host.ranked_cursor() {
        duel.drop_the_outbox();
    }
    (messages, new_view)
}

/// Drains the host and keeps the client's state current.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
fn poll_host(
    settings: Option<Res<crate::settings::ClientSettings>>,
    host: Option<ResMut<InstalledHost>>,
    mut duel: ResMut<Duel>,
    mut textures: ResMut<textures::CardTextures>,
    phase: Res<State<DuelPhase>>,
    mut next: ResMut<NextState<DuelPhase>>,
    mut reports: MessageWriter<DuelReport>,
    mut journey: Option<ResMut<crate::journey::Journey>>,
    time: Option<Res<Time<Real>>>,
    mut placing: Option<ResMut<table::Placing>>,
    mut sent: MessageWriter<Sent>,
    mut bursts: Option<ResMut<elimination::Bursts>>,
    chance: dice::Chance,
) {
    let Some(mut host) = host else {
        return;
    };
    if *phase.get() == DuelPhase::Closed {
        return;
    }
    // The first turn waits for the dice that say whose it is.
    if duel.opening.keeps() && !duel.kept_back.is_empty() {
        return;
    }
    #[cfg(feature = "dev-control")]
    if duel.hold_house_turn
        && duel.interaction.is_none()
        && duel
            .view
            .as_ref()
            .is_some_and(|view| view.active != view.seat && view.awaiting != Some(view.seat))
    {
        return;
    }
    let host = &mut host.bypass_change_detection().0;
    let mut jumped = false;
    let (mut messages, new_view) = if duel.kept_back.is_empty() {
        collect_projection(&mut **host, &mut duel)
    } else {
        (std::mem::take(&mut duel.kept_back), true)
    };
    // A replay goes at its own pace, which a wait would put out of step.
    if duel.opening.keeps() && !messages.is_empty() && host.replay().is_none() {
        messages = duel.keep_back(messages);
    }
    for message in messages {
        match message {
            HostMessage::Jump => {
                if let Some(bursts) = bursts.as_deref_mut() {
                    *bursts = elimination::Bursts::default();
                }
                jumped = jump(&mut duel, &phase, &mut next, &mut placing);
            }
            HostMessage::Spectators(count) => {
                if duel.spectators != count {
                    duel.spectators = count;
                }
            }
            HostMessage::Static(statics) => {
                if let Some(journey) = journey.as_mut() {
                    journey.changed_scene();
                }
                receive_static(&mut duel, &**host, &mut textures, *statics);
            }
            HostMessage::View(view, log) => {
                // The lines first, and read against their own frame's view.
                // A frame that only carries the next part of the log repeats
                // the view the client already holds, and its lines are no
                // less new for that.
                //
                // The same door hears which of them are another seat's
                // reveals, read against the same frame: a reveal is news only
                // on a live socket, never in a telling from the first line.
                if let Some(tail) = &log {
                    let duel = &mut *duel;
                    duel.hear_who_answered(tail, view.seat);
                    duel.reveals.watching = duel.watching;
                    if let Some(settings) = &settings {
                        duel.reveals.preferences = settings.reveals;
                    }
                    let team = duel
                        .told_statics()
                        .and_then(|s| s.seats.iter().find(|p| p.player == view.seat)?.team);
                    duel.reveals.teammates = duel
                        .told_statics()
                        .into_iter()
                        .flat_map(|s| &s.seats)
                        .filter(|s| team.is_some() && s.team == team && s.player != view.seat)
                        .map(|s| s.player)
                        .collect();
                    let before = duel.log.rewrites();
                    let added = duel.reveals.take(&mut duel.log, tail, &view);
                    let replaced = before != duel.log.rewrites();
                    let entries = duel.log.entries();
                    let start = if replaced {
                        duel.planes = default();
                        0
                    } else {
                        entries.len() - added
                    };
                    let new = &entries[entries.len() - added..];
                    let live = duel.throws.heard(tail, &view, new);
                    duel.planes.hear(
                        &entries[start..],
                        live && !jumped && !replaced && duel.view.is_some(),
                    );
                    duel.cues.note_plays(tail, added, view.seq);
                    duel.impacts.note(tail, added, duel.view.as_ref(), &view);
                } else {
                    duel.reveals.observe(&view);
                }
                if let Some(journey) = journey.as_mut() {
                    journey.changed_scene();
                }
                sent.write(Sent::Accepted);
                #[cfg(feature = "dev-control")]
                let view = {
                    let mut view = view;
                    duel.past.lay_over_view(&mut view);
                    view
                };
                let mut view = view;
                let rolls = chance.rolls_for(&duel);
                duel.hide_who_begins(&mut view, log.as_ref(), rolls);
                duel.receive_view(*view);
                rebuild_board(&mut duel);
                if journey.is_none() && *phase.get() == DuelPhase::Opening {
                    next.set(DuelPhase::Playing);
                }
                if journey.is_none() && !duel.curtain_up && !duel.ready_sent {
                    host.ready();
                    duel.ready_sent = true;
                }
            }
            HostMessage::Curtain => duel.curtain_up = true,
            // The record lines this seat's actions became (#574): what the
            // mana stream joins the game's record on.
            // Only a networked table: a game this client hosts itself has no
            // gateway to keep its stream.
            HostMessage::Applied(applied) if !matches!(host.link(), LinkState::Local) => {
                let now = duel.mana_now();
                let applied: Vec<(u64, baylee_protocol::mana::By)> =
                    applied.iter().map(|a| (a.n, a.by)).collect();
                duel.mana_stream.told(&applied, now);
            }
            HostMessage::Applied(_) => {}
            // An admin ended the game: nobody won or lost, and the end
            // screen says why. The game is over as any other is, so the
            // way out is the end screen's.
            HostMessage::Closed(reason) => {
                if close_without_result(&mut duel, host::Closure::Admin(reason)) {
                    next.set(DuelPhase::Finished);
                    reports.write(DuelReport::Finished);
                }
            }
            HostMessage::Interrupted => {
                if interrupt_local(&mut duel, journey.as_deref_mut()) {
                    next.set(DuelPhase::Finished);
                    reports.write(DuelReport::Finished);
                }
            }
            // Debug builds only (`docs/protocol/seats.md` §"An AI seat's
            // reasoning"): a release engine sends none, and one that came
            // anyway is not queued, so a release client's door never stands.
            HostMessage::AiLog(ai_log) => {
                if cfg!(debug_assertions) {
                    duel.ai_log_heard = true;
                    duel.ai_said.push(ai_log);
                }
            }

            HostMessage::Preparing {
                ready,
                total,
                starts_in,
            } => {
                if let Some(journey) = journey.as_mut() {
                    journey.synchronize(
                        ready,
                        total,
                        starts_in,
                        time.as_ref().map_or(0.0, |t| t.elapsed_secs_f64()),
                    );
                }
            }
            HostMessage::Choice(pending, note) => {
                sent.write(Sent::Accepted);
                if matches!(*pending, Pending::GameOver(_)) {
                    next.set(DuelPhase::Finished);
                    reports.write(DuelReport::Finished);
                }
                duel.receive_question(*pending, note);
            }
            HostMessage::Failed(reason) => {
                sent.write(Sent::Refused);
                // The action last sent was refused: the mana stream hears it.
                if duel.mana_stream.writes() {
                    let now = duel.mana_now();
                    duel.mana_stream.refused(now);
                }
                // Gated the way the prompt bar's refusal line is: a game that
                // has ended keeps none of the things that answer a question,
                // and a refusal chiming over the end screen would be the
                // client objecting to something nobody can still do.
                if duel.ending().is_none() {
                    duel.cues.note_refusal();
                }
                if *phase.get() == DuelPhase::Opening
                    && let Some(journey) = journey.as_mut()
                {
                    journey.fail(reason.clone());
                }
                duel.take_back_the_answer();
                duel.recall.refused();
                duel.searches.refused();
                duel.last_error = Some(Refusal::Verbatim(reason.clone()));
                reports.write(DuelReport::Failed(reason));
            }
        }
    }
    if let Some(told) = host.take_hidden_cards() {
        let now = time.as_ref().map_or(0.0, |t| t.elapsed_secs_f64());
        if duel.hear_hidden(told, now) {
            textures.forget_unresolved();
        }
    }
    // They would say whose clock has begun to run.
    if duel.kept_back.is_empty()
        && let Some(clocks) = host.take_ranked_clocks(new_view)
    {
        duel.sync_ranked_clocks(host.seat(), &clocks);
    }
    follow_the_replay(&mut duel, host.replay(), jumped);
}

/// A replay moved other than one step on (`HostMessage::Jump`): the next
/// frames are another moment, told from the log's first line
/// (`docs/client/replay.md` §"Replays"). The duel forgets what the frames
/// told it, a finished table plays again, and the next board is placed, not
/// glided.
fn jump(
    duel: &mut Duel,
    phase: &State<DuelPhase>,
    next: &mut NextState<DuelPhase>,
    placing: &mut Option<ResMut<table::Placing>>,
) -> bool {
    duel.rewind();
    if *phase.get() == DuelPhase::Finished {
        next.set(DuelPhase::Playing);
    }
    if let Some(placing) = placing.as_mut() {
        placing.arm();
    }
    true
}

/// A replay's place, for the transport bar, written only when it moved; and
/// no cue across a jump, or at 4× and 8×, where they would run into each
/// other (§7.3).
fn follow_the_replay(duel: &mut ResMut<Duel>, status: Option<&replay::ReplayStatus>, jumped: bool) {
    if duel.replay.as_ref() != status {
        duel.replay = status.cloned();
    }
    let quiet = jumped || status.is_some_and(|s| !s.speed.cues());
    if quiet && !duel.cues.pending().is_empty() {
        duel.cues.take();
    }
}

/// The passes the engine is to make for this seat, for cards this game has
/// shown only (#285). A yes, a no and a target are the client's own to give
/// (`recall`): the engine would answer before anybody has seen the question.
/// A quiet frame allocates only where something is remembered.
fn changed_ability_orders(
    duel: &Duel,
    prefs: &prefs::Prefs,
) -> Option<Vec<automation::AbilityOrder>> {
    let turn = duel.view.as_ref()?.turn;
    let wanted: Vec<automation::AbilityOrder> = duel
        .recall
        .session
        .passes(&prefs.all().recall, turn)
        .into_iter()
        .filter(|ability| duel.known_cards.contains(&ability.card))
        .map(|ability| automation::AbilityOrder {
            pass: true,
            ..automation::AbilityOrder::manual(ability)
        })
        .collect();
    (duel.ability_orders_applied != wanted).then_some(wanted)
}

/// How long [`run_autopilot`] waits for the answer to a setting, in seconds.
/// A setting that changes nothing is answered with nothing, so the wait has
/// to end by itself.
const SETTING_ANSWER_WAIT: f32 = 2.0;

/// A setting on its way to the host ([`Duel::setting_in_flight`]).
#[derive(Clone, Copy, Debug)]
pub struct SettingInFlight {
    /// The view it was sent under; the answer's view is later.
    seq: u64,
    /// Seconds of [`SETTING_ANSWER_WAIT`] left.
    left: f32,
}

/// The standing orders of a frame: the shelf's switches first, so a press
/// that turns one off does so for the question that came on this very frame,
/// and then what the orders pass.
fn standing_orders() -> bevy::ecs::schedule::ScheduleConfigs<bevy::ecs::system::ScheduleSystem> {
    (
        hud::press_switches,
        hud::hold_to_skip,
        hud::take_the_whole_pile,
        run_autopilot,
    )
        .chain()
}

/// Whether a setting sent to the host is still on its way, counting the
/// wait down.
fn setting_still_in_flight(duel: &mut ResMut<Duel>, time: Option<&Time<Real>>) -> bool {
    let Some(mut waiting) = duel.setting_in_flight else {
        return false;
    };
    waiting.left -= time.map_or(0.0, Time::delta_secs);
    let still = (waiting.left > 0.0).then_some(waiting);
    // Counting down is nothing anything draws from.
    duel.bypass_change_detection().setting_in_flight = still;
    still.is_some()
}

/// Leave the face in sight before passing on its trigger. Other spells
/// and abilities, manual answers and other seats remain live.
fn reading_plane_trigger(duel: &Duel, dice: Option<&dice::Show>) -> bool {
    if !dice.is_some_and(|show| show.reading_plane(duel)) {
        return false;
    }
    let Some(view) = &duel.view else { return false };
    let Some(baylee_view::StackItem::Ability { source, .. }) =
        view.stack.last().and_then(|o| o.stack_item.as_ref())
    else {
        return false;
    };
    baylee_client_core::planeworld::plane(view).is_some_and(|p| p.id == *source)
        && duel
            .interaction
            .as_ref()
            .is_some_and(|i| matches!(i.pending(), Pending::Priority { .. }))
}

/// Tells the game which standing orders for abilities changed since the last
/// ones it was told.
fn send_changed_ability_orders(duel: &mut ResMut<Duel>, prefs: &prefs::Prefs) {
    let Some(wanted) = changed_ability_orders(duel, prefs) else {
        return;
    };
    let old = std::mem::take(&mut duel.ability_orders_applied);
    for order in &old {
        if !wanted.iter().any(|new| new.ability == order.ability) {
            duel.submit_quietly(automation::AbilityOrder::manual(order.ability).action());
        }
    }
    for order in &wanted {
        if !old.contains(order) {
            duel.submit_quietly(order.action());
        }
    }
    duel.ability_orders_applied = wanted;
}

/// Applies the standing orders and the autopilot: hands control back at
/// the boundary, and never makes a real decision for the player.
fn run_autopilot(
    outside: Option<Res<outside::OuterKeys>>,
    mut duel: ResMut<Duel>,
    dice: Option<Res<dice::Show>>,
    prefs: Res<prefs::Prefs>,
    switches: hud::Resting,
    time: Option<Res<Time<Real>>>,
) {
    if outside.is_some_and(|o| o.profile) || duel.link_note.is_some() || !duel.outbox.is_empty() {
        return;
    }
    send_changed_ability_orders(&mut duel, &prefs);
    if !duel.outbox.is_empty() || setting_still_in_flight(&mut duel, time.as_deref()) {
        return;
    }
    if reading_plane_trigger(&duel, dice.as_deref()) {
        return;
    }
    // Each write below is asked for first: this runs every frame, and a
    // `&mut duel` through the `ResMut` marks the whole duel changed.
    // This also takes precedence over a remembered batch passing between
    // questions. An engine hold has already acted before a window gets here.
    if switches.holds_reveal(&duel) || duel.stack_stop_requested || duel.at_marked_stack_top() {
        if !duel.recall.mays.is_idle() {
            duel.recall.mays = baylee_client_core::recall::mays::MayRun::default();
        }
        return;
    }
    if (duel.combat_auto.is_some() || duel.keep_targets.is_some() || !duel.recall.mays.is_idle())
        && let Some(answer) = requested_batch_answer(&mut duel)
    {
        if !duel.submit_quietly(answer) {
            // The question it was meant for is not this one: the run ends
            // here instead of knocking at the door every frame.
            duel.combat_auto = None;
            duel.keep_targets = None;
            duel.recall.mays = baylee_client_core::recall::mays::MayRun::default();
        }
        return;
    }
    // A plan in flight owns the priority it is spending; passing under it
    // would throw the mana away between the tap and the spell.
    if duel.mana_run.is_some() {
        return;
    }
    let Some((phase, step, turn)) = duel.view.as_ref().map(|v| (v.phase, v.step, v.turn)) else {
        return;
    };
    if let Some(pilot) = duel.autopilot
        && pilot.reached(phase, turn)
    {
        duel.autopilot = None;
    }
    let answer = {
        let Some(view) = duel.view.as_ref() else {
            return;
        };
        // Read from the deciding player's chair: a turn this seat controls
        // (CR 724.5) is played as its own, so `skip_opponent_turns` does not
        // pass the controlled player's whole turn away, and "the other side"
        // is the controlled player's opponents.
        let deciding = baylee_client_core::decision::resource_player(view);
        let active_is_mine = view.is_active(deciding);
        let Some(interaction) = duel.interaction.as_ref() else {
            return;
        };
        if interaction.is_mine()
            && matches!(interaction.pending(), Pending::Priority { .. })
            && duel.priority_stops.holds(view)
        {
            return;
        }
        // A shared priority round must not stop at an ally only when
        // their hand has a response. Explicit passes still apply.
        let mut rules = switches.hold(prefs.auto());
        rules.pass_when_nothing_to_do &= view.archenemy().is_none();
        automation::auto_answer(
            interaction.pending(),
            Situation {
                mine: interaction.is_mine(),
                active_is_mine,
                phase,
                step,
                // Read here rather than in `automation`, because "the other
                // side" is a question about the roster and that module knows
                // only about turns.
                opposing_stack: view.stack.iter().any(|o| {
                    baylee_client_core::decision::opposes(view, o, deciding, |a, b| {
                        hud::same_team(duel.statics.as_ref(), a, b)
                    })
                }),
                // Anything at all, for the shelf's stack switch.
                stack: !view.stack.is_empty(),
                item_stack: view.stack.iter().any(itemart::identity::run_ability),
                // What this client is offering that the engine's list does
                // not name. Without it `pass_when_nothing_to_do` reads an
                // empty `castable` over four untapped Forests as an empty
                // hand and passes the window away.
                offering: !duel.reachable.is_empty()
                    || !duel.suspend_reach.is_empty()
                    || !duel.foretell_reach.is_empty()
                    || !duel.ability_reach.is_empty(),
                owing: view.owed.is_some() && view.awaiting == Some(view.seat),
            },
            prefs.orders(),
            &rules,
            duel.autopilot.as_ref(),
        )
    };
    let action = match answer {
        automation::AutoAnswer::None => return,
        automation::AutoAnswer::Pass => PlayerAction::PassPriority,
        automation::AutoAnswer::DeclareNoAttackers => {
            PlayerAction::DeclareAttackers { attackers: vec![] }
        }
        automation::AutoAnswer::DeclareNoBlockers => {
            PlayerAction::DeclareBlockers { blockers: vec![] }
        }
    };
    duel.submit_quietly(action);
}

/// Continue only the finite batch explicitly approved on the current prompt.
fn requested_batch_answer(duel: &mut Duel) -> Option<PlayerAction> {
    let (view, interaction) = duel.view.as_ref().zip(duel.interaction.as_ref())?;
    if let Some(auto) = duel.combat_auto.as_mut() {
        if !auto.accepts(view, interaction.pending()) {
            duel.combat_auto = None;
        } else if let Some(answer) = auto.answer(view, interaction.pending()) {
            return Some(answer);
        }
    }
    if let Some(keep) = duel.keep_targets.as_mut() {
        // A whole batch of copies is the player's again the moment they
        // choose a target themselves (#25): a copy's question that must
        // change waits for them, and what they choose there is theirs.
        let choosing = keep.is_batch()
            && (interaction.selected().next().is_some()
                || interaction.selected_players().next().is_some());
        if choosing || !keep.accepts(view, interaction.pending()) {
            duel.keep_targets = None;
        } else if let Some(answer) = keep.answer(view, interaction.pending()) {
            return Some(answer);
        }
    }
    duel.recall.mays.answer(view, interaction.pending())
}

pub mod mana_run;
pub mod phyrexian;
pub mod triggersheet;
pub mod zonehelp;
pub use mana_run::{
    Confirmed, ManaRun, advance_mana_run, foretell_mana_for, mana_for, suspend_mana_for,
    take_the_chosen_cast_mode,
};
use mana_run::{answer_the_chosen_cast_mode, run_mana_plan, spell_cost};
use phyrexian::answer_the_chosen_life;
pub use phyrexian::take_the_chosen_life;

/// Whether there is a game on screen that a lost socket would interrupt.
///
/// Not `Finished`: a table whose game has ended closes its socket in the
/// ordinary course of things, and a client that redialled then would spend two
/// minutes trying to rejoin a game it just watched end.
fn duel_is_live(phase: Res<State<DuelPhase>>) -> bool {
    matches!(*phase.get(), DuelPhase::Opening | DuelPhase::Playing)
}

/// Dials the table again when the socket goes away.
///
/// [`NetworkHost`] could always do this — it re-dials and asks for the frames
/// the seat missed — and nothing ever called it, so a dropped connection ended
/// the game with a line in the prompt bar while the table sat there waiting.
/// What was missing is this: someone to decide *when*.
///
/// The schedule itself is [`Retry`], in `baylee-client-core`, so it can be
/// exercised without a gateway to disconnect from. Everything policy-shaped is
/// there; what is here is only the wiring to a host and a frame clock.
fn keep_the_table_connected(
    own: Option<Res<OwnUpdate>>,
    host: Option<ResMut<InstalledHost>>,
    mut duel: ResMut<Duel>,
    mut retry: ResMut<Reconnect>,
    time: Res<Time>,
    mut reports: MessageWriter<DuelReport>,
) {
    let Some(mut host) = host else {
        return;
    };
    // The engine can close its sender in the same update as the last
    // result. A terminal view takes precedence over any transport notice.
    if retry.suspended || duel.ending().is_some() || duel.closed.is_some() {
        return;
    }
    let link = host.0.link();
    if matches!(link, LinkState::Down | LinkState::Connecting)
        && duel.link_note.is_none()
        && duel.ending().is_none()
        && duel.closed.is_none()
    {
        duel.interrupt_answer();
    }
    // The last table settings can bound retries, but the last roster cannot
    // establish whether another seat remains connected during this outage.
    let table = if duel.watching {
        Window::Unknown
    } else {
        Window::of(duel.statics.as_ref())
    };
    match link {
        LinkState::RankedHold(phrase) => show_link(&mut duel, LinkNote::just(phrase)),
        // `Local` is a host with no socket to lose, and the schedule must
        // never start on one: an in-process engine would otherwise be
        // "reconnected" to twelve times and then declared unreachable.
        // Every frame of a live table comes here, so the notes are cleared
        // only where they stand: an assignment through the `ResMut` marks
        // the whole duel changed.
        LinkState::Local | LinkState::Up => {
            if !retry.schedule.is_settled() {
                retry.schedule.settle();
            }
            if retry.told {
                retry.told = false;
            }
            if duel.link_note.is_some() {
                duel.link_note = None;
            }
        }
        // A dial is in flight. Saying the same thing as `Down` is deliberate:
        // the player is told the connection dropped and that something is
        // being done, and which of those two states a given frame is in is
        // not information anyone can act on. Which sentence that is comes
        // from the same place in both arms — see `link_note`.
        LinkState::Connecting => {
            retry.schedule.hold_for(table);
            retry.schedule.refusals(host.0.ticket_refusals());
            retry.schedule.found(!host.0.table_is_gone());
            retry.schedule.stayed_down(time.delta_secs());
            show_link(&mut duel, baylee_client_core::reconnect::link_note());
        }
        // The table said this client speaks another protocol (#271). Only an
        // update on one side changes that, so there is no schedule: the
        // player is told which side is behind, once, and nothing redials.
        LinkState::Refused { table } => {
            show_link(
                &mut duel,
                LinkNote::just(refusal_note(table, own.as_deref())),
            );
            if !retry.told {
                retry.told = true;
                reports.write(DuelReport::Unreachable);
            }
        }
        // The gateway closed the seat and said why: nothing redials, and the
        // bar says what happened and not that the connection is coming back.
        LinkState::Closed(said) => {
            show_link(&mut duel, LinkNote::just(said));
            if !retry.told {
                retry.told = true;
                reports.write(DuelReport::Unreachable);
            }
        }
        LinkState::Down => {
            // The table's window holds the dials on until it has passed; the
            // refusals say, when they run out, whether it was the sign-in.
            retry.schedule.hold_for(table);
            retry.schedule.refusals(host.0.ticket_refusals());
            retry.schedule.found(!host.0.table_is_gone());
            retry.schedule.stayed_down(time.delta_secs());
            if retry.schedule.exhausted() {
                show_link(&mut duel, gave_up(&retry.schedule));
                if !retry.told {
                    retry.told = true;
                    reports.write(DuelReport::Unreachable);
                }
            } else {
                show_link(&mut duel, baylee_client_core::reconnect::link_note());
                if retry.schedule.tick(time.delta_secs()) {
                    // A dial that could not even be started is not a reason
                    // to stop: the schedule has counted the attempt, and the
                    // next one comes round on its own. Only running out of
                    // attempts ends this.
                    drop(host.0.reconnect());
                }
            }
        }
    }
}

/// Avoid invalidating the board on every frame of a connection outage.
fn show_link(duel: &mut ResMut<Duel>, note: LinkNote) {
    if duel.link_note != Some(note) {
        duel.link_note = Some(note);
    }
}

/// What the bar says about a table that refused this client's protocol,
/// which speaks `table` (#271): which side is behind.
///
/// Equal numbers are refused only from a client that did not say which
/// protocol it speaks, which this one always does; they fall in with the
/// newer table, where `own` says how far this client's update is.
fn refusal_note(table: u32, own: Option<&OwnUpdate>) -> Phrase {
    if table < baylee_protocol::PROTOCOL_VERSION {
        Phrase::TableOlder
    } else {
        own.map_or_default(|own| own.0).at_a_table()
    }
}

/// Whether sending `action` answers the question this seat holds, so that
/// the next choice replaces it.
///
/// An automation setting answers nothing: the engine takes it from a seat
/// that is not being asked and leaves the question standing, and a setting
/// that says what already stands is answered with no frame at all
/// (`Session::answer`). Dropping the question for one left the seat with
/// nothing to answer and every key dead until the reconnect window lost the
/// game (#18, 01a24b77: a pass-only priority after a library search, then
/// a hold key). A hold that withholds priority is the exception: the engine
/// passes for the seat at once, and the question it held is gone.
fn answers_the_question(action: &PlayerAction) -> bool {
    match action {
        PlayerAction::SetPriorityHold(hold) => hold.suppresses(),
        other => !other.is_automation_setting(),
    }
}

/// Sends everything the player has queued.
fn flush_outbox(
    host: Option<ResMut<InstalledHost>>,
    mut duel: ResMut<Duel>,
    mut sent: MessageWriter<Sent>,
) {
    let Some(mut host) = host else {
        return;
    };
    if !matches!(host.0.link(), LinkState::Up | LinkState::Local) {
        if !duel.outbox.is_empty() || !duel.seat_settings_outbox.is_empty() {
            let answer = |action: &PlayerAction| matches!(action, PlayerAction::YesNo(_));
            let dropped = duel.outbox.iter().any(answer);
            duel.drop_the_outbox();
            if dropped && let Some(answers) = duel.life_answers.as_mut() {
                answers.not_sent();
            }
        }
        // One that had left before may have arrived or not, so which symbol
        // is asked about next is not known: the rest is the player's.
        if duel
            .life_answers
            .as_ref()
            .is_some_and(phyrexian::LifeAnswers::is_out)
        {
            duel.life_answers = None;
        }
        return;
    }
    if !duel.seat_settings_outbox.is_empty() {
        for setting in std::mem::take(&mut duel.seat_settings_outbox) {
            host.0.seat_setting(setting);
        }
    }
    // Held, not dropped, until the table is open (#256): the engine drops
    // what a seat sends before then.
    if duel.outbox.is_empty() || !duel.curtain_up {
        return;
    }
    let mut answered = false;
    for action in std::mem::take(&mut duel.outbox) {
        answered |= answers_the_question(&action);
        sent.write(Sent::Submitted(action.clone()));
        duel.note_mana_sent(&action);
        host.0.submit(action);
    }
    if !answered {
        duel.setting_in_flight = duel.view.as_ref().map(|view| SettingInFlight {
            seq: view.seq,
            left: SETTING_ANSWER_WAIT,
        });
        return;
    }
    // The answer has been sent; the next choice replaces this one.
    let duel = &mut *duel;
    duel.in_flight = duel.interaction.take();
    // A choice-owned zone browser (e.g. ordering triggers on the stack) must
    // close as soon as its answer is sent, rather than remaining stranded and
    // un-dismissible while an opponent holds priority (report 01a23111).
    if let Some(view) = duel.view.as_ref()
        && duel.browser.for_choice()
        && view.looking_at.is_empty()
    {
        duel.browser.follow(view, None);
    }
}

/// What the answer being built proposes for each permanent it names: the
/// permanents the mana plan on offer would tap, the pairs of a combat
/// declaration, and the objects a choice has picked, the last two winning
/// over a tap because they are the answer itself.
#[must_use]
pub fn proposals(
    duel: &Duel,
) -> std::collections::HashMap<ObjectId, baylee_client_core::board::Proposal> {
    let mut out = std::collections::HashMap::new();
    proposals_into(duel, &mut out);
    out
}

/// Writes [`proposals`] into `out`, reusing its allocation.
pub fn proposals_into<S: std::hash::BuildHasher>(
    duel: &Duel,
    out: &mut std::collections::HashMap<ObjectId, baylee_client_core::board::Proposal, S>,
) {
    use baylee_client_core::board::Proposal;
    out.clear();
    // A struck source is no proposal: it lies with the idle ones of its
    // kind, so striking one of a pile of Forests takes one off the lit part
    // and puts it back on the dark (`Duel::suggest_around_struck`).
    let (plan, staged): (_, &[baylee_client_core::manaplan::Step]) = match duel.lighting() {
        Proposing::Paying { plan, staged, .. } => (plan, staged),
        Proposing::Armed(_) | Proposing::Nothing => (None, &[]),
    };
    let spent = plan
        .into_iter()
        .flat_map(|plan| plan.steps.iter().map(|step| (step.source, Proposal::Spent)))
        .chain(staged.iter().map(|step| (step.source, Proposal::Staged)));
    let answer = duel.interaction.as_ref().into_iter().flat_map(|i| {
        i.assignments()
            .into_iter()
            .map(|(id, focus)| (id, Proposal::Combat(focus)))
            .chain(i.selected().map(|id| (id, Proposal::Picked)))
    });
    out.extend(spent.chain(answer));
}

/// A tear under way ([`Duel::tear`]).
#[derive(Clone, Debug)]
pub struct Tear {
    /// The pieces and the two tables (`layout::transition::Tear`).
    pub plan: baylee_client_core::layout::transition::Tear,
    /// Seconds into it.
    pub t: f32,
    /// The seed of this tear's jagged line (`felt.wesl`'s `tear_line`): each
    /// tear tears differently, and both pieces share it.
    pub seed: f32,
}

impl Tear {
    /// The stage it is in.
    #[must_use]
    pub fn phase(&self) -> baylee_client_core::layout::transition::Phase {
        baylee_client_core::layout::transition::Phase::at(self.t)
    }

    /// The table it ends on.
    #[must_use]
    pub fn to(&self) -> &TableLayout {
        &self.plan.to
    }

    /// Whether `player`'s board is drawn although the table parks it: it is
    /// sinking away on the leaving piece, which is drawn until it is under
    /// the void.
    #[must_use]
    pub fn draws(&self, player: PlayerId) -> bool {
        use baylee_client_core::layout::transition::Piece;
        self.plan.leaving.contains(&player) && self.plan.pose(Piece::Leaving, self.t).shown
    }

    /// How high `player`'s board rides over the table now: its piece's lift.
    #[must_use]
    pub fn lift(&self, player: PlayerId) -> f32 {
        self.plan.lift(player, self.t)
    }
}

/// Give back only a genuinely unused strip: consumables and dungeons
/// need the same reserved place as designated commanders, while rules emblems
/// stand on their own strip centered above the battlefield.
fn reclaim_unused_command_space(layout: &mut TableLayout, view: &PlayerView) {
    for slot in &mut layout.slots {
        if view
            .seats
            .iter()
            .any(|seat| seat.player == slot.player && seat.commanders.is_empty())
            && view
                .command
                .get(slot.player.get() as usize)
                .is_none_or(|objects| objects.iter().all(baylee_client_core::board::is_emblem))
        {
            slot.reclaim_command_strip();
        }
    }
}

/// Rebuilds the render model from the current view.
///
/// `pub` because the three indigo sets it computes — [`Duel::reachable`],
/// [`Duel::suspend_reach`] and [`Duel::foretell_reach`] — are what the click
/// path reads, so an end-to-end test has to build them the way a frame does
/// rather than assign them by hand.
pub fn rebuild_board(duel: &mut Duel) {
    duel.reachable = reachable(duel);
    duel.suspend_reach = suspend_reach(duel);
    duel.foretell_reach = foretell_reach(duel);
    duel.activatable = activatable(duel);
    duel.ability_reach = ability_reach(duel);
    duel.proposed = proposals(duel);
    duel.x_targets = xpreview::Lit::read(duel);

    let Some(view) = duel.view.as_ref() else {
        return;
    };
    // The engine's immediate offers are gold, including both special actions.
    let playable: std::collections::HashSet<ObjectId> = duel
        .interaction
        .as_ref()
        .and_then(Interaction::legal_actions)
        .map_or_default(|legal| {
            legal
                .lands
                .iter()
                .chain(legal.castable.iter())
                .chain(legal.suspendable.iter())
                .chain(legal.foretellable.iter())
                .copied()
                .collect()
        });

    // The client's payable offers stay separate for action dispatch; only
    // their presentation shares the indigo reach highlight.
    let reach: std::collections::HashSet<ObjectId> = duel
        .reachable
        .iter()
        .chain(duel.suspend_reach.iter())
        .chain(duel.foretell_reach.iter())
        .copied()
        .collect();

    let seats = arrangement::roster(duel);
    if duel
        .settled_layout()
        .is_some_and(|old| old.slots.len() != seats.len())
    {
        duel.tear = None;
        duel.visiting = None;
        duel.follow_pending = None;
        duel.inspection.reset();
        duel.free.stop();
    }
    let board = BoardModel::from_view(
        view,
        baylee_client_core::board::Openings {
            playable: &playable,
            reachable: &reach,
            activatable: &duel.activatable,
            proposed: &duel.proposed,
        },
        // Who is answering for each chair. From the roster and not from the
        // view, because that is the payload that knows: a chair the house is
        // holding keeps its player's name, life and hand, and only the roster
        // says nobody is behind them. An empty slice until `GameStatic`
        // arrives, which is the honest answer for a table nobody has been
        // introduced at yet.
        duel.statics
            .as_ref()
            .map_or(&[][..], |statics| &statics.seats),
        // What card a projected name belongs to, so a permanent that has
        // become a copy is drawn as the card it copies rather than as the
        // cardboard underneath it.
        crate::cardart::registry(),
    );
    let mut layout = table::playing_layout(duel, &seats, &board);
    duel.interest_laid = duel.visiting;
    duel.boards.note_laid(boards::across(duel));
    reclaim_unused_command_space(&mut layout, view);
    // The free table: every board carried as the player put it, over the
    // ring just seated, which stays the table the camera frames.
    if duel.arrangement == baylee_client_core::tableview::Arrangement::Free {
        duel.free.seats = seats.len();
        duel.free.lay_over(&mut layout);
    } else {
        duel.free.forget();
    }

    // A tear under way keeps its stages: the table rebuilt is the one it
    // ends on, and what the cards glide to now is the stage it is in.
    if let Some(tear) = duel.tear.as_mut() {
        tear.plan = baylee_client_core::layout::transition::Tear::new(
            tear.plan.from.clone(),
            layout.clone(),
        );
        layout = tear.plan.staged(tear.t);
    }

    duel.board = Some(board);
    if let Some(board) = &mut duel.board {
        if let Some(fan) = duel.permanent_fan.as_mut()
            && !fan.open(board, view, &duel.activatable, crate::cardart::registry())
        {
            duel.permanent_fan = None;
        }
        // The hand row is the chair the table is shown from: the deciding
        // player's unless the player chose another (or auto-follow is off),
        // and only ever one the view carries (CR 724.4).
        let shown = duel.perspective.shown(view);
        if shown != baylee_client_core::decision::resource_player(view) {
            board.show_hand(
                baylee_client_core::decision::hand_of(view, shown),
                &baylee_client_core::board::Openings {
                    playable: &playable,
                    reachable: &reach,
                    activatable: &duel.activatable,
                    proposed: &duel.proposed,
                },
            );
        }
        duel.hand_groups = duel
            .hand_order
            .apply(&mut board.hand, shown_hand(view, duel.perspective));
        board.take_modes(&duel.log);
    }
    arrangement::seat(duel, layout);
}

/// The hand the row is drawn from: the chair the table is shown from
/// (`client-core::perspective`), its own or one this seat controls.
pub fn shown_hand(
    view: &PlayerView,
    perspective: baylee_client_core::perspective::Perspective,
) -> &[baylee_view::HandObject] {
    baylee_client_core::decision::hand_of(view, perspective.shown(view))
}

pub mod xpreview;

pub mod reach;
#[allow(clippy::wildcard_imports)] // what `rebuild_board` and the reach tests read
use reach::*;

#[cfg(test)]
mod reconnect_tests;

#[cfg(test)]
mod rest_tests;

#[cfg(test)]
mod commander_reach_tests;

#[cfg(test)]
pub mod flashback_reach_tests;

#[cfg(test)]
mod owed_tests;

#[cfg(test)]
mod library_owner_tests;

#[cfg(test)]
mod activation_payment_tests;
#[cfg(test)]
mod attached_choice_tests;
#[cfg(test)]
mod auto_pay_tests;
#[cfg(test)]
mod choice_words_tests;
#[cfg(test)]
mod controlled_turn_tests;
#[cfg(test)]
mod granted_emerge_tests;
#[cfg(test)]
mod granted_flash_tests;
#[cfg(test)]
mod mana_ai_tests;
#[cfg(test)]
mod mana_hooks_tests;
#[cfg(test)]
mod modesheet_tests;
#[cfg(test)]
mod paid_as_shown_tests;
#[cfg(test)]
mod reach_scenes_tests;
#[cfg(test)]
mod reachable_tests;
#[cfg(test)]
mod x_cap_tests;

#[cfg(test)]
mod schedule_order_tests;

#[cfg(test)]
mod cue_feed_tests;

#[cfg(test)]
mod curtain_tests;

#[cfg(test)]
mod log_feed_tests;

/// Leaving a table despawns what it drew once each (#321).
#[cfg(test)]
mod teardown_tests;

#[cfg(test)]
mod token_offer_tests;

/// A [`baylee_view::PublicObject`] carrying the registry card of that name.
///
/// [`baylee_client_core::test_support::printed`] takes the index as a plain
/// number, and that is only ever right by luck: an index is assigned over the
/// whole card corpus, of which this pool holds 1365 rows, so the literal that
/// was Command Tower is now a card nobody implemented — and a test that reads
/// what the card *says* finds nothing at all. A test that needs only an
/// identity keeps the numbered helper; this is for the ones that ask the
/// registry a question.
///
/// # Panics
///
/// Panics if no pool card has that name.
#[cfg(any(test, feature = "test-support"))]
pub fn registry_printed(slot: u32, controller: u8, name: &str) -> baylee_view::PublicObject {
    let index = baylee_cards::decks::by_name(name).expect("a card of that name in the pool");
    let mut object = baylee_client_core::test_support::printed(slot, controller, name, 0);
    if let Some(card) = object.card.as_mut() {
        card.index = index;
    }
    // Its card types are its print's, as a view's are until an effect
    // changes them: a label says so where they differ (report 01a27b3afa14).
    if let Some(face) = baylee_cards::by_index(index).and_then(|d| d.faces.first()) {
        object.types = face.types;
    }
    object.rules = object.card.map(baylee_view::RulesFace::from);
    object
}

#[cfg(test)]
mod stack_tests;

/// Whether a question asks this seat to declare attackers or blockers.
fn my_combat_question(interaction: &Interaction) -> bool {
    interaction.is_mine()
        && matches!(
            interaction.pending(),
            Pending::ChooseAttackers { .. } | Pending::ChooseBlockers { .. }
        )
}

/// The attacker a Raging River label is asked about, if that is the question.
fn river_label(interaction: &Interaction) -> Option<ObjectId> {
    match interaction.pending() {
        Pending::ChoosePile { label, .. } => *label,
        _ => None,
    }
}
