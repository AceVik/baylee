//! The deck builder: search a pool, fill two zones, know whether it is legal.
//!
//! Like [`crate::lobby`] this is the decisions only — no renderer, no HTTP —
//! so all of it is testable as arithmetic. The shell asks for a
//! [`crate::lobby::LobbyRequest`] and hands the answer back; everything
//! between a keystroke and a saved deck happens here.
//!
//! Two rules shape the design.
//!
//! **The pool is what the engine can play.** It arrives whole from
//! `GET /pool` — a few hundred rows — and every filter runs locally, so search
//! answers at keystroke latency and a player is never offered a card that
//! cannot be put in a deck. [`Coverage`] rides along, because "the engine
//! knows this card" and "the engine plays this card correctly" are different
//! claims and a builder that conflated them would be lying.
//!
//! **The rules here are the gateway's rules.** [`DeckBuilder::problems`]
//! mirrors what `POST /decks` enforces, separated into what would be *refused*
//! and what is merely worth saying. Saving must never surprise: if the button
//! is live, the deck saves.

use crate::i18n::{Lang, Phrase};
use crate::lobby::{FieldKind, LobbyRequest};
use baylee_core::deckrow::{PrintChoice, Row};
use baylee_core::preset::Finish;
use serde::{Deserialize, Serialize};

mod sample;
pub use sample::SampleSimulation;

/// Hard cap on a deck's expanded card count, matching the gateway.
pub const MAX_DECK_CARDS: u32 = baylee_core::decklimits::MAX_CARDS;
/// Hard cap on how many distinct lines a deck may have, matching the gateway.
pub const MAX_DECK_LINES: usize = baylee_core::decklimits::MAX_ROWS;
/// The smallest constructed deck the rules allow. Advice, not a refusal — the
/// gateway saves a shorter one happily, and a half-built deck is a normal
/// thing to keep.
pub const MIN_CONSTRUCTED: u32 = 60;
/// The usual sideboard limit. Advice for the same reason.
pub const MAX_SIDEBOARD: u32 = 15;
/// One chip that is narrowing the pool, as [`DeckBuilder::chips_in_force`]
/// reports it.
///
/// A borrow rather than an owned list, and a *type* rather than a rendered
/// string, because the words belong to the renderer: `buildui::COLORS` and
/// `buildui::KINDS` hold the [`crate::i18n::Phrase`] for each, and the type's
/// own key stays English because it is matched against a printed type line.
/// Naming them here would put half of that table in two places.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Chip<'a> {
    /// The colour identity the list is restricted to, as `WUBRGC` letters.
    ///
    /// One entry for however many letters are lit, because they are one
    /// chip's worth of meaning: the filter is "identity within these", not
    /// "one of these" (`color_match` is the predicate), so
    /// naming them separately would read as three filters where there is one.
    Colors(&'a [char]),
    /// The card type, by its English key.
    Kind(&'a str),
    /// The curve bucket, which is a mana value and **not a land**.
    ///
    /// The one of the four that does not map to a single query term: it is
    /// `mv:3 -t:land`, two terms, which is why the chips stayed chips.
    Cmc(u32),
    /// Only cards a game takes ([`Offer::Playable`]).
    PlayableOnly,
    /// Only cards no game takes yet ([`Offer::Missing`]).
    MissingOnly,
    /// The switch that hides cards already in the main deck (`Zone::Main`).
    HideInDeck,
    /// The switch that hides cards already in the sideboard (`Zone::Side`).
    HideInSideboard,
}

/// Which cards the pool lists, by whether a game takes them.
///
/// Every real card is found unless the player asks for less: a deck is
/// brought here with the cards it has, and what cannot be played yet is
/// marked and not hidden. The playable ones always stand first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Offer {
    /// Only cards a game takes.
    Playable,
    /// All of them, the playable ones first.
    #[default]
    All,
    /// Only the ones no game takes yet.
    Missing,
}

impl Offer {
    /// The three, in the order a control shows them.
    pub const ALL: [Self; 3] = [Self::Playable, Self::All, Self::Missing];

    /// Whether a card belongs in the list.
    #[must_use]
    pub fn admits(self, card: &PoolCard) -> bool {
        match self {
            Self::Playable => card.plays(),
            Self::All => true,
            Self::Missing => !card.plays(),
        }
    }
}

/// Why a card that cannot be played will stay that way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Never {
    /// It is played with the hands: thrown, flicked or stacked.
    Dexterity,
    /// It starts a second game inside the game.
    Subgame,
    /// It was printed for fun, outside the rules.
    Unset,
    /// It was only ever released for online play.
    Digital,
    /// A reason a newer gateway gives.
    #[serde(other)]
    Other,
}

impl Never {
    fn of(word: &str) -> Self {
        match word {
            "dexterity" => Self::Dexterity,
            "subgame" => Self::Subgame,
            "unset" => Self::Unset,
            "digital" => Self::Digital,
            _ => Self::Other,
        }
    }

    /// The reason in plain words.
    #[must_use]
    pub const fn phrase(self) -> Phrase {
        match self {
            Self::Dexterity => Phrase::CardNeverDexterity,
            Self::Subgame => Phrase::CardNeverSubgame,
            Self::Unset => Phrase::CardNeverUnset,
            Self::Digital => Phrase::CardNeverDigital,
            Self::Other => Phrase::CardNeverOther,
        }
    }
}

/// How many of the newest additions [`DeckBuilder::last_added`] keeps.
pub const LAST_ADDED: usize = 3;

/// Mana values the curve distinguishes; the last bucket is "that or more".
pub const CURVE_BUCKETS: usize = 8;

/// How completely the engine implements a card.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Coverage {
    /// Rules-complete and tested.
    Implemented,
    /// Every printed sentence read in full by codegen, but no card test
    /// plays it yet. Playable, and marked apart from `Implemented`.
    Generated,
    /// Read in part, with a gap its author described. No game takes it.
    Partial,
    /// No script at all. A deck may hold it and no game takes it.
    #[default]
    Unimplemented,
}

