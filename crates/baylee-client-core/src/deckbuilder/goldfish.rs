//! A deterministic first-four-turn mana experiment, not a game engine.
//! Only runs when requested. A trial plays at most one land and pays one
//! printed spell cost each turn. No extra draws, abilities, ramp or opponents.

use super::{DeckBuilder, Zone, advisor::definition};
use mana::{Cost, Land};
use std::collections::BTreeMap;

mod links;
mod mana;
#[cfg(test)]
mod tests;

pub use links::{Connections, Link};

/// Same seeds as the existing seven-card histogram.
pub const RUNS: u32 = 1_000;

/// A spell was held despite enough total land mana at this point.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Block {
    /// Pool slot for the spell.
    pub slot: usize,
    /// Card-turns where total mana sufficed but its colours did not.
    pub blocked: u32,
    /// Card-turns with enough total mana, successful or not.
    pub attempts: u32,
}

/// A 1,000-run sample, tied to the exact library and pool by `SampleSimulation`.
#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct Goldfish {
    /// Number of sevens, sixes and forced fives kept.
    pub kept: [u32; 3],
    /// Land drops on each of the first four turns.
    pub drops: [u32; 4],
    /// A spell's printed cost was paid on this turn.
    pub paid: [u32; 4],
    /// Most frequent colour problems, by missed opportunities.
    pub blocked: Vec<Block>,
    /// Lands that may enter tapped. Each is treated as tapped on entry.
    pub slow: u32,
    /// Lands with no free, unconditional single-mana tap in this model.
    pub uncertain: u32,
    /// Two examples each of slow lands and lands without a usable tap.
    pub sources: [Vec<usize>; 2],
    /// Unsupported spell costs in range. Spells over four are outside the study.
    pub skipped: u32,
    /// Possible synergies and explicit dependencies.
    pub connections: Connections,
}

#[derive(Clone, Copy, Default)]
struct Card {
    slot: usize,
    value: u32,
    land: Option<Land>,
    cost: Option<Cost>,
}

impl Goldfish {
    pub(super) fn measure(deck: &DeckBuilder, signature: &[usize]) -> Option<(Self, [u32; 8])> {
        if !(10..=super::MAX_DECK_CARDS as usize).contains(&signature.len())
            || !deck.missing().is_empty()
        {
            return None;
        }
        let profiles = links::profiles(deck);
        let mut sample = Self {
            connections: Connections::read(deck, &profiles),
            ..Self::default()
        };
        let mut cards = Vec::new();
        let mut indices = BTreeMap::new();
        let mut sequence = Vec::with_capacity(signature.len());
        for &slot in signature {
            let at = *indices.entry(slot).or_insert_with(|| {
                let mut row = Card {
                    slot,
                    ..Card::default()
                };
                if let Some(card) = deck.card(slot) {
                    row.value = card.cmc;
                    let verified = definition(card).zip(profiles.get(&slot));
                    if card.is("Land") {
                        row.land = Some(verified.map_or(
                            Land {
                                colors: 0,
                                tapped: false,
                            },
                            |(def, profile)| Land::read(def, profile.enters_tapped),
                        ));
                    } else if let Some((def, _)) = verified {
                        row.cost = Cost::read(&def.faces[0].mana_cost);
                    }
                }
                cards.push(row);
                cards.len() - 1
            });
            sequence.push(at);
            let card = cards[at];
            if let Some(land) = card.land {
                sample.slow += u32::from(land.tapped);
                sample.uncertain += u32::from(land.colors == 0);
                for (slots, applies) in sample
                    .sources
                    .iter_mut()
                    .zip([land.tapped, land.colors == 0])
                {
                    if applies && slots.len() < 2 && !slots.contains(&slot) {
                        slots.push(slot);
                    }
                }
            } else if card.value <= 4 && card.cost.is_none() {
                sample.skipped += 1;
            }
        }
        let opening = sample.run(&sequence, &cards);
        Some((sample, opening))
    }

