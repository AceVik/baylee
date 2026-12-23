//! The deck of a booster draft: the drafted copies and the land station, in
//! one list of at least forty. What is not in it is the sideboard, so there
//! is no third place and nothing to save: the draft's own desk registers it.
use super::{Collection, Commander, DeckBuilder, Holding, PrintChoice, Zone};
use crate::deckbuilder::{BuildField, Entry, PoolCard};
use baylee_cards::{
    deckgen::profile::count_mana_pips,
    draft::{MAX_MAIN, MIN_MAIN},
};
use baylee_core::ids::CardIndex;
use std::collections::BTreeMap;

/// Copies of a card nobody has to draft.
const STATION: u16 = u16::MAX;

impl DeckBuilder {
    /// Open an editor over `pool`, the drafted copies, with the five `basics`
    /// of the land station and `main` in the deck. None when `main` holds a
    /// copy that was not drafted.
    #[must_use]
    pub fn for_draft(
        name: &str,
        pool: &[CardIndex],
        basics: [CardIndex; 5],
        main: &[CardIndex],
    ) -> Option<Self> {
        let mut held: Vec<(CardIndex, u16)> = basics.map(|card| (card, STATION)).to_vec();
        for &card in pool {
            match held.iter_mut().find(|(known, _)| *known == card) {
                Some((_, copies)) => *copies = copies.saturating_add(1),
                None => held.push((card, 1)),
            }
        }
        let mut rows = Vec::with_capacity(held.len());
        let mut stock = BTreeMap::new();
        for (card, copies) in held {
            let def = baylee_cards::by_index(card)?;
            rows.push(PoolCard::from_registry(
                &baylee_cards::pool::row_without_partners(def),
            ));
            stock.insert(
                card.get(),
                Holding {
                    copies,
                    print: PrintChoice::default(),
                },
            );
        }
        let mut builder = Self {
            name: crate::textbuf::TextBuffer::new(name),
            show_in_deck: true,
            ..Self::default()
        };
        builder.set_pool(rows, false);
        builder.limited = Some(Collection::Draft(Commander {
            total: u16::try_from(MAX_MAIN).ok()?,
            side: 0,
            stock,
        }));
        builder.focus_on(BuildField::Search);
        builder.lay_out(main).then_some(())?;
        builder.dirty = false;
        builder.changes = 0;
        Some(builder)
    }

    /// Whether this editor builds the deck of a draft.
    #[must_use]
    pub const fn drafted(&self) -> bool {
        matches!(self.limited, Some(Collection::Draft(_)))
    }

    /// Whether `slot` is one of the land station's basics, of which a deck
    /// takes as many as it likes.
    #[must_use]
    pub fn station(&self, slot: usize) -> bool {
        let Some(Collection::Draft(limits)) = &self.limited else {
            return false;
        };
        self.pool
            .get(slot)
            .and_then(|card| limits.stock.get(&card.index))
            .is_some_and(|holding| holding.copies == STATION)
    }

    /// Drafted copies that are not in the deck.
    #[must_use]
    pub fn left_over(&self) -> usize {
        let Some(Collection::Draft(limits)) = &self.limited else {
            return 0;
        };
        self.pool
            .iter()
            .enumerate()
            .filter_map(|(slot, card)| {
                let copies = limits.stock.get(&card.index)?.copies;
                (copies != STATION)
                    .then(|| usize::from(copies.saturating_sub(self.count_of(slot, Zone::Main))))
            })
            .sum()
    }

    /// Whether every drafted copy of `slot` is in the deck: such a card is no
    /// longer in the sideboard.
    pub(in crate::deckbuilder) fn used_up(&self, slot: usize) -> bool {
        let Some(Collection::Draft(limits)) = &self.limited else {
            return false;
        };
        self.pool
            .get(slot)
            .and_then(|card| limits.stock.get(&card.index))
            .is_some_and(|holding| self.count_of(slot, Zone::Main) >= holding.copies)
    }

    /// The deck as the draft's desk registers it, one index for each copy.
    #[must_use]
    pub fn drafted_main(&self) -> Vec<CardIndex> {
        self.composition().0
    }

    /// Puts exactly `main` into the deck. False, and nothing changes, when it
    /// holds a copy that was not drafted.
    pub fn lay_out(&mut self, main: &[CardIndex]) -> bool {
        let Some(Collection::Draft(limits)) = &self.limited else {
            return false;
        };
        let mut entries: Vec<Entry> = Vec::new();
        for card in main {
            let Some((slot, holding)) = self
                .slot_of_index(card.get())
                .zip(limits.stock.get(&card.get()))
            else {
                return false;
            };
            if let Some(entry) = entries.iter_mut().find(|entry| entry.slot == slot) {
                entry.count += 1;
                if entry.count > holding.copies {
                    return false;
                }
            } else {
                entries.push(Entry {
                    slot,
                    count: 1,
                    print: PrintChoice::default(),
                    note: None,
                });
            }
        }
        if main.len() > MAX_MAIN {
            return false;
        }
        self.main = entries;
        self.sort_zone(Zone::Main);
        self.touch();
        true
    }

    /// The deck with its spells kept and the station's basics filling it to
    /// forty, in proportion to the coloured symbols of its costs. A colour
    /// that is only touched still gets enough to be cast with.
    #[must_use]
    pub fn with_lands(&self) -> Vec<CardIndex> {
        let mut main: Vec<_> = self
            .main
            .iter()
            .filter(|entry| !self.station(entry.slot))
            .filter_map(|entry| Some((self.pool.get(entry.slot)?.index, entry.count)))
            .flat_map(|(card, count)| std::iter::repeat_n(CardIndex::new(card), usize::from(count)))
            .collect();
        let mut pips = [0_u32; 5];
        for &card in &main {
            let Some(face) = baylee_cards::by_index(card).and_then(|def| def.faces.first()) else {
                continue;
            };
            for (total, own) in pips.iter_mut().zip(count_mana_pips(&face.mana_cost)) {
                *total += u32::from(own);
            }
        }
        let mut weights = pips.map(|pips| if pips > 0 { pips + 4 } else { 0 });
        if weights == [0; 5] {
            // Nothing asks for a colour: any land pays for it.
            weights = [1; 5];
        }
        // The station heads the pool, in its own order.
        let station: Vec<_> = (0..weights.len())
            .filter_map(|slot| Some(CardIndex::new(self.pool.get(slot)?.index)))
            .collect();
        let mut lands = [0_u32; 5];
        while main.len() < MIN_MAIN {
            // Highest averages, comparing fractions by cross multiplication.
            let mut best = 0;
            for colour in 1..weights.len() {
                if weights[colour] * (lands[best] + 1) > weights[best] * (lands[colour] + 1) {
                    best = colour;
                }
            }
            lands[best] += 1;
            let Some(&land) = station.get(best) else {
                break;
            };
            main.push(land);
        }
        main
    }
}

#[cfg(test)]
mod tests;
