//! The list a host chooses from. Computed from the registry, so a set turns
//! complete by itself with its last card.

use crate::packs::playable;
use crate::packs::sheets::{self, Product, Sheet};
use baylee_cards::draft::{
    DraftProduct, DraftSet, DraftSets, DraftSource, FACES, MISSING_NAMED, PackKind, PackSlot,
    ProductKind, SlotKind,
};
use baylee_core::{
    color::{Color, ColorSet},
    ids::CardIndex,
    types::TypeSet,
};
use std::collections::BTreeMap;

/// Number of boosters each chair opens.
#[must_use]
pub fn rounds(source: &DraftSource) -> usize {
    match source {
        DraftSource::Edition { .. } | DraftSource::Sealed { .. } => 6,
        DraftSource::Booster { set } => sheets::product(set).map_or(3, Product::rounds),
        DraftSource::Baylee { .. } | DraftSource::Cube { .. } | DraftSource::Chaos { .. } => 3,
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
        DraftSource::Sealed { set } => (ProductKind::Sealed, Some(&**set)),
        DraftSource::Chaos { sets } => {
            return DraftProduct {
                kind: ProductKind::Chaos,
                set: None,
                name: sets
                    .as_ref()
                    .map(|sets| sets.join(" + ").to_ascii_uppercase()),
            };
        }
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
    let mut products = Vec::new();
    let count = sets.iter().filter(|set| set.full_size()).count();
    if count > 0 {
        products.push(ProductKind::Sealed);
    }
    if count >= 3 {
        products.push(ProductKind::Chaos);
    }
    DraftSets {
        products,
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
        faces: faces(product, eligible),
        baylee: sheets::fills_baylee_packs(code, eligible),
    }
}

/// The set's best cards that can be dealt here: a mythic of each colour, or a
/// rare where it has none, and more of the best where a colour has nothing.
/// Lands say little about a set, and a card of another set nothing.
fn faces(product: &Product, eligible: &impl Fn(CardIndex) -> bool) -> Vec<CardIndex> {
    let groups = || product.sheets.iter().flat_map(|sheet| &sheet.groups);
    let shown = |id: CardIndex| {
        baylee_cards::by_index(id).is_some_and(|card| !card.faces[0].types.contains(TypeSet::LAND))
            && eligible(id)
            && !Sheet::is_replaced(id)
    };
    let mut colours = [None; Color::ALL.len()];
    let mut more: Vec<CardIndex> = Vec::new();
    for rarity in ['m', 'r', 'u', 'c'] {
        for &id in groups()
            .filter(|group| group.rarity == rarity)
            .flat_map(|group| &group.cards)
        {
            let alone = baylee_cards::formats::identity(id);
            let open = Color::ALL
                .iter()
                .position(|&color| alone == Some(ColorSet::of(color)))
                .filter(|&at| colours[at].is_none());
            if let Some(at) = open {
                colours[at] = Some(id).filter(|&id| shown(id));
            } else if more.len() < FACES && !more.contains(&id) && shown(id) {
                more.push(id);
            }
        }
        if colours.iter().all(Option::is_some) {
            break;
        }
    }
    more.retain(|id| !colours.contains(&Some(*id)));
    let faces = colours.into_iter().flatten().chain(more);
    faces.take(FACES).collect()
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
