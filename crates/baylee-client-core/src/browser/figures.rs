//! What a pile holds, counted: its kinds, its curve, its colours, its
//! creatures, and what the rules ask of a graveyard.
//!
//! Everything here is counting what the player may see, so it is the same at
//! every table. The own library is counted from the player's own list
//! ([`odds`]) and never from what the host holds.

pub mod gauges;
pub mod odds;

use super::group::kind_of;
use super::zone::objects_in;
use super::{BrowseRow, Browser, Interaction, Names, ObjectId, PlayerView, PublicObject};
use crate::deckbuilder::Group as Kind;
use baylee_core::color::Color;
use baylee_core::types::TypeSet;
use std::collections::HashMap;

/// Under this many cards a sentence says all there is to say.
pub const SENTENCE: usize = 5;

/// How many cards with a cost make a curve worth drawing.
const CURVE_FROM: usize = 4;

/// The columns of a curve: 0 to 6, and 7 with everything over it.
pub const COLUMNS: usize = 8;

/// How many own turns the statistics look ahead when they are opened.
const AHEAD: u8 = 5;

/// The furthest they look.
const FURTHEST: u8 = 20;

/// What colour cards are counted under.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Shade {
    /// One colour alone.
    One(Color),
    /// Several.
    Many,
    /// None.
    Colourless,
}

/// The creatures of a pile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Creatures {
    /// How many.
    pub count: usize,
    /// The power of all of them.
    pub power: i32,
    /// The largest, by power and then by toughness.
    pub largest: ObjectId,
    /// Its power and its toughness.
    pub size: (i32, i32),
}

/// A pile, counted.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Figures {
    /// Every card, one nobody may name included.
    pub cards: usize,
    /// How many of each kind, the most first.
    pub kinds: Vec<(Kind, usize)>,
    /// The mana values of everything but lands, lowest first.
    pub costs: Vec<u32>,
    /// How many cards of each mana value, where that says something.
    pub curve: Option<[usize; COLUMNS]>,
    /// How many cards of each colour, in the colours' own order. No lands.
    pub shades: Vec<(Shade, usize)>,
    /// The creatures, where there is one with a power.
    pub creatures: Option<Creatures>,
}

impl Figures {
    /// Counts `rows`. A card nobody may name counts as a card and as nothing
    /// else.
    #[must_use]
    pub fn of(rows: &[BrowseRow], view: &PlayerView) -> Self {
        let known: Vec<&BrowseRow> = rows.iter().filter(|row| !row.types.is_empty()).collect();
        let mut kinds: Vec<(Kind, usize)> = Vec::new();
        for row in &known {
            let kind = kind_of(row.types);
            match kinds.iter_mut().find(|(it, _)| *it == kind) {
                Some((_, cards)) => *cards += 1,
                None => kinds.push((kind, 1)),
            }
        }
        kinds.sort_by_key(|(_, cards)| std::cmp::Reverse(*cards));
        let mut costs: Vec<u32> = known
            .iter()
            .filter(|row| !row.types.contains(TypeSet::LAND))
            .map(|row| row.mana_value)
            .collect();
        costs.sort_unstable();
        let curve = (costs.len() >= CURVE_FROM).then(|| {
            let mut curve = [0; COLUMNS];
            for cost in &costs {
                curve[(*cost as usize).min(COLUMNS - 1)] += 1;
            }
            curve
        });
        Self {
            cards: rows.len(),
            kinds,
            curve,
            costs,
            shades: shades(&known),
            creatures: creatures(&known, view),
        }
    }

    /// Whether a sentence says all of it.
    #[must_use]
    pub const fn is_few(&self) -> bool {
        self.cards < SENTENCE
    }
}

fn shades(rows: &[&BrowseRow]) -> Vec<(Shade, usize)> {
    let shade = |row: &BrowseRow| {
        let mut colours = row.colors.iter();
        match (colours.next(), colours.next()) {
            (None, _) => Shade::Colourless,
            (Some(one), None) => Shade::One(one),
            _ => Shade::Many,
        }
    };
    // A land has no colour, and says nothing about the deck's.
    let spells = || rows.iter().filter(|row| !row.types.contains(TypeSet::LAND));
    Color::ALL
        .into_iter()
        .map(Shade::One)
        .chain([Shade::Many, Shade::Colourless])
        .map(|it| (it, spells().filter(|row| shade(row) == it).count()))
        .filter(|(_, cards)| *cards > 0)
        .collect()
}

fn creatures(rows: &[&BrowseRow], view: &PlayerView) -> Option<Creatures> {
    let mut objects: HashMap<ObjectId, &PublicObject> = HashMap::new();
    let mut read = Vec::new();
    for row in rows {
        if !read.contains(&row.zone) {
            read.push(row.zone);
            objects.extend(objects_in(view, row.zone).iter().map(|it| (it.id, it)));
        }
    }
    let sizes: Vec<(ObjectId, i32, i32)> = rows
        .iter()
        .filter(|row| row.types.contains(TypeSet::CREATURE))
        .filter_map(|row| {
            let object = objects.get(&row.id)?;
            Some((
                row.id,
                i32::from(object.power?),
                i32::from(object.toughness?),
            ))
        })
        .collect();
    let (largest, power, toughness) = sizes
        .iter()
        .copied()
        // The first of several equal ones, as the list has them.
        .rev()
        .max_by_key(|(_, power, toughness)| (*power, *toughness))?;
    Some(Creatures {
        count: sizes.len(),
        power: sizes.iter().map(|(_, power, _)| *power).sum(),
        largest,
        size: (power, toughness),
    })
}

impl Browser {
    /// How many own turns the statistics look ahead, while they are open.
    #[must_use]
    pub const fn figures(&self) -> Option<u8> {
        self.figures
    }

    /// Opens the statistics, or shuts them.
    pub fn toggle_figures(&mut self) {
        self.figures = match self.figures {
            Some(_) => None,
            None => Some(AHEAD),
        };
        // It and the assistant share one place.
        if self.figures.is_some() {
            self.close_helper();
        }
    }

    /// Shuts what stands beside the list.
    pub fn close_aside(&mut self) {
        self.figures = None;
        self.close_helper();
    }

    /// Whether something stands beside the list.
    #[must_use]
    pub const fn has_aside(&self) -> bool {
        self.figures.is_some() || self.helper().is_some()
    }

    /// Looks one own turn further ahead, or one less far.
    pub fn look_ahead(&mut self, later: bool) {
        self.figures = self.figures.map(|turns| {
            if later {
                turns.saturating_add(1).min(FURTHEST)
            } else {
                turns.saturating_sub(1).max(1)
            }
        });
    }

    /// The card a player pressed or stands on: the statistics count its
    /// chances.
    #[must_use]
    pub fn pointed_out(&self) -> Option<ObjectId> {
        match self.spot {
            Some(super::spot::Spot::Row(card)) => Some(card),
            _ => self.pointed,
        }
    }

    /// Points out a card.
    pub const fn point_out(&mut self, card: ObjectId) {
        self.pointed = Some(card);
    }

    /// What is listed, counted with nothing typed: a filter is for finding a
    /// card, and a count that moved with it would count the filter.
    #[must_use]
    pub fn counted(
        &self,
        view: &PlayerView,
        interaction: Option<&Interaction>,
        names: Names<'_>,
    ) -> Figures {
        let mut all = self.clone();
        all.search.field.clear();
        let mut rows = all.rows(view, interaction, names);
        if self.sides().is_some()
            && let Some(pile) = self.pointed_pile(view)
        {
            rows.retain(|row| row.zone == pile);
        }
        Figures::of(&rows, view)
    }
}
