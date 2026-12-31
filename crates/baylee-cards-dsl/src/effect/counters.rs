//! Counter kinds, and the tokens an effect makes.

use super::{ColorSet, KeywordSet, SubtypeId, SupertypeSet, TypeSet};

/// Counter kinds (objects and players). Lives here so card definitions can
/// reference counters without engine dependencies.
#[derive(
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Debug,
    serde::Serialize,
    serde::Deserialize,
    crate::Parts,
)]
pub enum CounterKind {
    /// A +X/+Y counter (CR 122.1a): it adds X to power and Y to toughness.
    ///
    /// One variant rather than a name per printed pair, because the rule is
    /// one rule and the pairs are open-ended — the reference corpus prints
    /// eleven of them (`P1P1`, `P1P0`, `P2P2`, `P0P1`, `P1P2`, and the
    /// mirrors), and a table of names would go silent on the twelfth.
    /// [`Self::P1P1`] is the const for the one Magic prints everywhere.
    Plus {
        /// X.
        power: u8,
        /// Y.
        toughness: u8,
    },
    /// A −X/−Y counter (CR 122.1a): it subtracts. The mirror of
    /// [`Self::Plus`], and a separate variant rather than one signed pair
    /// because the sign is part of what the counter *is*: CR 122.1a names
    /// exactly these two forms, CR 704.5q annihilates the +1/+1 against the
    /// −1/−1 and nothing else, and a card that counts its −0/−1 counters
    /// must not be answered with +0/−1 ones. Every P/T code the reference
    /// corpus prints is single-signed, which is the same fact measured from
    /// the other side.
    Minus {
        /// X.
        power: u8,
        /// Y.
        toughness: u8,
    },
    /// Loyalty.
    Loyalty,
    /// Defense counters on battles.
    Defense,
    /// Lore (sagas).
    Lore,
    /// Time (suspend, vanishing).
    Time,
    /// Charge.
    Charge,
    /// Poison (players).
    Poison,
    /// Energy (players).
    Energy,
    /// Rad (players).
    Rad,
    /// Lifelink counter (grants lifelink, CR 122.1b).
    Lifelink,
    /// Deathtouch counter (grants deathtouch, CR 122.1b).
    Deathtouch,
    /// Level counters (leveler cards and the level up keyword).
    Level,
    /// Flying keyword counter (CR 122.1b).
    Flying,
    /// Shadow keyword counter (CR 122.1b).
    Shadow,
    /// Indestructible keyword counter (CR 122.1b).
    Indestructible,
    /// A hone counter gives an equipped creature +1/+0 (CR 122.1j).
    Hone,
    /// Replaces an untap attempt by removing one counter (CR 122.1d).
    Stun,
    /// Intrinsic destruction replacement and damage prevention (CR 122.1c).
    Shield,
    /// Exile instead of a battlefield-to-graveyard move (CR 122.1h).
    Finality,
    /// Card-specific counters.
    Custom(u16),
    /// Bore counters (Brass's Tunnel-Grinder).
    Bore,
    /// First strike keyword counter (CR 122.1b).
    FirstStrike,
    /// Double strike keyword counter (CR 122.1b).
    DoubleStrike,
    /// Haste keyword counter (CR 122.1b).
    Haste,
    /// Hexproof keyword counter (CR 122.1b).
    Hexproof,
    /// Menace keyword counter (CR 122.1b).
    Menace,
    /// Reach keyword counter (CR 122.1b).
    Reach,
    /// Trample keyword counter (CR 122.1b).
    Trample,
    /// Vigilance keyword counter (CR 122.1b).
    Vigilance,
}

impl CounterKind {
    /// Keyword granted by this counter; registered in layer 6 with the
    /// counter's own timestamp (CR 122.1b, 613.7c).
    #[must_use]
    pub const fn keyword(self) -> Option<KeywordSet> {
        match self {
            Self::Lifelink => Some(KeywordSet::LIFELINK),
            Self::Deathtouch => Some(KeywordSet::DEATHTOUCH),
            Self::Flying => Some(KeywordSet::FLYING),
            Self::Shadow => Some(KeywordSet::SHADOW),
            Self::Indestructible => Some(KeywordSet::INDESTRUCTIBLE),
            Self::FirstStrike => Some(KeywordSet::FIRST_STRIKE),
            Self::DoubleStrike => Some(KeywordSet::DOUBLE_STRIKE),
            Self::Haste => Some(KeywordSet::HASTE),
            Self::Hexproof => Some(KeywordSet::HEXPROOF),
            Self::Menace => Some(KeywordSet::MENACE),
            Self::Reach => Some(KeywordSet::REACH),
            Self::Trample => Some(KeywordSet::TRAMPLE),
            Self::Vigilance => Some(KeywordSet::VIGILANCE),
            _ => None,
        }
    }