impl Coverage {
    /// Whether a game takes this card.
    ///
    /// `Generated` is rules-complete and admitted to Ranked
    /// (`docs/play/banlists-and-formats.md`), only untested. `Partial` and
    /// `Unimplemented` cards may be in a deck and are in no game
    /// (`docs/play/deck-format.md` §"Cards nobody can play yet").
    #[must_use]
    pub fn trustworthy(self) -> bool {
        matches!(self, Self::Implemented | Self::Generated)
    }
}

/// One card of the pool, as `GET /pool` sends it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
// Five flags, and clippy would rather have a state machine. They are not
// states: a pool row is a *wire record* of independent printed facts, and
// `commander`, `basic_land`, `has_back_image` and `double_faced` are true
// and false in every combination there is. Folding them into an enum would
// invent a taxonomy the cards do not have — and #115 is what happens when
// two of these are folded into one.
#[allow(clippy::struct_excessive_bools)]
pub struct PoolCard {
    /// Registry index: the rules identity.
    pub index: u32,
    /// Name in the player's language.
    pub name: String,
    /// English name — what a saved deck line is written with.
    pub english_name: String,
    /// Mana cost in `{1}{W}` notation; empty for a land.
    pub mana_cost: String,
    /// Mana value.
    pub cmc: u32,
    /// The card's own colors, as `WUBRG` letters.
    pub colors: String,
    /// Color identity (CR 903.4).
    pub identity: String,
    /// Printed type line, in the player's language.
    pub type_line: String,
    /// Card types as English words, for grouping and filtering.
    pub kinds: Vec<String>,
    /// Power/toughness or loyalty, when the card prints either.
    pub stats: Option<String>,
    /// Rules text, when the gateway has a catalog.
    #[serde(default)]
    pub oracle_text: String,
    /// How completely the engine implements it.
    #[serde(default)]
    pub coverage: Coverage,
    /// Why a partial card is only partly there.
    #[serde(default)]
    pub note: Option<String>,
    /// Why a card no game takes will stay one; `None` while it may still come.
    #[serde(default)]
    pub never: Option<Never>,
    /// Whether it may lead a commander deck.
    #[serde(default)]
    pub commander: bool,
    /// Compatible partner registry indices, validated by the server's shared rules.
    #[serde(default)]
    pub partners: Vec<u32>,
    /// Basic lands are the one card a deck may hold any number of.
    #[serde(default)]
    pub basic_land: bool,
    /// Whether there is a second picture to turn over to in the preview.
    ///
    /// Not the same question as [`Self::double_faced`], and they were one bit
    /// until #115: a meld card is double-faced with no back image, an
    /// Adventure prints two names on one piece of card and has neither.
    #[serde(default)]
    pub has_back_image: bool,
    /// Whether the card is a double-faced card under CR 712.1.
    ///
    /// What the `double-faced` search filter means — a claim about the
    /// printed card, not about what this client can draw.
    #[serde(default)]
    pub double_faced: bool,
    /// The printing the registry names: the art key, and what a row that
    /// picks nothing is served as.
    #[serde(default)]
    pub scryfall_id: String,
    /// Rules identity — what `GET /printings` is keyed on.
    #[serde(default)]
    pub oracle_id: String,
    /// The other names this card goes by in the client's language and in
    /// English: Scryfall's two-face spelling, a printing's own.
    ///
    /// What a search reads beside [`Self::name`] and [`Self::english_name`],
    /// so it holds those two languages and no third: a search answers in the
    /// client's language and English and no other (owner, 4.11.2026).
    #[serde(default)]
    pub alt_names: Vec<String>,
    /// Its names in every other language, which only a pasted deck line is
    /// read against ([`DeckBuilder::slot_of`]) and no search is. Empty when
    /// the gateway has no catalog.
    #[serde(default)]
    pub foreign_names: Vec<String>,
    /// Flavor names a printing of it carries instead of its own (Scryfall's
    /// `flavor_name`: Volcano of Roku's Island is Valakut, the Molten
    /// Pinnacle), which no other card prints and no card is called.
    ///
    /// A way in and never a way the card is shown: a search finds the card
    /// by one, and a pasted deck line naming one resolves to it
    /// ([`DeckBuilder::named`]) after every real name has been asked; the row
    /// is still drawn by [`Self::name`] and [`Self::scryfall_id`]. Empty
    /// when the gateway has no catalog, and offline.
    #[serde(default)]
    pub flavor_names: Vec<String>,
    /// Flavor names it shares with another card, which may be one the pool
    /// lacks: a search offers it, a pasted line naming one resolves to no
    /// card and the import says why.
    #[serde(default)]
    pub shared_flavor_names: Vec<String>,
}

impl PoolCard {
    /// One registry row in the shape the builder reads.
    ///
    /// Two `PoolCard`s exist — the registry's, which is what `GET /pool`
    /// serializes, and the builder's, which is what it deserializes — and offline
    /// there is no JSON in between to make them the same type. This is that
    /// crossing, written once and checked by the compiler, which is the reason
    /// not to reach for a serialize-then-parse round trip.
    #[must_use]
    pub fn from_registry(card: &baylee_cards::pool::PoolCard) -> Self {
        Self {
            index: card.index,
            name: card.name.clone(),
            english_name: card.english_name.clone(),
            mana_cost: card.mana_cost.clone(),
            cmc: card.cmc,
            colors: card.colors.clone(),
            identity: card.identity.clone(),
            type_line: card.type_line.clone(),
            kinds: card.kinds.iter().map(|k| (*k).to_string()).collect(),
            stats: card.stats.clone(),
            // A card with no script carries its own words; the others' words
            // come with the card text, in the player's language.
            oracle_text: card.oracle_text.clone(),
            coverage: match card.coverage {
                "implemented" => Coverage::Implemented,
                "generated" => Coverage::Generated,
                "partial" => Coverage::Partial,
                _ => Coverage::Unimplemented,
            },
            note: card.note.map(str::to_string),
            never: card.never.map(Never::of),
            commander: card.commander,
            partners: card.partners.clone(),
            basic_land: card.basic_land,
            has_back_image: card.has_back_image,
            double_faced: card.double_faced,
            scryfall_id: card.scryfall_id.to_string(),
            oracle_id: card.oracle_id.to_string(),
            alt_names: card.alt_names.clone(),
            foreign_names: card.foreign_names.clone(),
            flavor_names: card.flavor_names.clone(),
            shared_flavor_names: card.shared_flavor_names.clone(),
        }
    }

