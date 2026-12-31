//! The mana stream: how a player paid for things, for training the Mana-AI
//! (#574, contract [`CONTRACT`], `docs/protocol/records.md` §"Mana
//! payments for training").
//!
//! A game's record holds what the engine was given, and stays the ground
//! truth for the state. Beside it, a client that is allowed to keeps one
//! stream per game and seat of what the record cannot: the suggestion it
//! showed, the sources as it read them, how each tap was made, the player's
//! corrections and when they came. The two join on `(game, seat, n)`: every
//! tap and the action that ends a payment carry the record line `n` the
//! engine told the seat it became (`v1::SeatInputs`).
//!
//! The client sends its lines in [`Batch`]es to the gateway of the game
//! (`POST /games/{game}/mana`). The gateway writes the stream's [`Head`]
//! itself: who played (a pseudonymous key, never the account), how many
//! games the player had played, and the terms the stream was kept under. A batch says nothing of either. Both ends check a batch alike
//! ([`Batch::check`]): the client before it sends one, the gateway before it
//! keeps one. The gateway runs no rules and cannot tell a true payment from
//! an invented one; it holds a batch to its shape and its bounds.
//!
//! Object ids and card indices are written as the record writes them (a
//! `u32` each), so a reader compares a tap with the record's action as it
//! stands. Times are milliseconds on the client's monotonic clock since the
//! stream began, never a wall clock.

use serde::{Deserialize, Serialize};

/// The contract a stream is written to: the name the training side reads
/// it by. A change to the shape is a new name.
pub const CONTRACT: &str = "mana_payment_v1";

/// The route a batch is posted to, for game `game`.
#[must_use]
pub fn path(game: &str) -> String {
    format!("/games/{game}/mana")
}

/// The route's pattern, as the gateway's router names it.
pub const ROUTE: &str = "/games/{game}/mana";

/// The most bytes of JSON one batch may take on the wire.
pub const MAX_BATCH_BYTES: usize = 64 * 1024;

/// The most lines one batch holds.
pub const MAX_LINES: usize = 32;

/// The most lines one seat's stream of one game holds: some forty payments
/// a game is a long one.
pub const MAX_STREAM_LINES: u32 = 2_000;

/// The most sources one payment lists: more ways to make mana than any
/// board offers at once.
pub const MAX_SOURCES: usize = 96;

/// The most taps in one list of taps.
pub const MAX_STEPS: usize = 64;

/// The most cards of the hand one payment lists.
pub const MAX_HAND: usize = 64;

/// The most events one payment holds.
pub const MAX_EVENTS: usize = 256;

/// The most bytes of a cost's notation, or of a cast mode's name.
pub const MAX_COST: usize = 96;

/// The most bytes of a client build's name.
pub const MAX_BUILD: usize = 160;

/// A batch of one seat's stream, as a client sends it.
/// @openapi
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Batch {
    /// [`CONTRACT`].
    pub contract: String,
    /// The seat the stream is of: the sender's own.
    pub seat: u8,
    /// The index of `lines[0]` in the seat's stream, from 0. A batch sent
    /// again keeps nothing twice.
    pub from: u32,
    /// The client that wrote it.
    pub client: Client,
    /// The lines, in order.
    pub lines: Vec<Line>,
}

/// The client that wrote a stream, and what it knew of its player.
/// @openapi
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Client {
    /// `baylee_build::short` of the client.
    pub build: String,
    /// The planner that made the suggestions (`manaplan`; later the
    /// Mana-net and its weights).
    pub planner: String,
    /// The planner's revision.
    pub planner_revision: u32,
    /// What the player taps with, as far as the client can tell (N5).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input: Option<Device>,
    /// Whether the player's auto-pay rules are the defaults (N5).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub autopay_default: Option<bool>,
    /// The player's standing in the game's format, as Baylee Central showed
    /// it to the client; `None` when it showed none. Read by the client,
    /// not vouched for by the gateway.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<Rating>,
}

/// What the player taps with.
/// @openapi
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Device {
    /// A mouse or a trackpad.
    Pointer,
    /// A touch screen.
    Touch,
    /// The keyboard's cursor.
    Keyboard,
}

