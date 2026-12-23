//! A drafter's own picks, sorted for reading: by colour, by mana value or as
//! they came. The counts keep their places, so a glance finds the same colour
//! in the same spot through the whole draft.

use baylee_cards::pool::letters;
use baylee_core::{color::Color, ids::CardIndex, types::TypeSet};

/// The colour a card is filed under.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Hue {
    /// One colour.
    One(Color),
    /// Two or more.
    Many,
    /// None: artifacts, lands and the like.
    None,
}

impl Hue {
    /// Every cell of the colour line, in its fixed order.
    pub const ALL: [Self; 7] = [
        Self::One(Color::White),
        Self::One(Color::Blue),
        Self::One(Color::Black),
        Self::One(Color::Red),
        Self::One(Color::Green),
        Self::Many,
        Self::None,
    ];

    /// Where a card belongs. A card is what its mana cost makes it.
    #[must_use]
    pub fn of(card: CardIndex) -> Self {
        let colors = facts(card).colors;
        let mut letters = colors.chars();
        match (letters.next(), letters.next()) {
            (None, _) => Self::None,
            (Some(_), Some(_)) => Self::Many,
            (Some(letter), None) => Self::ALL
                .into_iter()
                .find(|hue| matches!(hue, Self::One(color) if color.symbol() == letter))
                .unwrap_or(Self::None),
        }
    }

    /// Its place in [`Self::ALL`].
    #[must_use]
    pub fn place(self) -> usize {
        Self::ALL.iter().position(|hue| *hue == self).unwrap_or(6)
    }
}

struct Facts {
    colors: String,
    value: usize,
    land: bool,
    creature: bool,
    name: &'static str,
}

fn facts(card: CardIndex) -> Facts {
    let def = baylee_cards::by_index(card);
    let face = def.and_then(|def| def.faces.first());
    Facts {
        colors: face.map_or_default(|face| letters(face.mana_cost.colors())),
        value: face.map_or(0, |face| face.mana_cost.cmc() as usize),
        land: face.is_some_and(|face| face.types.contains(TypeSet::LAND)),
        creature: face.is_some_and(|face| face.types.contains(TypeSet::CREATURE)),
        name: def.map_or("", |def| def.name()),
    }
}

/// How the list of picks is put in order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Order {
    /// By colour, then mana value.
    #[default]
    Colour,
    /// By mana value, then colour.
    Curve,
    /// The newest pick first.
    Picked,
}

/// What a group of rows has in common.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shelf {
    /// A colour.
    Hue(Hue),
    /// A mana value, the last one standing for all above it.
    Value(usize),
    /// Lands, which a curve has no place for.
    Lands,
    /// Nothing: the picks as they came.
    All,
}

/// Rows that belong together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    /// What they have in common.
    pub shelf: Shelf,
    /// Cards and how many of each.
    pub rows: Vec<(CardIndex, usize)>,
}

impl Group {
    /// Cards in the group, copies counted.
    #[must_use]
    pub fn cards(&self) -> usize {
        self.rows.iter().map(|(_, copies)| copies).sum()
    }
}

/// The highest mana value with a bar of its own; it holds all above it too.
pub const CURVE_END: usize = 6;

/// What a pool holds, counted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    /// Cards by colour, as [`Hue::ALL`] orders them.
    pub hues: [usize; 7],
    /// Cards that are no lands, by mana value.
    pub curve: [usize; CURVE_END + 1],
    /// Creatures.
    pub creatures: usize,
    /// Neither creatures nor lands.
    pub other: usize,
    /// Lands.
    pub lands: usize,
}

impl Counts {
    /// Counts `cards`.
    #[must_use]
    pub fn of(cards: &[CardIndex]) -> Self {
        let mut counts = Self::default();
        for &card in cards {
            let facts = facts(card);
            counts.hues[Hue::of(card).place()] += 1;
            if facts.land {
                counts.lands += 1;
                continue;
            }
            counts.curve[facts.value.min(CURVE_END)] += 1;
            if facts.creature {
                counts.creatures += 1;
            } else {
                counts.other += 1;
            }
        }
        counts
    }
}

/// `pool` in groups, `pool` being in the order it was picked.
#[must_use]
pub fn groups(pool: &[CardIndex], order: Order) -> Vec<Group> {
    if order == Order::Picked {
        let rows: Vec<_> = pool.iter().rev().map(|&card| (card, 1)).collect();
        return if rows.is_empty() {
            Vec::new()
        } else {
            vec![Group {
                shelf: Shelf::All,
                rows,
            }]
        };
    }
    let mut rows: Vec<(CardIndex, usize)> = Vec::new();
    for &card in pool {
        match rows.iter_mut().find(|(held, _)| *held == card) {
            Some((_, copies)) => *copies += 1,
            None => rows.push((card, 1)),
        }
    }
    let mut keyed: Vec<_> = rows
        .into_iter()
        .map(|(card, copies)| {
            let facts = facts(card);
            let (hue, value) = (Hue::of(card), facts.value.min(CURVE_END));
            let (shelf, first, second) = match order {
                Order::Curve if facts.land => (Shelf::Lands, CURVE_END + 1, hue.place()),
                Order::Curve => (Shelf::Value(value), value, hue.place()),
                _ => (Shelf::Hue(hue), hue.place(), facts.value),
            };
            ((first, second, facts.name), shelf, (card, copies))
        })
        .collect();
    keyed.sort_by_key(|(key, ..)| *key);
    let mut groups: Vec<Group> = Vec::new();
    for (_, shelf, row) in keyed {
        match groups.last_mut().filter(|group| group.shelf == shelf) {
            Some(group) => group.rows.push(row),
            None => groups.push(Group {
                shelf,
                rows: vec![row],
            }),
        }
    }
    groups
}

#[cfg(test)]
mod tests;