    /// Whether a game takes the card.
    #[must_use]
    pub fn plays(&self) -> bool {
        self.coverage.trustworthy()
    }

    /// What its red sign says, or `None` for a card a game takes.
    #[must_use]
    pub fn waiting(&self) -> Option<Waiting> {
        if self.plays() {
            return None;
        }
        Some(match self.never {
            Some(why) => Waiting::Never(why),
            None if self.coverage == Coverage::Partial => Waiting::InPart,
            None => Waiting::Yet,
        })
    }

    /// Whether this card belongs to a type, by its English name.
    #[must_use]
    pub fn is(&self, kind: &str) -> bool {
        self.kinds.iter().any(|k| k == kind)
    }

    /// The group a deck list files this card under.
    #[must_use]
    pub fn group(&self) -> Group {
        // Order matters: a Land Creature is a land on the battlefield and a
        // land in a deck list, and an Artifact Creature is a creature.
        for (kind, group) in [
            ("Land", Group::Land),
            ("Creature", Group::Creature),
            ("Planeswalker", Group::Planeswalker),
            ("Instant", Group::Instant),
            ("Sorcery", Group::Sorcery),
            ("Artifact", Group::Artifact),
            ("Enchantment", Group::Enchantment),
            ("Battle", Group::Battle),
        ] {
            if self.is(kind) {
                return group;
            }
        }
        Group::Other
    }

    /// Which curve bucket the card falls in. Lands are not on the curve —
    /// they are what pays for it.
    #[must_use]
    pub fn bucket(&self) -> Option<usize> {
        if self.is("Land") {
            return None;
        }
        Some((self.cmc as usize).min(CURVE_BUCKETS - 1))
    }
}

/// Why no game takes a card: what its red sign says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Waiting {
    /// Nobody has written it yet.
    Yet,
    /// It is written in part; the card's note says what is missing.
    InPart,
    /// It will not come.
    Never(Never),
}

impl Waiting {
    /// The sign's word, short enough for a tile.
    #[must_use]
    pub const fn badge(self) -> Phrase {
        match self {
            Self::Yet | Self::InPart => Phrase::CardNotYet,
            Self::Never(_) => Phrase::CardNever,
        }
    }

    /// What a tooltip says: the word, and under it the reason.
    #[must_use]
    pub fn tip(self, lang: Lang) -> String {
        format!("{}\n{}", self.badge().text(lang), self.phrase().text(lang))
    }

    /// The reason in a sentence, to stand with the word and not repeat it.
    #[must_use]
    pub const fn phrase(self) -> Phrase {
        match self {
            Self::Yet => Phrase::CardNotYetTip,
            Self::InPart => Phrase::CardInPartTip,
            Self::Never(why) => why.phrase(),
        }
    }

    /// That a card in a deck is written first. Nothing of the kind is said of
    /// a card that stays out.
    #[must_use]
    pub const fn soon(self) -> Option<Phrase> {
        match self {
            Self::Yet | Self::InPart => Some(Phrase::CardSoon),
            Self::Never(_) => None,
        }
    }
}

/// What a name a deck row gives reaches in the pool
/// ([`DeckBuilder::named`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Named {
    /// A card called that: in English, in another language, or by
    /// Scryfall's whole `Front // Back` spelling.
    Card(usize),
    /// A card one of whose printings carries that flavor name, which no
    /// other card prints and no card is called. The row is the card's: its
    /// own name, and none of the flavor printing's art.
    Flavor(usize),
    /// A flavor name more than one card prints, which names neither.
    Shared,
    /// Nothing the pool knows.
    Unknown,
}

impl Named {
    /// The pool slot, where the name reaches exactly one card.
    #[must_use]
    pub const fn slot(self) -> Option<usize> {
        match self {
            Self::Card(slot) | Self::Flavor(slot) => Some(slot),
            Self::Shared | Self::Unknown => None,
        }
    }

    /// The printing a row that named its card this way keeps: the one it
    /// gave, or, through a flavor name, that one without the flavor print
    /// ([`without_flavor_printing`]).
    #[must_use]
    pub fn keeps(self, print: PrintChoice) -> PrintChoice {
        match self {
            Self::Flavor(_) => without_flavor_printing(print),
            Self::Card(_) | Self::Shared | Self::Unknown => print,
        }
    }
}

/// A row's printing choice without the printing a flavor name was read off.
///
/// A line that names its card by a flavor name names that card and not the
/// print: the set, number and id it gave are the flavor print's (a
/// Universes Beyond or Secret Lair print), so the row is not carried as
/// that print and takes the pool's own printing unless the player picks
/// another. Its language, finish and choices stay, as wishes about the copy.
/// What this guarantees is only that: a line typed by flavor name does not
/// carry the flavor print. The printing picker still offers every printing
/// the catalog knows, and a line that names the card by its own name with a
/// Universes Beyond set keeps that set.
#[must_use]
pub fn without_flavor_printing(print: PrintChoice) -> PrintChoice {
    PrintChoice {
        set: None,
        collector_number: None,
        scryfall_id: None,
        ..print
    }
}

