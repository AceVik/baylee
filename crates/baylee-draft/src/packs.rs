//! Deal in round order, then seat order. Only the server (or local pod)
//! has the seeds, one for each round, so that no pack says anything about
//! the packs of a later round. Real boosters and cubes are validated in full
//! before any pack opens. Only Baylee packs may omit unavailable cards.

mod boosters;
pub(super) mod sheets;
#[cfg(test)]
mod tests;

use baylee_cards::deckgen::Rng;
use baylee_cards::draft::DraftSource;
use baylee_core::card_metadata::DeckChoices;
use baylee_core::color::{Color, ColorSet};
use baylee_core::ids::CardIndex;
use baylee_core::types::TypeSet;

const SIZE: usize = 15;
const MAX_CUBE: usize = 1_000;

type Pack = Vec<CardIndex>;

/// Draw without replacement using a seed independent of all pack seeds.
pub(super) fn draw_sets(
    seed: u64,
    allowed: &impl Fn(CardIndex) -> bool,
) -> Result<[String; 3], String> {
    let mut codes: Vec<_> = sheets::catalog()
        .sets
        .iter()
        .filter(|(_, product)| {
            product.kind != "foreign"
                && product.rounds() == 3
                && product.unknown.is_empty()
                && product
                    .cards()
                    .into_iter()
                    .all(|card| playable(card) && allowed(card))
        })
        .map(|(&code, _)| code)
        .collect();
    codes.sort_unstable();
    shuffle(&mut codes, &mut Rng::new(seed));
    let [a, b, c, ..] = codes.as_slice() else {
        return Err("Chaos needs three complete sets.".into());
    };
    Ok([a.to_string(), b.to_string(), c.to_string()])
}

pub(super) fn deal(
    source: &DraftSource,
    seats: usize,
    seeds: &mut impl FnMut() -> u64,
    allowed: impl Fn(CardIndex) -> bool,
) -> Result<Vec<Pack>, String> {
    let rounds = crate::rounds(source);
    let eligible = |id| playable(id) && allowed(id);
    match source {
        DraftSource::Edition { set }
        | DraftSource::Booster { set }
        | DraftSource::Baylee { set: Some(set) }
            if set.len() > 5 || !set.bytes().all(|c| c.is_ascii_alphanumeric()) =>
        {
            Err("Invalid draft set code.".into())
        }
        DraftSource::Edition { set } => boosters::edition(set, seats, &eligible, seeds),
        DraftSource::Booster { set } => boosters::boosters(set, seats, &eligible, seeds),
        DraftSource::Sealed { set } => boosters::limited(&[set], seats, &eligible, seeds),
        DraftSource::Chaos { sets } => {
            let sets = sets.as_ref().ok_or("Choose three sets before dealing.")?;
            if sets.iter().enumerate().any(|(i, set)| {
                sets[..i]
                    .iter()
                    .any(|other| set.eq_ignore_ascii_case(other))
            }) {
                return Err("Choose three different sets.".into());
            }
            boosters::limited(
                &sets.each_ref().map(String::as_str),
                seats,
                &eligible,
                seeds,
            )
        }
        DraftSource::Cube { cards } => {
            let mut left = cube(cards, rounds * seats * SIZE, &eligible)?;
            each_round(rounds, seats, seeds, |_, seat, rng| {
                if seat == 0 {
                    shuffle(&mut left, rng);
                }
                Ok(left.split_off(left.len() - SIZE))
            })
        }
        DraftSource::Baylee { set } => {
            let mut pool = sheets::pool(set.as_deref(), &eligible)?;
            each_round(rounds, seats, seeds, |_, _, rng| Ok(pool.pack(rng)))
        }
    }
}

/// `pack` is asked for every chair's pack of a round, the first round first.
fn each_round(
    rounds: usize,
    seats: usize,
    seeds: &mut impl FnMut() -> u64,
    mut pack: impl FnMut(usize, usize, &mut Rng) -> Result<Pack, String>,
) -> Result<Vec<Pack>, String> {
    let mut packs = Vec::with_capacity(rounds * seats);
    for round in 0..rounds {
        let mut rng = Rng::new(seeds());
        for seat in 0..seats {
            packs.push(pack(round, seat, &mut rng)?);
        }
    }
    Ok(packs)
}

/// The seeds of every round from one, for a deal that can be repeated.
pub(super) fn seeds(seed: u64) -> impl FnMut() -> u64 {
    let mut rng = Rng::new(seed);
    move || rng.next()
}

/// Sets whose every card the ledger knows, playable or not.
#[cfg(test)]
pub(super) fn known_codes() -> impl Iterator<Item = &'static str> {
    let sets = sheets::catalog().sets.iter();
    sets.filter(|(_, product)| product.unknown.is_empty())
        .map(|(&code, _)| code)
}

/// A set's real boosters, with the cards this build cannot play yet.
#[cfg(test)]
pub(super) fn rehearse(set: &str, seats: usize, seed: u64) -> Vec<Pack> {
    boosters::boosters(set, seats, &|_| true, &mut seeds(seed)).expect(set)
}

pub(super) fn playable(id: CardIndex) -> bool {
    baylee_cards::by_index(id).is_some_and(|def| {
        let types = def.faces[0].types;
        def.is_fully_read()
            && (types.is_permanent() || types.is_instant_or_sorcery())
            && !types.contains(TypeSet::ATTRACTION)
            && baylee_cards::print_rules::validate_choices(id, DeckChoices::default()).is_ok()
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
                .filter(|&id| baylee_cards::formats::identity(id) == Some(ColorSet::of(color)))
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
) -> Result<Pack, String> {
    if rows.len() > MAX_CUBE || rows.iter().map(String::len).sum::<usize>() > 256 * 1024 {
        return Err("Cube list too large.".into());
    }
    let mut copies = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let number = i + 1;
        let row = row.trim();
        let (id, count) = if let Some(id) = baylee_cards::decks::by_name(row) {
            (id, 1)
        } else {
            let parsed =
                baylee_core::deckrow::parse(row).map_err(|e| format!("Cube row {number}: {e}"))?;
            if parsed.print.choices != DeckChoices::default() {
                return Err(format!("Cube row {number} requires unsupported choices."));
            }
            let id = baylee_cards::decks::by_name(&parsed.name)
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
    Ok(copies)
}