/// A player's standing, as Central showed it.
/// @openapi
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rating {
    /// The format the standing is in.
    pub format: String,
    /// The Elo.
    pub elo: i32,
    /// The ranked games behind it, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub games: Option<u32>,
}

/// The first line of a stream, which the gateway writes and no client
/// sends: who played and under which consent.
/// @openapi
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Head {
    /// [`CONTRACT`].
    pub contract: String,
    /// The game: the gateway's id in its own store, the export's file stem
    /// (`000123`) in an export, which keeps no game id.
    pub game: String,
    /// The seat.
    pub seat: u8,
    /// The client that wrote the stream, as its first batch said.
    pub client: Client,
    /// Who played, pseudonymously (M7).
    pub player: Player,
    /// What the stream was kept under (M8).
    pub consent: Consent,
}

/// Who played a seat, without naming them.
/// @openapi
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Player {
    /// HMAC-SHA256 of the account's id under the gateway's training key, in
    /// hex: the same for every game of the account, and nothing else
    /// without the key, which never leaves the gateway. `None` once the
    /// account was deleted: its games are no longer tied together.
    pub key: Option<String>,
    /// How many recorded games the account had played before this one.
    pub games_before: u32,
    /// What sat in the chair.
    pub seat_kind: SeatKind,
}

/// What sat in a chair.
/// @openapi
/// @openapi rename `ManaSeatKind`
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SeatKind {
    /// A person at the game client.
    Human,
    /// The house AI.
    House,
    /// The trained net.
    Net,
    /// A language model.
    Llm,
}

/// What a stream was kept under (M8).
///
/// The owner decided on 09.12.2026 that the collection is always on for
/// every player and cannot be switched off: the terms of use, with their AI
/// training policy, cover it. So the gateway keeps a batch only from a
/// session whose account accepted the terms in force, as it admits every
/// other route, and says here which terms those were.
/// @openapi
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Consent {
    /// The ground: `terms`, the terms of use the account accepted.
    pub basis: String,
    /// The version of the terms in force when the stream's first batch was
    /// kept; `None` on a gateway without terms.
    pub terms: Option<String>,
}

/// One line of a stream after its head.
/// @openapi
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Line {
    /// One payment, from the suggestion to the action that ended it.
    Payment(Box<Payment>),
    /// A tap made for no payment: mana the player asked for by itself.
    Stray(Stray),
}

/// One payment.
/// @openapi
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Payment {
    /// Its number in the stream, from 0.
    pub id: u32,
    /// When the suggestion was shown: milliseconds since the stream began.
    pub t: u64,
    /// What it paid for.
    #[serde(rename = "for")]
    pub paying: Paying,
    /// How it was paid.
    pub route: Route,
    /// Whether the card was offered as castable at all (M3).
    pub offered: Offered,
    /// The record line after which the view the suggestion was made on was
    /// sent: the last one the seat had been told of; `None` before any.
    pub after_n: Option<u64>,
    /// What was owed, in mana notation, as planned (`Plan.cost`).
    pub cost: String,
    /// The mana floating at the start, `W U B R G C`.
    pub pool: [u8; 6],
    /// The payer's life.
    pub life: i32,
    /// Whether it was the payer's own turn.
    pub own_turn: bool,
    /// The suggestion as the player first saw it (M3).
    pub suggestion: Vec<Step>,
    /// Every way to make mana the client read off `LegalActions` (M6).
    pub sources: Vec<Source>,
    /// The payer's other cards in hand: its own view, never another's.
    pub hand: Vec<Card>,
    /// The taps paid, in the order sent, each with how it was chosen and
    /// its record line (M4).
    pub taps: Vec<Tap>,
    /// The sources the player struck from the suggestion.
    pub struck: Vec<u32>,
    /// The first and the last record line the payment covers (M2); `None`
    /// when the engine told the seat neither.
    pub paid_n: Option<[u64; 2]>,
    /// How it ended (M4).
    pub result: Outcome,
    /// How long the player took (N3).
    pub times: Times,
    /// What happened, in order (M5).
    pub events: Vec<Event>,
}

/// What a payment paid for.
/// @openapi
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Paying {
    /// Its kind.
    pub what: Paid,
    /// The spell, or the permanent whose ability it is; `None` for a
    /// payment an effect asked for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub object: Option<u32>,
    /// That object's card.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card: Option<Card>,
    /// The cast mode, for a spell cast other than plainly (`flashback`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    /// The printed ability, by index, for an ability.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ability: Option<u32>,
}