/// One printing of a card, as `GET /printings` sends it.
///
/// A printing is a piece of cardboard, not a card: two of these with the same
/// `oracle_id` are the same card in the rules and two different things to
/// own. Every field defaults, because a gateway with no catalog answers with
/// one printing that knows only its own id.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Printing {
    /// Printing id — the art key, and the deck row's `scryfall=` form.
    #[serde(default, alias = "id")]
    pub scryfall_id: String,
    /// Rules identity, shared with every other printing of this card.
    #[serde(default)]
    pub oracle_id: String,
    /// Two-letter language code.
    #[serde(default)]
    pub lang: String,
    /// Set code, as a deck row writes it.
    #[serde(default)]
    pub set: String,
    /// Full set name.
    #[serde(default)]
    pub set_name: String,
    /// Collector number within the set.
    #[serde(default)]
    pub collector_number: String,
    /// Rarity.
    #[serde(default)]
    pub rarity: String,
    /// Release date, ISO-8601 — the order the carousel runs in.
    #[serde(default)]
    pub released_at: String,
    /// Illustrator.
    #[serde(default)]
    pub artist: String,
    /// Finishes it was sold in: `nonfoil`, `foil`, `etched`.
    #[serde(default)]
    pub finishes: Vec<String>,
    /// Frame treatments (`showcase`, `extendedart`, …).
    #[serde(default)]
    pub frame_effects: Vec<String>,
    /// Border color, `borderless` included.
    #[serde(default)]
    pub border_color: String,
    /// Front-face name in this printing's language.
    #[serde(default)]
    pub name: String,
    /// Whether it is a promo.
    #[serde(default)]
    pub promo: bool,
    /// Scryfall layout; split/adventure cards do not have a separate back scan.
    #[serde(default)]
    pub layout: String,
}

impl Printing {
    /// Layouts whose second face has its own image.
    #[must_use]
    pub fn has_back_image(&self) -> bool {
        matches!(
            self.layout.as_str(),
            "transform" | "modal_dfc" | "double_faced_token" | "reversible_card" | "art_series"
        )
    }

    /// The finishes this printing was sold in, in the order a picker shows
    /// them, and never empty.
    ///
    /// A printing that names no finish at all was still sold plain — offering
    /// nothing would be a card that cannot be added in any form.
    #[must_use]
    pub fn offered(&self) -> Vec<Finish> {
        let mut out = Vec::new();
        for (tag, finish) in [
            ("nonfoil", Finish::Normal),
            ("foil", Finish::Foil),
            ("etched", Finish::Etched),
        ] {
            if self.finishes.iter().any(|f| f == tag) {
                out.push(finish);
            }
        }
        if out.is_empty() {
            out.push(Finish::Normal);
        }
        out
    }

    /// Whether it was sold in this finish.
    #[must_use]
    pub fn has(&self, finish: Finish) -> bool {
        self.offered().contains(&finish)
    }

    /// What the carousel writes under the art: set, number, and whatever
    /// makes this printing look different from the plain one. `None` for
    /// the registry's own reference printing, which knows nothing but its
    /// id: the picker names that one in the player's words
    /// (`Phrase::ReferencePrinting`), which it once did in English only.
    #[must_use]
    pub fn label(&self) -> Option<String> {
        let mut parts: Vec<String> = Vec::new();
        if !self.set.is_empty() {
            parts.push(self.set.to_uppercase());
        }
        if !self.collector_number.is_empty() {
            parts.push(format!("#{}", self.collector_number));
        }
        for effect in &self.frame_effects {
            parts.push(pretty_effect(effect));
        }
        if self.border_color == "borderless" {
            parts.push("Borderless".to_string());
        }
        if self.promo {
            parts.push("Promo".to_string());
        }
        (!parts.is_empty()).then(|| parts.join(" · "))
    }
}

/// Scryfall's frame-effect tags as words a player would recognise.
fn pretty_effect(effect: &str) -> String {
    match effect {
        "extendedart" => "Extended art".to_string(),
        "showcase" => "Showcase".to_string(),
        "inverted" => "Inverted".to_string(),
        "etched" => "Etched".to_string(),
        "fullart" => "Full art".to_string(),
        // Anything Scryfall adds later still reads as *something*, which is
        // better than a printing that looks identical to the one above it.
        other => {
            let mut chars = other.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        }
    }
}

/// The sections a deck list is drawn in, in the order they are drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Group {
    /// Creatures.
    Creature,
    /// Planeswalkers.
    Planeswalker,
    /// Instants.
    Instant,
    /// Sorceries.
    Sorcery,
    /// Artifacts that are not creatures.
    Artifact,
    /// Enchantments that are not creatures.
    Enchantment,
    /// Battles.
    Battle,
    /// Lands, last, as every deck list prints them.
    Land,
    /// Anything the list above does not name.
    Other,
}

impl Group {
    /// The heading this group is drawn under.
    #[must_use]
    pub fn label(self) -> Phrase {
        match self {
            Self::Creature => Phrase::GroupCreatures,
            Self::Planeswalker => Phrase::GroupPlaneswalkers,
            Self::Instant => Phrase::GroupInstants,
            Self::Sorcery => Phrase::GroupSorceries,
            Self::Artifact => Phrase::GroupArtifacts,
            Self::Enchantment => Phrase::GroupEnchantments,
            Self::Battle => Phrase::GroupBattles,
            Self::Land => Phrase::GroupLands,
            Self::Other => Phrase::GroupOther,
        }
    }
}

/// Which list a card is being put in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Zone {
    /// The deck itself.
    #[default]
    Main,
    /// Cards outside the game a seat may reach.
    Side,
}

/// How the result list is ordered.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sort {
    /// Alphabetical.
    #[default]
    Name,
    /// Cheapest first, then alphabetical.
    Cost,
    /// Grouped by card type, then by cost.
    Type,
    /// Ordered by colour identity (`W U B R G`, multicolour, colourless).
    Color,
    /// Ordered by rarity (`Common` -> `Uncommon` -> `Rare` -> `Mythic`).
    Rarity,
    /// Ordered by creature power / toughness.
    Power,
}

impl Sort {
    /// All sort criteria offered in the pool's sort dropdown.
    pub const ALL: [Self; 6] = [
        Self::Name,
        Self::Cost,
        Self::Type,
        Self::Color,
        Self::Rarity,
        Self::Power,
    ];

    /// The label on the control that cycles the order.
    #[must_use]
    pub fn label(self) -> Phrase {
        match self {
            Self::Name => Phrase::SortName,
            Self::Cost => Phrase::SortCost,
            Self::Type => Phrase::SortType,
            Self::Color => Phrase::FilterKeyColor,
            Self::Rarity => Phrase::FilterKeyRarity,
            Self::Power => Phrase::FilterKeyPower,
        }
    }

