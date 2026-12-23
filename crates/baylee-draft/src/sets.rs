//! The list a host chooses from. Computed from the registry, so a set turns
//! complete by itself with its last card.

use crate::packs::playable;
use crate::packs::sheets::{self, Product};
use baylee_cards::draft::{
    DraftProduct, DraftSet, DraftSets, DraftSource, MISSING_NAMED, PackKind, PackSlot, ProductKind,
    SlotKind,
};
use baylee_core::ids::CardIndex;
use std::collections::BTreeMap;

/// Number of boosters each chair opens.
#[must_use]
pub fn rounds(source: &DraftSource) -> usize {
    match source {
        DraftSource::Edition { .. } => 6,
        DraftSource::Booster { set } => sheets::product(set).map_or(3, Product::rounds),
        DraftSource::Baylee { .. } | DraftSource::Cube { .. } => 3,
    }
}

/// What a table that opens `source` tells everybody.
#[must_use]
pub fn product(source: &DraftSource) -> DraftProduct {
    let (kind, set) = match source {
        DraftSource::Baylee { set } => (ProductKind::Baylee, set.as_deref()),
        DraftSource::Booster { set } => (ProductKind::Booster, Some(&**set)),
        DraftSource::Edition { set } => (ProductKind::Edition, Some(&**set)),
        DraftSource::Cube { .. } => (ProductKind::Cube, None),
    };
    let set = set.map(str::to_ascii_uppercase);
    let name = set.as_deref().and_then(|code| {
        DraftSource::EDITIONS
            .iter()
            .find(|(edition, _)| *edition == code)
            .map(|&(_, name)| name)
            .or_else(|| sheets::product(code).map(|product| product.name))
    });
    DraftProduct {
        kind,
        name: name.map(str::to_owned),
        set,
    }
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