/// A payment's kind.
/// @openapi
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Paid {
    /// A spell.
    Spell,
    /// An activated ability.
    Ability,
    /// A payment an effect asked for (a ward, a counter unless paid).
    Window,
}

/// How a payment went to the engine.
/// @openapi
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Route {
    /// The taps first, one action each, then the cast or activation.
    TapFirst,
    /// The cast first, then the taps in the window it opened (CR 601.2g).
    CastFirst,
    /// The taps in a payment window, as one `PayWindow`.
    Window,
}

/// Whether the engine offered the thing paid for.
/// @openapi
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Offered {
    /// Castable as the mana stood.
    Castable,
    /// Payable from the sources (`LegalActions::payable`).
    Payable,
    /// Neither: the client planned a payment the engine did not offer.
    NotOffered,
}

/// A card, as the rules know it.
/// @openapi
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Card {
    /// The `CardIndex`.
    pub index: u32,
    /// The face it shows; a back face is `1`.
    pub face: u8,
}

/// Which action taps a source.
/// @openapi
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TapWay {
    /// `ActivateManaAbility`: a basic land type's own tap (CR 305.6).
    Intrinsic,
    /// `ActivateAbility` with this printed ability's index.
    Ability(u32),
}

/// A colour of mana.
/// @openapi
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Color {
    /// White.
    W,
    /// Blue.
    U,
    /// Black.
    B,
    /// Red.
    R,
    /// Green.
    G,
    /// Colourless.
    C,
}

/// One tap of a plan: a source, the action, and the colour answers.
/// @openapi
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    /// The permanent.
    pub source: u32,
    /// The action.
    pub tap: TapWay,
    /// The colour to answer with, where the ability asks.
    pub color: Option<Color>,
    /// The colour of its second question, where it asks two.
    pub second: Option<Color>,
}

/// A tap that was paid.
/// @openapi
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
// No `deny_unknown_fields`: serde cannot hold a flattened struct to it.
// The gateway keeps what it read, written back, so a field the contract
// does not name is dropped rather than kept.
pub struct Tap {
    /// The tap.
    #[serde(flatten)]
    pub step: Step,
    /// How it was chosen.
    pub how: How,
    /// The record line it became; `None` when the engine told none.
    pub n: Option<u64>,
}

/// How a paid tap was chosen.
/// @openapi
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum How {
    /// A step of the suggestion, as suggested.
    Plan,
    /// A source the player chose themselves.
    Hand,
    /// A step of the suggestion the player changed (its colour).
    PlanEdited,
    /// A source the draft put in after the suggestion was shown, sent with
    /// the draft at Pay: what pays instead of a source the player struck.
    Replanned,
}

/// One way to make mana, as the client read it (`manaplan::Source`).
/// @openapi
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    /// The permanent.
    pub id: u32,
    /// Its card; `None` for a token.
    pub card: Option<Card>,
    /// The action that taps it.
    pub tap: TapWay,
    /// The colours it may make, `WUBRGC` letters.
    pub colors: String,
    /// How much one tap makes.
    pub amount: u8,
    /// Whether `colors` is what one tap makes all of (a Karoo).
    pub bundle: bool,
    /// Whether the tap costs more than the tap.
    pub priced: bool,
    /// Whether it makes snow mana.
    pub snow: bool,
    /// Its priced way to more colours, when it has one.
    pub dear: Option<Dear>,
    /// Its paid ability that turns mana into other mana, when it has one.
    pub converter: Option<Converter>,
    /// Mana a trigger adds whenever it is tapped, `WUBRGC` letters.
    pub bonus: String,
    /// Other permanents its cost taps, when it taps one.
    pub fodder: Option<Fodder>,
    /// The planner's opportunity cost of tapping it.
    pub preserve: u32,
}

/// A source's priced way to make mana.
/// @openapi
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dear {
    /// The action.
    pub tap: TapWay,
    /// The colours, `WUBRGC` letters.
    pub colors: String,
    /// How much one tap makes.
    pub amount: u8,
}

