//! Deal in round order, then seat order. Only the server (or local pod)
//! has the seed. Real boosters and cubes are validated in full before any
//! pack opens. Only Baylee packs may omit unavailable cards.

mod boosters;
pub(super) mod sheets;
#[cfg(test)]
mod tests;

use crate::deckgen::Rng;
use baylee_core::card_metadata::DeckChoices;
use baylee_core::color::{Color, ColorSet};
use baylee_core::ids::CardIndex;
use baylee_core::types::TypeSet;
use serde::{Deserialize, Serialize};

const SIZE: usize = 15;
const MAX_CUBE: usize = 1_000;

/// What a host wants to open. Never sent to another seat.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum DraftSource {
    /// Fifteen distinct supported cards per pack, with colour balancing.
    Baylee {
        /// A set code to use its printed rarities, or the whole registry.
        set: Option<String>,
    },
    /// Historical eight-card boosters with complete weighted sheets.
    Edition {
        /// One of the codes in [`DraftSource::EDITIONS`].
        set: String,
    },
    /// A finite pool, shuffled once and dealt without replacement.
    Cube {
        /// English card names or counted deck rows, up to 1,000 copies.
        cards: Vec<String>,
    },
    /// The boosters a set was sold in, for a set whose every card is here.
    /// A gateway up to 0.4.4 refuses this name; it also has no list of sets.
    Booster {
        /// A code from [`super::DraftSets`].
        set: String,
    },
}

impl DraftSource {
    /// Edition codes and product names for the lobby. CHAOS mixes three
    /// boosters of each edition for each chair.
    pub const EDITIONS: &'static [(&'static str, &'static str)] = &[
        ("DRK", "The Dark"),
        ("FEM", "Fallen Empires"),
        ("CHAOS", "The Dark + Fallen Empires"),
    ];

    /// Set codes with enough supported cards for the Baylee recipe.
    pub fn baylee_sets() -> impl Iterator<Item = &'static str> {
        sheets::baylee_sets()
    }

    /// Number of boosters each chair opens.
    #[must_use]
    pub fn rounds(&self) -> usize {
        match self {
            Self::Edition { .. } => 6,
            Self::Booster { set } => sheets::product(set).map_or(3, sheets::Product::rounds),
            Self::Baylee { .. } | Self::Cube { .. } => 3,
        }
    }
}

type Pack = Vec<CardIndex>;

pub(super) fn deal(
    source: &DraftSource,
    seats: usize,
    seed: u64,
    allowed: impl Fn(CardIndex) -> bool,
) -> Result<Vec<Pack>, String> {
    let mut rng = Rng::new(seed);
    let count = source.rounds() * seats;
    let eligible = |id| playable(id) && allowed(id);
    match source {
        DraftSource::Edition { set }
        | DraftSource::Booster { set }
        | DraftSource::Baylee { set: Some(set) }
            if set.len() > 5 || !set.bytes().all(|c| c.is_ascii_alphanumeric()) =>
        {
            Err("Invalid draft set code.".into())
        }
        DraftSource::Edition { set } => boosters::edition(set, seats, &eligible, &mut rng),
        DraftSource::Booster { set } => boosters::boosters(set, seats, &eligible, &mut rng),
        DraftSource::Cube { cards } => cube(cards, count * SIZE, &eligible, &mut rng),
        DraftSource::Baylee { set } => {
            let mut pool = sheets::pool(set.as_deref(), &eligible)?;
            Ok((0..count).map(|_| pool.pack(&mut rng)).collect())
        }
    }
}

pub(super) fn playable(id: CardIndex) -> bool {
    crate::by_index(id).is_some_and(|def| {
        let types = def.faces[0].types;
        def.is_fully_read()
            && (types.is_permanent() || types.is_instant_or_sorcery())
            && !types.contains(TypeSet::ATTRACTION)
            && crate::print_rules::validate_choices(id, DeckChoices::default()).is_ok()
    })
}

fn shuffle<T>(values: &mut [T], rng: &mut Rng) {
    for i in (1..values.len()).rev() {
        values.swap(i, rng.below(i + 1));
    }
}

// Partial Fisher–Yates, passing over what a colour already put in the pack.
fn draw(pack: &mut Pack, sheet: &mut [CardIndex], until: usize, rng: &mut Rng) {
    for i in 0..sheet.len() {
        if pack.len() == until {
            break;
        }
        sheet.swap(i, i + rng.below(sheet.len() - i));
        if !pack.contains(&sheet[i]) {
            pack.push(sheet[i]);
        }
    }
}

struct Pool {
    colors: [Pack; 5],
    common: Pack,
    uncommon: Pack,
    rare: Pack,
    mythic: Pack,
}

impl Pool {
    fn new([common, uncommon, rare, mythic]: [Pack; 4]) -> Self {
        let colors = Color::ALL.map(|color| {
            common
                .iter()
                .copied()
                .filter(|&id| crate::formats::identity(id) == Some(ColorSet::of(color)))
                .collect()
        });
        Self {
            colors,
            common,
            uncommon,
            rare,
            mythic,
        }
    }

    fn pack(&mut self, rng: &mut Rng) -> Pack {
        let mut pack = Pack::with_capacity(SIZE);
        for color in &self.colors {
            if !color.is_empty() {
                pack.push(color[rng.below(color.len())]);
            }
        }
        if self.uncommon.is_empty() {
            draw(&mut pack, &mut self.common, SIZE, rng);
        } else {
            draw(&mut pack, &mut self.common, 11, rng);
            draw(&mut pack, &mut self.uncommon, 14, rng);
            let high = if self.rare.is_empty() || (!self.mythic.is_empty() && rng.below(8) == 0) {
                &self.mythic
            } else {
                &self.rare
            };
            pack.push(high[rng.below(high.len())]);
        }
        shuffle(&mut pack, rng);
        pack
    }
}

fn cube(
    rows: &[String],
    needed: usize,
    eligible: &impl Fn(CardIndex) -> bool,
    rng: &mut Rng,
) -> Result<Vec<Pack>, String> {
    if rows.len() > MAX_CUBE || rows.iter().map(String::len).sum::<usize>() > 256 * 1024 {
        return Err("Cube list too large.".into());
    }
    let mut copies = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let number = i + 1;
        let row = row.trim();
        let (id, count) = if let Some(id) = crate::decks::by_name(row) {
            (id, 1)
        } else {
            let parsed =
                baylee_core::deckrow::parse(row).map_err(|e| format!("Cube row {number}: {e}"))?;
            if parsed.print.choices != DeckChoices::default() {
                return Err(format!("Cube row {number} requires unsupported choices."));
            }
            let id = crate::decks::by_name(&parsed.name)
                .ok_or_else(|| format!("Unknown card in cube row {number}."))?;
            (id, parsed.count as usize)
        };
        if !eligible(id) {
            return Err(format!("Card unavailable in cube row {number}."));
        }
        if count > MAX_CUBE - copies.len() {
            return Err(format!("A cube holds at most {MAX_CUBE} cards."));
        }
        copies.extend(std::iter::repeat_n(id, count));
    }
    if copies.len() < needed {
        return Err(format!("This pod needs at least {needed} cube cards."));
    }
    shuffle(&mut copies, rng);
    Ok(copies[..needed]
        .as_chunks::<SIZE>()
        .0
        .iter()
        .map(|pack| pack.to_vec())
        .collect())
}