    /// Parses a starting-position counter, including arbitrary signed P/T pairs.
    #[must_use]
    pub fn from_setup_name(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "loyalty" => Some(Self::Loyalty),
            "defense" => Some(Self::Defense),
            "lore" => Some(Self::Lore),
            "bore" => Some(Self::Bore),
            "time" => Some(Self::Time),
            "charge" => Some(Self::Charge),
            "poison" => Some(Self::Poison),
            "energy" => Some(Self::Energy),
            "rad" => Some(Self::Rad),
            "stun" => Some(Self::Stun),
            "shield" => Some(Self::Shield),
            "finality" => Some(Self::Finality),
            "lifelink" => Some(Self::Lifelink),
            "deathtouch" => Some(Self::Deathtouch),
            "level" => Some(Self::Level),
            "flying" => Some(Self::Flying),
            "shadow" => Some(Self::Shadow),
            "indestructible" => Some(Self::Indestructible),
            "first strike" | "first_strike" | "firststrike" => Some(Self::FirstStrike),
            "double strike" | "double_strike" | "doublestrike" => Some(Self::DoubleStrike),
            "haste" => Some(Self::Haste),
            "hexproof" => Some(Self::Hexproof),
            "menace" => Some(Self::Menace),
            "reach" => Some(Self::Reach),
            "trample" => Some(Self::Trample),
            "vigilance" => Some(Self::Vigilance),
            "hone" => Some(Self::Hone),
            value => {
                if let Some(id) = value.strip_prefix("custom:") {
                    return id.parse().ok().map(Self::Custom);
                }
                let (a, b) = value.split_once('/')?;
                if a.starts_with('+') && b.starts_with('+') {
                    Some(Self::Plus {
                        power: a[1..].parse().ok()?,
                        toughness: b[1..].parse().ok()?,
                    })
                } else if a.starts_with('-') && b.starts_with('-') {
                    Some(Self::Minus {
                        power: a[1..].parse().ok()?,
                        toughness: b[1..].parse().ok()?,
                    })
                } else {
                    None
                }
            }
        }
    }

    /// The +1/+1 counter, which Magic prints on more cards than every other
    /// P/T pair together (2528 reference scripts against 195).
    ///
    /// A constant and not a variant, so that there is exactly one value for
    /// it: `Plus { power: 1, toughness: 1 }` and this name are the same
    /// value and compare equal, where a variant beside the general form
    /// would be two spellings nothing could keep in step.
    pub const P1P1: Self = Self::Plus {
        power: 1,
        toughness: 1,
    };
    /// The −1/−1 counter — [`Self::P1P1`]'s partner in CR 704.5q.
    pub const M1M1: Self = Self::Minus {
        power: 1,
        toughness: 1,
    };

    /// What this counter adds to power and toughness (CR 122.1a), or `None`
    /// for a counter that changes neither.
    ///
    /// The one place the arithmetic is written. Layer 7c (CR 613.4c) sums it
    /// over every counter a permanent wears, which is what lets a creature
    /// carry a −0/−1 and a +1/+1 at once without either being special-cased.
    #[must_use]
    pub const fn power_toughness(self) -> Option<(i16, i16)> {
        match self {
            Self::Plus { power, toughness } => Some((power as i16, toughness as i16)),
            Self::Minus { power, toughness } => Some((-(power as i16), -(toughness as i16))),
            _ => None,
        }
    }
}