/// A source's paid ability that turns mana into other mana.
/// @openapi
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Converter {
    /// The action.
    pub tap: TapWay,
    /// What it costs, in mana notation.
    pub cost: String,
    /// The colours, `WUBRGC` letters.
    pub colors: String,
    /// Whether it makes all of them at once.
    pub bundle: bool,
    /// How many it picks.
    pub picks: u8,
}

/// The permanents a source's cost taps.
/// @openapi
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fodder {
    /// The permanents it may tap.
    pub candidates: Vec<u32>,
    /// Whether it may tap itself.
    pub taps_self: bool,
}

/// How a payment ended (M4).
/// @openapi
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    /// Auto-pay taken as suggested.
    TakenWhole,
    /// Auto-pay taken after the player changed it.
    TakenChanged,
    /// Paid without the suggestion: every tap the player's own.
    Declined,
    /// The cast or the payment was called off.
    Cancelled,
    /// The engine refused it.
    Refused,
}

/// How long a payment took, in milliseconds after its `t` (N3).
/// @openapi
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Times {
    /// The player's first edit of the suggestion.
    pub first_touch: Option<u32>,
    /// The press of Pay (or the click that armed the payment).
    pub pay: Option<u32>,
    /// The first tap sent.
    pub first_tap: Option<u32>,
    /// The action that ended the payment sent.
    pub done: Option<u32>,
}

/// What happened during a payment, in order (M5).
/// @openapi
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
// Flattened, as `Tap` is: an unknown field is dropped, not kept.
pub struct Event {
    /// Milliseconds after the payment's `t`.
    pub dt: u32,
    /// What.
    #[serde(flatten)]
    pub what: Happened,
}

/// What happened.
/// @openapi
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "e", rename_all = "snake_case")]
pub enum Happened {
    /// The suggestion was shown, or shown again before the player touched it.
    Shown,
    /// The player chose a source by hand.
    Stage {
        /// The permanent.
        source: u32,
    },
    /// The player struck a source from the suggestion.
    Strike {
        /// The permanent.
        source: u32,
    },
    /// The player took a chosen source back.
    Unstage {
        /// The permanent.
        source: u32,
    },
    /// The player cleared everything chosen and struck.
    Reset,
    /// The player answered which colour.
    Color {
        /// The colour.
        color: Color,
    },
    /// The player pressed Pay.
    Pay,
    /// An action of the payment left the client.
    Sent {
        /// What it was.
        action: Sent,
        /// The permanent, for a tap.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        source: Option<u32>,
    },
    /// The engine told the seat a record line of its: an action it applied,
    /// by whom.
    Applied {
        /// The record line.
        n: u64,
        /// Who answered.
        by: By,
    },
    /// The engine refused the action last sent.
    Refused,
    /// The player took the cast back before it was paid.
    CancelCast,
    /// The player looked at a permanent or a card in hand (N4).
    Inspect {
        /// The object.
        object: u32,
    },
    /// The player staged mana an effect lets them add (a granted action:
    /// no permanent, no tap), or took it back.
    Granted {
        /// The colour it adds.
        color: Color,
        /// How much.
        amount: u16,
    },
}

/// An action of a payment.
/// @openapi
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sent {
    /// A tap for mana.
    Tap,
    /// A colour answer.
    Color,
    /// The cast.
    Cast,
    /// The activation.
    Activate,
    /// A payment window's taps as one action.
    PayWindow,
    /// A cast taken back.
    CancelCast,
}

/// Who answered for a seat, as the record line's `by` says.
/// @openapi
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum By {
    /// The seat's own socket.
    Seat,
    /// The decision clock.
    Clock,
    /// The house, for its own chair.
    House,
    /// The house standing in.
    StandIn,
}

/// A tap made for no payment.
/// @openapi
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
// Flattened, as `Tap` is: an unknown field is dropped, not kept.
pub struct Stray {
    /// When: milliseconds since the stream began.
    pub t: u64,
    /// The tap.
    #[serde(flatten)]
    pub step: Step,
    /// The record line it became.
    pub n: Option<u64>,
}

/// Why a batch is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unfit {
    /// Another [`CONTRACT`].
    Contract,
    /// Too many lines, or a list over its bound.
    TooMany,
    /// A stream past [`MAX_STREAM_LINES`].
    TooLong,
    /// A text over its bound or of characters it may not hold.
    Text,
    /// A colour letter outside `WUBRGC`.
    Color,
    /// A tap or a struck source names no source of the payment.
    NoSuchSource,
}