    /// `FontAwesome` glyph representing this sort criterion.
    #[must_use]
    pub const fn icon(self) -> char {
        match self {
            Self::Name => '\u{f0dc}',
            Self::Cost => '\u{f0e7}',
            Self::Type => '\u{f5fd}',
            Self::Color => '\u{f53f}',
            Self::Rarity => '\u{f3a5}',
            Self::Power => '\u{f132}',
        }
    }

    /// The next order, so one control can cycle all criteria.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Name => Self::Cost,
            Self::Cost => Self::Type,
            Self::Type => Self::Color,
            Self::Color => Self::Rarity,
            Self::Rarity => Self::Power,
            Self::Power => Self::Name,
        }
    }
}

/// Direction of the pool sort (`Asc`, `Desc`, `Unset`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SortDir {
    /// Ascending order (`A–Z`, `0–9`).
    #[default]
    Asc,
    /// Descending order (`Z–A`, `9–0`).
    Desc,
    /// Default / unset order (alphabetical baseline).
    Unset,
}

impl SortDir {
    /// Cycles `Asc -> Desc -> Unset -> Asc`.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Asc => Self::Desc,
            Self::Desc => Self::Unset,
            Self::Unset => Self::Asc,
        }
    }

    /// `FontAwesome` glyph for the direction icon button.
    #[must_use]
    pub const fn icon(self) -> char {
        match self {
            Self::Asc => '\u{f160}',
            Self::Desc => '\u{f161}',
            Self::Unset => '\u{f0dc}',
        }
    }

    /// Tooltip explaining the current sort direction.
    #[must_use]
    pub fn hint(self, lang: Lang) -> &'static str {
        match self {
            Self::Asc => Phrase::SortDirAscHint,
            Self::Desc => Phrase::SortDirDescHint,
            Self::Unset => Phrase::SortDirUnsetHint,
        }
        .text(lang)
    }
}

/// One row of a deck list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// Where the card sits in the pool.
    pub slot: usize,
    /// How many copies.
    pub count: u16,
    /// The printing its owner chose, if they chose one.
    ///
    /// Two entries with the same slot and different printings are two rows
    /// — that is what a deck list says and what a collection holds. The copy
    /// limit does not follow: it is on the card.
    pub print: PrintChoice,
    /// What the owner wrote about this row, after the deck format's note
    /// fence.
    ///
    /// Carried and not yet editable here. The builder has no field for it,
    /// but a deck whose rows hold notes is reopened, resolved and saved
    /// again through this struct — and a note this side dropped would be a
    /// note the next save deleted, silently, for every row the player did
    /// not touch. The same argument as the printing beside it.
    pub note: Option<String>,
}

/// One row of a loaded deck, waiting for the pool to say which card it is.
///
/// A struct rather than a tuple because it is five things now, and the two
/// that are easiest to swap by accident — the printing and the note — are
/// both optional and both about the same row.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Held {
    count: u16,
    name: String,
    zone: Zone,
    print: PrintChoice,
    note: Option<String>,
}

/// Which door opened the card window (`DESIGN.md` windows-b6 §A.3): the
/// row body, Space or ⋯ › Open card is a reader's door and focuses the
/// primary; the row's picture or ⋯ › Choose printing… is a chooser's door
/// and focuses the printing strip. One window either way.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Door {
    /// The picture, or Choose printing…: focus on the printings.
    #[default]
    Picture,
    /// The row, Space, or Open card: focus on Add to deck.
    Row,
}

/// The card window's state: one card, every printing of it, and the choice.
/// The printing picker and the card sheet were two surfaces; they are one
/// window now, opened through two [`Door`]s.
///
/// The pool shows one row per *card* — a player asking "do I own this" wants
/// one answer, not one per set it appeared in. The picker is where the other
/// question is asked, and it is only ever open for one card at a time.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)] // Independent catalog, finish, and autocomplete states.
pub struct Picker {
    /// The pool slot being picked for.
    slot: usize,
    /// Which door opened the window.
    door: Door,
    /// The deck list the window walks with ← →, when it was opened on a
    /// deck row; `None` walks the pool's results.
    list: Option<Zone>,
    /// Where the card stood in `results` when opened from the pool, so ← →
    /// still steps to the neighbouring pool card after `window_add` hides
    /// this card from `results`.
    pool_pos: Option<usize>,
    /// Existing row to restyle; absent when adding from the catalog.
    replacing: Option<Entry>,
    reference_id: String,
    /// Which list the confirmed pick lands in.
    zone: Zone,
    /// Registry index, so an answer that arrives after the dialog was closed
    /// and reopened on another card is dropped instead of misfiled.
    card: u32,
    /// Every printing the gateway knew, newest set first.
    printings: Vec<Printing>,
    /// Distinct languages, in the order they first appear.
    langs: Vec<String>,
    /// Which language the carousel is limited to; `None` is all of them.
    lang: Option<String>,
    /// Where the carousel is, as an index into [`Picker::visible`].
    at: usize,
    /// The finish the pick will name.
    finish: Finish,
    force_finish: bool,
    circles: Option<baylee_core::color::ColorPair>,
    refresh_selection: Option<(String, Finish, bool)>,
    set: Option<String>,
    set_query: crate::textbuf::TextBuffer,
    set_open: bool,
    set_cursor: usize,
    /// Whether the answer is still in flight.
    loading: bool,
    /// Whether these came from a catalog, or are the one printing this build
    /// records. A picker that did not say so would imply a card was printed
    /// exactly once.
    from_catalog: bool,
    /// The gateway answered with the one printing it knows and the client
    /// is asking Scryfall itself for the rest. The window is usable
    /// meanwhile: it is not [`Picker::loading`], which is "nothing to show".
    widening: bool,
}

impl Picker {
    /// Whether this copy needs its two deck-construction circles.
    #[must_use]
    pub fn needs_circles(&self) -> bool {
        self.card == baylee_core::generated::index::CRYPTIC_SPIRES.get()
    }

    /// The circles currently selected for this physical copy.
    #[must_use]
    pub fn circles(&self) -> Option<baylee_core::color::ColorPair> {
        self.circles
    }

    /// Whether confirmation restyles an existing row instead of adding a copy.
    #[must_use]
    pub fn replacing(&self) -> bool {
        self.replacing.is_some()
    }

