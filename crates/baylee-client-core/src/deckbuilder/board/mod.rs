//! A second reading of the builder's rows. Positions are in logical UI units.
//! A printing is a row, wherever its picture stands on the board.

mod edits;
mod history;
mod layout;
mod selection;
#[cfg(test)]
mod tests;

pub use edits::Batch;
pub use history::History;
pub use layout::{Area, Bounds, HEAD, Layout, Place};
pub use selection::{Direction, Selection};

use super::{DeckBuilder, Entry, Grouping, Rarity, SectionKey, Zone, statistics, view};

/// Column order. The list keeps its own grouping.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum Order {
    /// Mana curve with the highest bucket open-ended.
    #[default]
    Mana,
    /// Primary card type.
    Type,
    /// Printed colours.
    Colour,
    /// The chosen printing's rarity.
    Rarity,
    /// A single sequence of complete pictures.
    Grid,
}

impl Order {
    /// Cycle through the five layouts.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Mana => Self::Type,
            Self::Type => Self::Colour,
            Self::Colour => Self::Rarity,
            Self::Rarity => Self::Grid,
            Self::Grid => Self::Mana,
        }
    }
}

/// Headings in reading order.
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum Heading {
    /// Reserved command zone.
    Leaders,
    /// One of the list's groups.
    Section(SectionKey),
    /// A printing rarity.
    Rarity(Rarity),
    /// Unstacked cards.
    Grid,
    /// Lands always come last in a grouped layout.
    Lands,
    /// The separate bottom strip.
    Side,
}

/// The index is checked against the slot before acting on a retained picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Card {
    /// Stored list.
    pub zone: Zone,
    /// Index in the stored list.
    pub row: usize,
    /// Index in the pool.
    pub slot: usize,
    /// Whether this picture represents the copy that leads.
    pub leader: bool,
}

impl Card {
    /// Resolve a live picture against the current deck.
    #[must_use]
    pub fn entry(self, deck: &DeckBuilder) -> Option<&Entry> {
        deck.entries(self.zone).get(self.row).filter(|e| {
            e.slot == self.slot
                && if self.leader {
                    deck.is_commander(self.slot) && deck.commander_row(self.slot) == Some(self.row)
                } else {
                    deck.listed(self.row, self.zone) > 0
                }
        })
    }

    #[must_use]
    /// Number printed beside this picture.
    pub fn copies(self, deck: &DeckBuilder) -> u16 {
        if self.leader {
            1
        } else {
            deck.listed(self.row, self.zone)
        }
    }
}

/// One group, which can run to several stacks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Column {
    /// Shared label.
    pub heading: Heading,
    /// Distinct printings.
    pub cards: Vec<Card>,
    /// Copies including duplicates.
    pub count: u32,
}

impl Column {
    fn new(heading: Heading) -> Self {
        Self {
            heading,
            cards: Vec::new(),
            count: 0,
        }
    }

    fn push(&mut self, deck: &DeckBuilder, card: Card) {
        self.count += u32::from(card.copies(deck));
        self.cards.push(card);
    }
}

impl DeckBuilder {
    /// Read both lists in board order without changing their stored order.
    #[must_use]
    pub fn board_columns(&self, order: Order) -> Vec<Column> {
        use baylee_cards::formats::{FREEFORM, Shape, shape_of};
        let mut columns = Vec::new();
        if !self.commanders().is_empty()
            || shape_of(self.held_format()) == Some(Shape::Commander)
            || matches!(
                self.held_format(),
                FREEFORM | "brawl" | "standardbrawl" | "competitivebrawl"
            )
        {
            let mut leaders = Column::new(Heading::Leaders);
            for &slot in self.commanders() {
                if let Some(row) = self.commander_row(slot) {
                    leaders.push(
                        self,
                        Card {
                            zone: Zone::Main,
                            row,
                            slot,
                            leader: true,
                        },
                    );
                }
            }
            columns.push(leaders);
        }
        for zone in [Zone::Main, Zone::Side] {
            for (row, entry) in self.entries(zone).iter().enumerate() {
                let slot = entry.slot;
                let Some(card) = self.card(slot) else {
                    continue;
                };
                if self.listed(row, zone) == 0 {
                    continue;
                }
                let heading = if zone == Zone::Side {
                    Heading::Side
                } else if card.is("Land") && order != Order::Grid {
                    Heading::Lands
                } else {
                    match order {
                        Order::Grid => Heading::Grid,
                        Order::Rarity => Heading::Rarity(self.entry_rarity(entry)),
                        Order::Mana => {
                            Heading::Section(view::section_of(card, Grouping::ManaValue))
                        }
                        Order::Type => Heading::Section(view::section_of(card, Grouping::Type)),
                        Order::Colour => Heading::Section(view::section_of(card, Grouping::Colour)),
                    }
                };
                let index = columns
                    .iter()
                    .position(|c| c.heading == heading)
                    .unwrap_or_else(|| {
                        columns.push(Column::new(heading));
                        columns.len() - 1
                    });
                columns[index].push(
                    self,
                    Card {
                        zone,
                        row,
                        slot,
                        leader: false,
                    },
                );
            }
        }
        columns.sort_by_key(|col| col.heading);
        for col in &mut columns {
            if col.heading != Heading::Leaders {
                col.cards.sort_by_key(|c| {
                    let card = &self.pool[c.slot];
                    (card.cmc, &card.name)
                });
            }
        }
        columns
    }

    /// The same parser, alternate names, pool facts and ban lists as the tray.
    #[must_use]
    pub fn board_hits(&self, columns: &[Column]) -> Vec<Card> {
        let query = crate::cardquery::parse(self.deck_search.text());
        columns
            .iter()
            .flat_map(|col| &col.cards)
            .copied()
            .filter(|c| {
                self.card(c.slot).is_some_and(|card| {
                    crate::cardsearch::pool_card_matches(&query, card, self.surface())
                })
            })
            .collect()
    }

    /// Coloured pips asked for (including the leaders) and land sources.
    #[must_use]
    pub fn board_colours(&self) -> [(u16, u32); 5] {
        let pips = self.pips();
        let leaders = self.leader_pips();
        let mut totals = std::array::from_fn(|i| (pips[i].saturating_add(leaders[i]), 0));
        for (row, count) in self.beside_leaders() {
            if let Some(card) = self.card(row.slot).filter(|c| c.is("Land")) {
                for (pair, has) in totals.iter_mut().zip(statistics::source_colours(card)) {
                    if has {
                        pair.1 += u32::from(count);
                    }
                }
            }
        }
        totals
    }
}
