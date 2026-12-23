//! What a host can choose: every set with a booster, how its packs are made
//! and whether this build can deal them as they were sold. Computed from the
//! registry, so a set turns complete by itself with its last card.

use super::packs::sheets::{self, Product};
use super::packs::{DraftSource, playable};
use baylee_core::ids::CardIndex;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// How many missing cards a set names. [`DraftSet::missing`] counts them all.
pub const MISSING_NAMED: usize = 40;

/// The sets a gateway deals, newest first. Answered by
/// `GET /lobby/draft/sets`; an older gateway has no such route.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DraftSets {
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
    /// Whether `Baylee` packs can be dealt from the cards that are here.
    #[serde(default)]
    pub baylee: bool,
}

impl DraftSet {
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

/// Every set with a booster, newest first, under a gateway's restrictions.
/// The foreign printings of an English set hold the same cards and are left
/// out. Their codes still work as Baylee packs.
pub fn draft_sets(allowed: impl Fn(CardIndex) -> bool) -> DraftSets {
    let eligible = |id| playable(id) && allowed(id);
    let mut sets: Vec<_> = sheets::catalog()
        .sets
        .iter()
        .filter(|(_, product)| product.kind != "foreign")
        .map(|(code, product)| describe(code, product, &eligible))
        .collect();
    sets.sort_by(|a, b| {
        b.released
            .cmp(&a.released)
            .then_with(|| a.name.cmp(&b.name))
    });
    DraftSets {
        sets,
        ..DraftSets::default()
    }
}

fn describe(code: &str, product: &Product, eligible: &impl Fn(CardIndex) -> bool) -> DraftSet {
    let cards = product.cards();
    let mut missing: Vec<_> = cards
        .iter()
        .copied()
        .filter(|&id| !eligible(id))
        .map(sheets::name)
        .chain(product.unknown.iter().copied())
        .collect();
    missing.sort_unstable();
    DraftSet {
        code: code.to_owned(),
        name: product.name.to_owned(),
        released: product.released.to_owned(),
        kind: match product.kind {
            "play" => PackKind::Play,
            "draft" => PackKind::Draft,
            _ => PackKind::Classic,
        },
        packs: product.rounds() as u8,
        size: product.size() as u8,
        slots: slots(product),
        cards: (cards.len() + product.unknown.len()) as u16,
        missing: missing.len() as u16,
        missing_names: missing
            .into_iter()
            .take(MISSING_NAMED)
            .map(str::to_owned)
            .collect(),
        replaced: product.replaced().into_iter().map(str::to_owned).collect(),
        baylee: sheets::fills_baylee_packs(code, eligible),
    }
}

/// Counts over every layout, because a foil or a bonus card takes the place
/// of a common in some packs of a set.
fn slots(product: &Product) -> Vec<PackSlot> {
    let layouts: Vec<BTreeMap<SlotKind, u8>> = product
        .layouts
        .iter()
        .map(|layout| {
            let mut counts = BTreeMap::new();
            for &(sheet, cards) in &layout.slots {
                *counts.entry(slot(product.sheets[sheet].slot)).or_default() += cards as u8;
            }
            counts
        })
        .collect();
    let mut kinds: Vec<_> = layouts.iter().flat_map(BTreeMap::keys).copied().collect();
    kinds.sort_unstable();
    kinds.dedup();
    kinds
        .into_iter()
        .map(|kind| {
            let counts = layouts
                .iter()
                .map(|counts| counts.get(&kind).copied().unwrap_or(0));
            PackSlot {
                kind,
                min: counts.clone().min().unwrap_or(0),
                max: counts.max().unwrap_or(0),
            }
        })
        .collect()
}

const fn slot(letter: char) -> SlotKind {
    match letter {
        'c' => SlotKind::Common,
        'u' => SlotKind::Uncommon,
        'r' => SlotKind::Rare,
        'm' => SlotKind::RareOrMythic,
        'l' => SlotKind::Land,
        'a' => SlotKind::Any,
        _ => SlotKind::Special,
    }
}