    /// The pool slot being picked for.
    #[must_use]
    pub fn slot(&self) -> usize {
        self.slot
    }

    /// Which door opened the window.
    #[must_use]
    pub fn door(&self) -> Door {
        self.door
    }

    /// The deck list ← → walks, or `None` for the pool's results.
    #[must_use]
    pub fn list(&self) -> Option<Zone> {
        self.list
    }

    /// Which list the pick lands in.
    #[must_use]
    pub fn zone(&self) -> Zone {
        self.zone
    }

    /// Whether the printings are still on their way.
    #[must_use]
    pub fn loading(&self) -> bool {
        self.loading
    }

    /// Whether a catalog answered, or this is the build's own printing.
    #[must_use]
    pub fn from_catalog(&self) -> bool {
        self.from_catalog
    }

    /// Whether more printings are being looked for beyond the gateway's one.
    #[must_use]
    pub fn widening(&self) -> bool {
        self.widening
    }

    /// Every language these printings exist in, in first-seen order.
    #[must_use]
    pub fn langs(&self) -> &[String] {
        &self.langs
    }

    /// The language filter, or `None` for all of them.
    #[must_use]
    pub fn lang(&self) -> Option<&str> {
        self.lang.as_deref()
    }

    /// Allow cosmetic finishes even when this printing was not sold in them.
    #[must_use]
    pub fn force_finish(&self) -> bool {
        self.force_finish
    }

    /// Set codes and names in catalog order, including all languages.
    #[must_use]
    pub fn sets(&self) -> Vec<(&str, &str)> {
        let mut sets = Vec::new();
        for p in &self.printings {
            if !p.set.is_empty() && !sets.iter().any(|(code, _)| *code == p.set) {
                sets.push((p.set.as_str(), p.set_name.as_str()));
            }
        }
        sets
    }

    /// Set search includes every language, even when the artwork is filtered.
    #[must_use]
    pub fn matching_sets(&self) -> Vec<usize> {
        let query = self.set_query.text().trim().to_lowercase();
        self.sets()
            .iter()
            .enumerate()
            .filter_map(|(i, (code, _))| {
                self.printings
                    .iter()
                    .any(|p| {
                        p.set == *code
                            && (p.set.to_lowercase().contains(&query)
                                || p.set_name.to_lowercase().contains(&query))
                    })
                    .then_some(i)
            })
            .collect()
    }

    /// Whether the set autocomplete is open.
    #[must_use]
    pub fn set_open(&self) -> bool {
        self.set_open
    }

    /// Highlighted result within the autocomplete.
    #[must_use]
    pub fn set_cursor(&self) -> usize {
        self.set_cursor
    }

    /// Active set filter.
    #[must_use]
    pub fn set(&self) -> Option<&str> {
        self.set.as_deref()
    }

    /// The chosen finish.
    #[must_use]
    pub fn finish(&self) -> Finish {
        self.finish
    }

    /// Where the carousel is.
    #[must_use]
    pub fn at(&self) -> usize {
        self.at
    }

    /// Complete metadata, retained if a refresh fails.
    #[must_use]
    pub fn all_printings(&self) -> &[Printing] {
        &self.printings
    }

    /// The printings the language filter admits, in carousel order.
    #[must_use]
    pub fn visible(&self) -> Vec<&Printing> {
        self.printings
            .iter()
            .filter(|p| self.lang.as_ref().is_none_or(|l| &p.lang == l))
            .filter(|p| self.set.as_ref().is_none_or(|set| &p.set == set))
            .collect()
    }

    /// How many the carousel can move through.
    #[must_use]
    pub fn len(&self) -> usize {
        self.visible().len()
    }

    /// Whether there is nothing to pick. Only true while loading, or when the
    /// language filter admits nothing — which the filter itself prevents.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The printing the carousel is on.
    #[must_use]
    pub fn current(&self) -> Option<&Printing> {
        let visible = self.visible();
        visible.get(self.at).copied()
    }

    /// The finishes the current printing can be had in.
    #[must_use]
    pub fn finishes(&self) -> Vec<Finish> {
        if self.force_finish {
            return vec![
                Finish::Normal,
                Finish::Foil,
                Finish::Etched,
                Finish::Holographic,
                Finish::Glitter,
                Finish::Galaxy,
            ];
        }
        self.current().map_or_default(Printing::offered)
    }

    /// Whether `p` is the printing a row's choice names.
    fn names(print: &PrintChoice, reference_id: &str, p: &Printing) -> bool {
        print.scryfall_id.as_ref().map_or_else(
            || {
                if print.set.is_none() {
                    return p.scryfall_id == reference_id;
                }
                print
                    .set
                    .as_ref()
                    .is_some_and(|set| set.eq_ignore_ascii_case(&p.set))
                    && print
                        .collector_number
                        .as_ref()
                        .is_none_or(|n| *n == p.collector_number)
            },
            |id| *id == p.scryfall_id,
        )
    }

    /// Keeps the row's own printing in the list when it names one the answer
    /// does not hold: a gateway without a catalog knows only the reference
    /// printing, and a window that then showed that one would say the row is
    /// something it is not — and Apply would rewrite it.
    fn keep_own(&mut self) {
        let Some(entry) = &self.replacing else {
            return;
        };
        let print = &entry.print;
        if print.scryfall_id.is_none() && print.set.is_none() {
            return;
        }
        if self
            .printings
            .iter()
            .any(|p| Self::names(print, &self.reference_id, p))
        {
            return;
        }
        let like = self.printings.first();
        let own = Printing {
            scryfall_id: print.scryfall_id.clone().unwrap_or_default(),
            oracle_id: like.map_or_default(|p| p.oracle_id.clone()),
            lang: print.lang.clone().unwrap_or_else(|| "en".to_string()),
            set: print.set.clone().unwrap_or_default(),
            collector_number: print.collector_number.clone().unwrap_or_default(),
            name: like.map_or_default(|p| p.name.clone()),
            layout: like.map_or_default(|p| p.layout.clone()),
            finishes: vec!["nonfoil".to_string()],
            ..Printing::default()
        };
        if !own.lang.is_empty() && !self.langs.contains(&own.lang) {
            self.langs.insert(0, own.lang.clone());
        }
        self.printings.insert(0, own);
    }