    fn run(&mut self, sequence: &[usize], cards: &[Card]) -> [u32; 8] {
        let mut opening = [0; 8];
        let mut shuffled = sequence.to_vec();
        let mut hand = Vec::with_capacity(10);
        let mut costs: Vec<_> = cards
            .iter()
            .map(|card| Block {
                slot: card.slot,
                blocked: 0,
                attempts: 0,
            })
            .collect();
        for seed in 0..RUNS {
            for (mulligans, count) in self.kept.iter_mut().enumerate() {
                shuffled.copy_from_slice(sequence);
                DeckBuilder::shuffle_sample(
                    &mut shuffled,
                    u64::from(seed) + u64::from(RUNS) * mulligans as u64,
                );
                let mut lands = shuffled[..7]
                    .iter()
                    .filter(|&&id| cards[id].land.is_some())
                    .count();
                if mulligans == 0 {
                    opening[lands] += 1;
                }
                if !(2..=4).contains(&lands) && mulligans < 2 {
                    continue;
                }
                *count += 1;
                hand.clear();
                hand.extend_from_slice(&shuffled[..7]);
                // London: put excess lands, then expensive spells, on the
                // bottom. Ten initial cards guarantee no bottom card is drawn.
                for _ in 0..mulligans {
                    let excess = lands > 3;
                    let index = hand
                        .iter()
                        .enumerate()
                        .max_by_key(|&(_, &id)| {
                            let card = cards[id];
                            (card.land.is_some() == excess, card.value)
                        })
                        .map_or(0, |(at, _)| at);
                    lands -= usize::from(cards[hand.remove(index)].land.is_some());
                }
                break;
            }
            self.play(&mut hand, &shuffled[7..10], cards, &mut costs);
        }
        costs.retain(|row| row.blocked != 0);
        costs.sort_by_key(|row| (std::cmp::Reverse(row.blocked), row.slot));
        costs.truncate(3);
        self.blocked = costs;
        opening
    }

    fn play(
        &mut self,
        hand: &mut Vec<usize>,
        draws: &[usize],
        cards: &[Card],
        costs: &mut [Block],
    ) {
        let mut sources = Vec::with_capacity(4);
        for turn in 0..4 {
            if turn != 0 {
                hand.push(draws[turn - 1]);
            }
            let mut sleepy = None;
            if let Some(at) = choose_land(hand, &mut sources, cards)
                && let Some(land) = cards[hand.remove(at)].land
            {
                self.drops[turn] += 1;
                if land.colors != 0 {
                    if land.tapped {
                        sleepy = Some(land.colors);
                    } else {
                        sources.push(land.colors);
                    }
                }
            }
            let mut best = None;
            for (at, &id) in hand.iter().enumerate() {
                if let Some(cost) = cards[id].cost
                    && cost.value <= sources.len()
                {
                    costs[id].attempts += 1;
                    if cost.payable(&sources) {
                        best = best.max(Some((cost.value, at)));
                    } else {
                        costs[id].blocked += 1;
                    }
                }
            }
            if let Some((_, at)) = best {
                self.paid[turn] += 1;
                hand.remove(at);
            }
            sources.extend(sleepy);
        }
    }
}

/// Prefer the land that pays the largest cost now. Otherwise get tapped
/// lands down early. Never spend the same multicolour land twice.
fn choose_land(hand: &[usize], sources: &mut Vec<u8>, cards: &[Card]) -> Option<usize> {
    hand.iter()
        .enumerate()
        .filter_map(|(at, &id)| {
            let land = cards[id].land?;
            let active = !land.tapped && land.colors != 0;
            if active {
                sources.push(land.colors);
            }
            let available = hand
                .iter()
                .filter_map(|&slot| cards[slot].cost)
                .filter(|cost| cost.payable(sources))
                .map(|cost| cost.value)
                .max();
            if active {
                sources.pop();
            }
            Some((
                (
                    available,
                    land.colors != 0,
                    land.tapped,
                    land.colors.count_ones(),
                ),
                at,
            ))
        })
        .max()
        .map(|(_, at)| at)
}