/// Definition of a token a card can create.
///
/// A token is a permanent with no card behind it, which for a long time also
/// meant it could carry no rules: the engine reads abilities off the card in
/// the registry, and a token has none. `abilities` closes that hole — it is
/// the same [`crate::AbilityDef`] slice a card face carries, so a Treasure's
/// "{T}, Sacrifice this artifact: Add one mana of any color" is written and
/// executed exactly like the identical ability printed on a real card.
#[derive(Clone, Copy, PartialEq, Eq, crate::Parts)]
pub struct TokenDef {
    /// Token name.
    pub name: &'static str,
    /// Colors.
    pub colors: ColorSet,
    /// Types.
    pub types: TypeSet,
    /// Supertypes.
    pub supertypes: SupertypeSet,
    /// Subtypes.
    pub subtypes: &'static [SubtypeId],
    /// Power (creatures).
    pub power: Option<i16>,
    /// Toughness (creatures).
    pub toughness: Option<i16>,
    /// Printed starting loyalty of a planeswalker token.
    pub loyalty: Option<u16>,
    /// Printed starting defense of a battle token.
    pub defense: Option<u16>,
    /// Keywords.
    pub keywords: KeywordSet,
    /// Activated and triggered abilities, read exactly like a card face's.
    pub abilities: &'static [crate::ability::AbilityDef],
    /// A printed token card whose picture this token wears.
    ///
    /// The same third-party identifier [`crate::CardDef::scryfall_id`]
    /// carries, and here for the same reason: a token has no printing of its
    /// own in the game's print table, so without an id the client has nothing
    /// to draw and falls back to a flat coloured rectangle with the name
    /// written on it. Which is what a token looked like.
    ///
    /// It is rules data only in the sense that the rest of this struct is —
    /// the engine never reads it, and the picture is fetched at run time from
    /// a third party like every other card image (`docs/legal/images.md` §3).
    /// Empty means "no picture chosen", and a client draws the face instead
    /// rather than issuing a request that cannot succeed.
    pub scryfall_id: &'static str,
    /// Optional back face of a double-faced token (CR 111.10i, CR 701.53b,
    /// CR 701.27a, CR 712.7: Incubator // Phyrexian). `None` for single-faced
    /// tokens.
    pub back_face: Option<&'static TokenDef>,
    /// The mana cost of a token named after a card (CR 111.11: "create a
    /// Giant Badger token"); every other token has none.
    pub mana_cost: baylee_core::mana::ManaCost,
    /// What the rules box of a token named after a card says of each of
    /// [`Self::abilities`], from that card's English text. Every other
    /// token's words stand beside the registry. Words and no rules: neither
    /// `Hash` nor `Debug` says them.
    pub words: &'static [&'static str],
}

/// As derived, with the mana cost only where there is one: the structure keys
/// the trained AI reads off this text stay what they were for every token
/// without.
// `words` is no part of the definition the replay identities are made of.
#[allow(clippy::missing_fields_in_debug)]
impl core::fmt::Debug for TokenDef {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let mut out = f.debug_struct("TokenDef");
        out.field("name", &self.name)
            .field("colors", &self.colors)
            .field("types", &self.types)
            .field("supertypes", &self.supertypes)
            .field("subtypes", &self.subtypes)
            .field("power", &self.power)
            .field("toughness", &self.toughness)
            .field("loyalty", &self.loyalty)
            .field("defense", &self.defense)
            .field("keywords", &self.keywords)
            .field("abilities", &self.abilities)
            .field("scryfall_id", &self.scryfall_id)
            .field("back_face", &self.back_face);
        if !self.mana_cost.is_empty() {
            out.field("mana_cost", &self.mana_cost);
        }
        out.finish()
    }
}

impl core::hash::Hash for TokenDef {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.name.hash(state);
        self.colors.hash(state);
        self.types.hash(state);
        self.supertypes.hash(state);
        self.subtypes.hash(state);
        self.power.hash(state);
        self.toughness.hash(state);
        self.loyalty.hash(state);
        self.defense.hash(state);
        self.keywords.hash(state);
        self.abilities.hash(state);
        self.scryfall_id.hash(state);
        // Hashed only when present so existing single-faced token replay hashes stay unchanged.
        if let Some(back) = self.back_face {
            back.hash(state);
        }
        // Likewise.
        if !self.mana_cost.is_empty() {
            self.mana_cost.hash(state);
        }
    }
}

impl TokenDef {
    /// The blank token: no name, colorless, no types, no abilities.
    ///
    /// Every definition in `baylee_cards::tokens` is written as a
    /// struct-update tail on this, so adding a field does not mean editing
    /// every token — the same contract [`crate::CardDef::DEFAULT`] carries.
    pub const DEFAULT: Self = Self {
        name: "",
        colors: ColorSet::EMPTY,
        types: TypeSet::EMPTY,
        supertypes: SupertypeSet::EMPTY,
        subtypes: &[],
        power: None,
        toughness: None,
        loyalty: None,
        defense: None,
        keywords: KeywordSet::EMPTY,
        abilities: &[],
        scryfall_id: "",
        back_face: None,
        mana_cost: baylee_core::mana::ManaCost::ZERO,
        words: &[],
    };

    /// Active face of this token (`0` front, `1+` back face when double-faced,
    /// falling back to `self` on single-faced tokens; CR 701.27a, CR 712.7).
    #[must_use]
    pub const fn face(&'static self, face_index: u8) -> &'static Self {
        if face_index == 0 {
            self
        } else if let Some(back) = self.back_face {
            back
        } else {
            self
        }
    }
}