    fn select_original(&mut self) {
        self.keep_own();
        let Some(entry) = &self.replacing else {
            return;
        };
        self.at = self
            .visible()
            .iter()
            .position(|p| Self::names(&entry.print, &self.reference_id, p))
            .unwrap_or(0);
        self.finish = entry.print.finish_or_default();
        self.circles = entry.print.choices.circled_colors;
        self.force_finish = self.current().is_some_and(|p| !p.has(self.finish));
        if !self.loading {
            self.settle();
        }
    }

    /// Keeps the carousel and the finish inside what the current filter
    /// admits. Called after anything that changes either.
    fn settle(&mut self) {
        let len = self.len();
        if len == 0 {
            self.at = 0;
            return;
        }
        if self.at >= len {
            self.at = len - 1;
        }
        // A printing sold only plain must not stay marked as a foil pick:
        // the row would name a finish that was never printed.
        if let Some(printing) = self.current()
            && !self.force_finish
            && !printing.has(self.finish)
        {
            self.finish = printing.offered()[0];
        }
    }
}

/// Something worth telling the player about the deck.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    /// Whether the gateway would refuse to save this. Advice is not a refusal:
    /// a deck of 12 cards is a perfectly good thing to keep working on.
    pub blocking: bool,
    /// What to show, written to be read as-is.
    pub message: String,
}

/// What a deck adds up to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    /// Cards in the deck.
    pub main: u32,
    /// Cards in the sideboard.
    pub side: u32,
    /// Lands in the deck.
    pub lands: u32,
    /// Creatures in the deck.
    pub creatures: u32,
    /// Everything else in the deck.
    pub spells: u32,
    /// Cards no game takes, commanders and sideboard included: what stands
    /// between this deck and a table.
    pub waiting: u32,
}

/// A text box in the builder.
///
/// The builder owns its own caret for the same reason [`crate::lobby::Lobby`]
/// owns the sign-in form's: a browser shell has to hand the focused box to a
/// real `<input>`, and it can only do that if "which box" is a decision that
/// was made here rather than in the renderer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BuildField {
    /// Find a card among the deck's own rows.
    DeckSearch,
    /// The search box over the pool.
    #[default]
    Search,
    /// The deck's name.
    Name,
    /// The name of the ban list open in the editor.
    ListName,
    /// The search over the pool in the ban list editor.
    ListSearch,
    /// Printing picker set autocomplete.
    PickerSet,
    /// The assistant's prompt, in its popover over the pool.
    Assist,
    /// The deck's name in the import's review, before the deck is taken.
    ImportName,
    /// The search over the pool in the import's review.
    ImportSearch,
    /// The search for a card to take in another's place.
    ReplaceSearch,
}

impl BuildField {
    /// What a platform should offer for this box. Both are plain names — a
    /// search box is not an address and never a password.
    #[must_use]
    pub fn kind(self) -> FieldKind {
        FieldKind::Name
    }
}