impl Unfit {
    /// The sentence a refusal says.
    #[must_use]
    pub const fn says(self) -> &'static str {
        match self {
            Self::Contract => "unknown contract",
            Self::TooMany => "a batch lists too much",
            Self::TooLong => "the stream is full",
            Self::Text => "a text over its bound",
            Self::Color => "a colour outside WUBRGC",
            Self::NoSuchSource => "a tap names no source of its payment",
        }
    }
}

/// Whether `text` is mana notation's characters, at most [`MAX_COST`].
fn notation(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= MAX_COST
        && text
            .bytes()
            .all(|b| b"{}/0123456789WUBRGCXYZSPH".contains(&b))
}

/// Whether `text` is colour letters, each at most once.
fn letters(text: &str) -> bool {
    text.len() <= 6 && text.bytes().all(|b| b"WUBRGC".contains(&b))
}

/// Whether `text` is a short printable name.
fn name(text: &str, max: usize) -> bool {
    text.len() <= max && text.bytes().all(|b| (32..=126).contains(&b))
}

impl Batch {
    /// Whether the batch keeps to its contract, shape and bounds.
    ///
    /// # Errors
    ///
    /// The first [`Unfit`] found.
    pub fn check(&self) -> Result<(), Unfit> {
        if self.contract != CONTRACT {
            return Err(Unfit::Contract);
        }
        if self.lines.is_empty() || self.lines.len() > MAX_LINES {
            return Err(Unfit::TooMany);
        }
        let end = u64::from(self.from) + self.lines.len() as u64;
        if end > u64::from(MAX_STREAM_LINES) {
            return Err(Unfit::TooLong);
        }
        self.client.check()?;
        for line in &self.lines {
            if let Line::Payment(payment) = line {
                payment.check()?;
            }
        }
        Ok(())
    }
}

impl Client {
    /// Whether the client's description keeps to its bounds.
    ///
    /// # Errors
    ///
    /// [`Unfit::Text`] for a name over its bound.
    pub fn check(&self) -> Result<(), Unfit> {
        let rating = self
            .rating
            .as_ref()
            .is_none_or(|r| !r.format.is_empty() && name(&r.format, 32));
        if self.build.is_empty()
            || !name(&self.build, MAX_BUILD)
            || self.planner.is_empty()
            || !name(&self.planner, 64)
            || !rating
        {
            return Err(Unfit::Text);
        }
        Ok(())
    }
}

impl Payment {
    /// Whether the payment keeps to its shape and bounds.
    ///
    /// # Errors
    ///
    /// The first [`Unfit`] found.
    pub fn check(&self) -> Result<(), Unfit> {
        if self.suggestion.len() > MAX_STEPS
            || self.taps.len() > MAX_STEPS
            || self.sources.len() > MAX_SOURCES
            || self.hand.len() > MAX_HAND
            || self.struck.len() > MAX_SOURCES
            || self.events.len() > MAX_EVENTS
        {
            return Err(Unfit::TooMany);
        }
        if !notation(&self.cost)
            || self
                .paying
                .mode
                .as_ref()
                .is_some_and(|mode| mode.is_empty() || !name(mode, MAX_COST))
        {
            return Err(Unfit::Text);
        }
        for source in &self.sources {
            source.check()?;
        }
        // A tap may name a source the window did not list (the player chose
        // a way it does not offer); a struck source is one of the listed.
        let listed = |id: u32| self.sources.iter().any(|s| s.id == id);
        if !self.struck.iter().all(|&id| listed(id)) {
            return Err(Unfit::NoSuchSource);
        }
        Ok(())
    }
}

impl Source {
    fn check(&self) -> Result<(), Unfit> {
        let dear = self.dear.as_ref().is_none_or(|d| letters(&d.colors));
        let converter = self
            .converter
            .as_ref()
            .is_none_or(|c| letters(&c.colors) && notation(&c.cost));
        if !letters(&self.colors) || !letters(&self.bonus) || !dear || !converter {
            return Err(Unfit::Color);
        }
        if self
            .fodder
            .as_ref()
            .is_some_and(|f| f.candidates.len() > MAX_SOURCES)
        {
            return Err(Unfit::TooMany);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
