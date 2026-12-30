//! What a host can choose: every set with a booster, how its packs are made
//! and whether its gateway can deal them as they were sold. The gateway
//! computes the list (`baylee_draft::draft_sets`).

use super::{DraftSource, ProductKind};
use baylee_core::ids::CardIndex;
use serde::{Deserialize, Serialize};

/// How many missing cards a set names. [`DraftSet::missing`] counts them all.
pub const MISSING_NAMED: usize = 40;

/// How many of its cards a set is shown by.
pub const FACES: usize = 5;

/// The sets a gateway deals, newest first. Answered by
/// `GET /lobby/draft/sets`; an older gateway has no such route.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DraftSets {
    /// Additional products offered by this host. Missing means neither.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub products: Vec<ProductKind>,
    /// Complete sets and the ones still in work.
    pub sets: Vec<DraftSet>,
    /// How long a pick may take, for the whole length of its timer.
    #[serde(default)]
    pub pick_seconds: u32,
    /// How long building the deck may take.
    #[serde(default)]
    pub build_seconds: u32,
}

/// One set in the list a host chooses from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DraftSet {
    /// Set code in capitals, for [`DraftSource`].
    pub code: String,
    /// English product name.
    pub name: String,
    /// Release day as `YYYY-MM-DD`.
    pub released: String,
    /// Which booster this is.
    pub kind: PackKind,
    /// Boosters each player opens.
    pub packs: u8,
    /// Cards in one booster.
    pub size: u8,
    /// What one booster holds, in the order to say it in.
    pub slots: Vec<PackSlot>,
    /// Different cards the boosters can hold.
    pub cards: u16,
    /// How many of them this gateway cannot deal. None means complete.
    pub missing: u16,
    /// The first [`MISSING_NAMED`] of the missing, by name.
    #[serde(default)]
    pub missing_names: Vec<String>,
    /// Cards no table can play as printed (ante, a card thrown by hand, a
    /// game within the game). A pack takes another card of the same sheet.
    #[serde(default)]
    pub replaced: Vec<String>,
    /// At most [`FACES`] of its cards to show the set by, one of each colour
    /// where it has them. A gateway from before them names none.
    #[serde(default)]
    pub faces: Vec<CardIndex>,
    /// Whether `Baylee` packs can be dealt from the cards that are here.
    #[serde(default)]
    pub baylee: bool,
}

impl DraftSet {
    /// Sealed and three-set Chaos use only full-size, complete products.
    #[must_use]
    pub const fn full_size(&self) -> bool {
        self.complete() && self.packs == 3 && self.size >= 12
    }

    /// Whether the real boosters can be opened.
    #[must_use]
    pub const fn complete(&self) -> bool {
        self.missing == 0
    }

    /// The year it was sold in.
    #[must_use]
    pub fn year(&self) -> &str {
        self.released.get(..4).unwrap_or_default()
    }

    /// What to send to open this set: its boosters, or Baylee packs from the
    /// cards an unfinished set has.
    #[must_use]
    pub fn source(&self) -> Option<DraftSource> {
        let set = self.code.clone();
        if self.complete() {
            Some(DraftSource::Booster { set })
        } else {
            self.baylee
                .then_some(DraftSource::Baylee { set: Some(set) })
        }
    }
}

/// The product a pack comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PackKind {
    /// Fourteen playable cards with wildcards and a land, since 2024.
    Play,
    /// The fifteen-card booster drafts were played with until then.
    Draft,
    /// The only booster an old set was sold in.
    Classic,
    /// A kind this build does not know.
    #[serde(other)]
    Other,
}

/// Cards of one kind in a pack.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackSlot {
    /// What they are.
    pub kind: SlotKind,
    /// The fewest a pack holds.
    pub min: u8,
    /// The most a pack holds.
    pub max: u8,
}

/// What a player finds in a slot, in the order a pack is described in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum SlotKind {
    /// From the common sheet.
    Common,
    /// From the uncommon sheet.
    Uncommon,
    /// From the rare sheet.
    Rare,
    /// A rare or, less often, a mythic rare.
    RareOrMythic,
    /// Any rarity: a wildcard or foil slot.
    Any,
    /// From a sheet of its own, such as reprints of another set or partners.
    Special,
    /// A land, mostly a basic one.
    Land,
    /// A slot this build does not know.
    #[serde(other)]
    Other,
}