/// The deck builder's whole state.
#[derive(Clone, Debug, Default)]
#[allow(clippy::struct_excessive_bools)] // independent facts: unsaved, naming, rules text, what a save may hold
pub struct DeckBuilder {
    deck_search: crate::textbuf::TextBuffer,
    /// The replacement open over the builder.
    replacing: Option<replace::Replacing>,
    limited: Option<limited::Collection>,
    pool_revision: u64,
    pool: Vec<PoolCard>,
    /// Indices into `pool`, filtered and sorted. Rebuilt whenever a filter
    /// changes rather than on every draw: the shell redraws far more often
    /// than a player types.
    results: Vec<usize>,
    /// Every slot of the pool as it was last sorted, what the filter hides
    /// included: the next sort starts from it.
    order: Vec<usize>,
    /// One folded key per `pool` slot — [`crate::prose::sort_key`] of the
    /// name in the player's language, which is what every order ends in.
    ///
    /// Computed in `set_pool`, the one place `pool` is written, because a
    /// name does not change after it arrives and folding inside the
    /// comparator would fold each name the dozen times a sort reads it.
    keys: Vec<String>,
    /// Which slot holds which registry index, for a problem that names a
    /// card. Written in `set_pool`, beside `keys`.
    slots: std::collections::BTreeMap<u32, usize>,
    search: crate::cardsearch::SearchBox,
    /// [`Self::text`], read as a query.
    ///
    /// Held beside the string rather than parsed where it is used, because
    /// it is used once per pool card per keystroke — 1365 times — and the
    /// string changes once. `DeckBuilder::retext` is the one place the two
    /// are written, so they cannot disagree.
    query: crate::cardquery::Query,
    colors: Vec<char>,
    kind: Option<String>,
    cmc: Option<u32>,
    rarity: Option<baylee_cardtext::Rarity>,
    /// Which cards the list offers, by whether a game takes them.
    offer: Offer,
    /// Whether the deck's lists show only its cards no game takes
    /// ([`Self::only_waiting`]).
    only_waiting: bool,
    /// Whether the gateway a save goes to refuses a deck with cards no game
    /// takes: one from before 0.6.1. Stored as the refusal, so that no gateway
    /// at all, and every new one, is the default.
    refuses_waiting: bool,
    /// Whether cards already in the main deck (`Zone::Main` / commander) are
    /// shown in the pool. Stored **inverted**, because this struct is reached
    /// through `Lobby`, which derives `Default`: [`Self::hide_in_deck`]
    /// defaults to `true` everywhere (`Lobby::default()`, `DeckBuilder::new()`,
    /// `DeckBuilder::forget_pool()`).
    show_in_deck: bool,
    /// Whether cards already in the sideboard (`Zone::Side`) are shown in the
    /// pool. Stored **inverted** so [`Self::hide_in_sideboard`] defaults to
    /// `true` everywhere.
    show_in_sideboard: bool,
    /// The cards blocked on the gateway the pool came from, by registry
    /// index (`GET /cards/blocked`, `docs/protocol/orders.md` §"Blocked
    /// cards"): marked, never hidden or refused here; the gateway refuses
    /// the deck. Empty offline and from a gateway that does not say.
    blocked: std::collections::BTreeMap<u32, crate::lobby::BlockedCard>,
    /// What the gateway the pool came from says about its cards beyond their
    /// text (`GET /pool/facts`, `docs/protocol/catalog.md` §"Pool facts (GET
    /// /pool/facts)"): what the rarity, set and format keys read. `None`
    /// offline and from a gateway with no catalog. An `Arc` because it is
    /// lent to a table.
    pool_facts: Option<std::sync::Arc<crate::cardquery::PoolFacts>>,
    /// Whether the table has been asked for this session. See
    /// [`Self::ask_pool_facts`].
    pool_facts_asked: bool,
    /// A catalog read is in flight for this gateway session.
    pool_facts_pending: bool,
    /// The format the deck is held to, by Scryfall's key; empty until one is
    /// chosen, and [`Self::format`] then reads it off the leaders.
    format: String,
    /// The lists this account may hold a deck to (`GET /banlists`).
    lists: Vec<baylee_cardtext::ListRow>,
    /// Those lists as a search reads them; `None` until a gateway has told
    /// them, which is what `list:` says it cannot be answered by. An `Arc`
    /// because it is lent to a table.
    list_shelf: Option<std::sync::Arc<crate::cardquery::ListShelf>>,
    /// The ban list open in the editor.
    list_editor: Option<crate::banlist::ListEditor>,
    /// The list it is held to, if one was chosen.
    list: Option<legality::ChosenList>,
    /// What the last check found, kept because every row asks it as it is
    /// drawn. Written by [`Self::recheck`] alone.
    report: baylee_cardtext::Report,
    sort: Sort,
    sort_dir: SortDir,
    main: Vec<Entry>,
    side: Vec<Entry>,
    zone: Zone,
    name: crate::textbuf::TextBuffer,
    /// The assistant's prompt over the pool (`crate::assistant`), at most
    /// [`crate::assistant::MAX_PROMPT_CHARS`] characters.
    assist: crate::textbuf::TextBuffer,
    editing: Option<String>,
    /// Rows a loaded deck named that the pool cannot resolve *yet*, because
    /// the pool has not arrived. Held rather than dropped; see
    /// [`DeckBuilder::load`].
    pending: Vec<Held>,
    /// Cards a loaded deck named that the pool does not have. Kept so the
    /// player is told, rather than losing them silently on the next save.
    missing: Vec<String>,
    dirty: bool,
    /// Edits since the last save or load ([`DeckBuilder::changes`]).
    changes: u32,
    /// Whether the last edit was to the name, so a run of letters is one
    /// change.
    naming: bool,
    /// The newest additions, newest first ([`DeckBuilder::last_added`]).
    last_added: Vec<usize>,
    has_text: bool,
    /// The deck's commanders, as slots in the pool.
    ///
    /// Slots rather than names so they survive a language change: the row a
    /// deck stores is the English name, and the pool is what maps between
    /// them. Empty for every deck that is not a commander deck, which is
    /// most of them, and at most two — the partner rule (CR 702.124) is the
    /// only thing that makes it more than one.
    commanders: Vec<usize>,
    /// A loaded deck's commander names, until the pool can resolve them.
    pending_commander: Vec<String>,
    /// A loaded deck's commander that the pool resolves but the rules will
    /// not seat. The mark is not taken; the name is kept so it can be said.
    ///
    /// The builder offers no such mark, so this comes from a deck saved
    /// *before* the card's `CommanderRule` changed, or written by something
    /// else: the gateway stores it and tells (`formats::validate`). Remembered
    /// rather than dropped, because a Commander deck quietly demoted to
    /// Freeform is something the player would otherwise find out about at the
    /// table.
    stale_commander: Option<String>,
    /// The open printing picker, if a card is being picked for.
    picker: Option<Picker>,
    printings_cache: std::collections::BTreeMap<u32, (Vec<Printing>, bool)>,
    focus: BuildField,
    /// Bumped on every placement of the caret, including onto the box it is
    /// already in — a shell that raises a keyboard needs the tap, not the
    /// field. Mirrors [`crate::lobby::Lobby::focus_epoch`].
    focus_epoch: u64,
    /// The open import or export dialog.
    transfer: Option<transfer::Transfer>,
    /// The format the export dialog last showed, so it opens there again.
    export_format: Option<baylee_deckio::FormatId>,
    /// A saved version the export dialog writes instead of the deck in hand
    /// (History's Export…, windows-b6 §C.3).
    export_version: Option<transfer::VersionRows>,
    /// Whether a save may update the deck where it stands
    /// ([`DeckBuilder::saves_in_place`]).
    in_place: bool,
    /// Which opening of a deck this is ([`DeckBuilder::visit`]).
    visit: u64,
}

pub mod advisor;
pub mod board;
mod builder;
pub mod goldfish;
mod leaders;
pub mod legality;
pub mod limited;
pub mod replace;
pub mod saves;
pub mod statistics;
pub mod transfer;
pub mod view;
pub use baylee_cardtext::Rarity;
pub use view::{Draft, Grouping, STAT_GROUPS, Section, SectionKey};

/// Localized display label for a card [`Rarity`].
#[must_use]
pub fn rarity_label(rarity: Rarity, lang: Lang) -> &'static str {
    match rarity {
        Rarity::Common => Phrase::RarityCommon,
        Rarity::Uncommon => Phrase::RarityUncommon,
        Rarity::Rare => Phrase::RarityRare,
        Rarity::Mythic => Phrase::RarityMythic,
        Rarity::Special => Phrase::RaritySpecial,
        Rarity::Bonus => Phrase::RarityBonus,
    }
    .text(lang)
}

#[cfg(test)]
mod compat_tests;
#[cfg(test)]
mod edits_tests;
#[cfg(test)]
mod flavor_tests;
#[cfg(test)]
mod leaders_tests;
#[cfg(test)]
mod legality_tests;
#[cfg(test)]
mod review_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod transfer_tests;

mod types;
pub use types::translated as translated_type_line;
