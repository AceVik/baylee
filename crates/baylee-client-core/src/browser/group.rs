//! The list as it is read: equal cards on one line, and the lines under
//! headings that say what they have in common.
//!
//! [`Browser::rows`] answers which cards are listed and in what order; this
//! lays them out. A heading stands only where there is more than one to tell
//! apart. In a question what may be taken stands first and what may not
//! stands last, folded where it is long; while looking, the piles are the
//! headings, or what the list is sorted by.

use super::zone::objects_in;
use super::{
    BrowseRow, BrowseZone, Browser, Interaction, Names, ObjectId, Opening, PlayerView,
    PublicObject, SortKey,
};
use crate::deckbuilder::Group as CardGroup;
use baylee_core::types::TypeSet;
use baylee_engine::choice::Pending;
use std::collections::HashMap;

/// How many lines a block needs before its kinds or costs are headings of
/// their own. Fewer are read at a glance.
const SPLIT_FROM: usize = 8;

/// How many cards nobody can take are listed without being asked for.
const FOLD_OVER: usize = 6;

/// What stands over a run of lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Heading {
    /// Cards this source found before.
    Often,
    /// What the question offers.
    Offered,
    /// What the question does not offer.
    Others,
    /// The question asks for a card and none here is one it offers.
    Nothing,
    /// The cards of one pile.
    Pile(BrowseZone),
    /// The cards of one kind.
    Kind(CardGroup),
    /// The cards of one mana value.
    Cost(u32),
}

/// One line of the list: a card, or several that are the same to whoever
/// reads them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// The first of them, which the line is drawn from and named by. It says
    /// it is selected when any of them is.
    pub row: BrowseRow,
    /// Every copy, that one included.
    pub copies: Vec<ObjectId>,
    /// How many of them the answer holds.
    pub taken: usize,
}

/// A run of lines and what stands over it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    /// What they have in common, where there is anything to tell apart.
    pub heading: Option<Heading>,
    /// How many cards it holds, folded or not.
    pub cards: usize,
    /// Whether a press on its heading folds it, and whether it is folded.
    pub folded: Option<bool>,
    /// What is drawn: nothing while it is folded.
    pub lines: Vec<Line>,
}

impl Browser {
    /// The list as it is drawn.
    #[must_use]
    pub fn groups(
        &self,
        view: &PlayerView,
        interaction: Option<&Interaction>,
        names: Names<'_>,
    ) -> Vec<Group> {
        self.grouped(self.rows(view, interaction, names), view, interaction)
    }

    /// [`Self::groups`] of rows already derived.
    #[must_use]
    pub fn grouped(
        &self,
        rows: Vec<BrowseRow>,
        view: &PlayerView,
        interaction: Option<&Interaction>,
    ) -> Vec<Group> {
        let mine = interaction.filter(|it| it.is_mine());
        // Places are what an arrangement is about: nothing is put together
        // and nothing moved.
        if mine.is_some_and(|it| it.arrangement().is_some()) {
            return whole(None, rows.into_iter().map(Line::of).collect());
        }
        let lines = if self.sort == SortKey::Place || self.gathers() {
            rows.into_iter().map(Line::of).collect()
        } else {
            self.stacked(rows, view)
        };
        let asked = mine.filter(|_| {
            self.open == Opening::ForChoice
                && !self.looks_away()
                && !self
                    .peek
                    .is_some_and(|peek| lines.iter().all(|line| line.row.zone == peek))
        });
        let Some(asked) = asked else {
            return self.parted(lines, None);
        };
        if asked.selectable().is_empty() {
            let wants = matches!(asked.pending(), Pending::ChooseCards { max, .. } if *max > 0);
            return if wants {
                whole(Some(Heading::Nothing), lines)
            } else {
                self.parted(lines, None)
            };
        }
        self.answered(lines)
    }

    /// The blocks of a question: taken often before, offered, not offered.
    fn answered(&self, lines: Vec<Line>) -> Vec<Group> {
        let (often, lines): (Vec<_>, Vec<_>) =
            lines.into_iter().partition(|line| line.row.often.is_some());
        let (offered, others): (Vec<_>, Vec<_>) = lines
            .into_iter()
            .partition(|line| line.row.standing.selectable);
        let mut out = whole(Some(Heading::Often), often);
        let told_apart = !out.is_empty() || !others.is_empty();
        out.extend(self.parted(offered, told_apart.then_some(Heading::Offered)));
        for group in whole(Some(Heading::Others), others) {
            let long = group.cards > FOLD_OVER;
            let folded = long && !self.others_shown;
            out.push(Group {
                folded: long.then_some(folded),
                lines: if folded { Vec::new() } else { group.lines },
                ..group
            });
        }
        out
    }

    /// One block under the headings of its piles, or of what it is sorted by
    /// where it is long; under `or` where neither tells anything apart.
    fn parted(&self, lines: Vec<Line>, or: Option<Heading>) -> Vec<Group> {
        let several = |of: &dyn Fn(&BrowseRow) -> Heading| {
            lines
                .windows(2)
                .any(|pair| of(&pair[0].row) != of(&pair[1].row))
        };
        let pile = |row: &BrowseRow| Heading::Pile(row.zone);
        let kind = |row: &BrowseRow| Heading::Kind(kind_of(row.types));
        let cost = |row: &BrowseRow| Heading::Cost(row.mana_value);
        let of: Option<&dyn Fn(&BrowseRow) -> Heading> = if several(&pile) {
            Some(&pile)
        } else if lines.len() < SPLIT_FROM {
            None
        } else {
            match self.sort {
                SortKey::Type if several(&kind) => Some(&kind),
                SortKey::ManaValue if several(&cost) => Some(&cost),
                _ => None,
            }
        };
        let Some(of) = of else {
            return whole(or, lines);
        };
        let mut out: Vec<Group> = Vec::new();
        for line in lines {
            let heading = of(&line.row);
            match out
                .last_mut()
                .filter(|group| group.heading == Some(heading))
            {
                Some(group) => {
                    group.cards += line.copies.len();
                    group.lines.push(line);
                }
                None => out.extend(whole(Some(heading), vec![line])),
            }
        }
        out
    }

    /// How the list is cut before anything is typed: the lines of each block,
    /// and whether a heading stands over it.
    #[must_use]
    pub fn blocks(
        &self,
        view: &PlayerView,
        interaction: Option<&Interaction>,
    ) -> Vec<(usize, bool)> {
        let mut all = self.clone();
        all.search.field.clear();
        all.groups(view, interaction, Names::projected())
            .iter()
            .map(|group| (group.lines.len(), group.heading.is_some()))
            .collect()
    }

    /// Shows the cards the question does not offer, or folds them again.
    pub const fn show_others(&mut self) {
        self.others_shown = !self.others_shown;
    }

    /// Whether the cards the question does not offer are unfolded.
    #[must_use]
    pub const fn others_shown(&self) -> bool {
        self.others_shown
    }

    /// Every card that stands on one line with `id`, that one included,
    /// whatever the search box holds.
    #[must_use]
    pub fn copies(
        &self,
        view: &PlayerView,
        interaction: Option<&Interaction>,
        id: ObjectId,
    ) -> Vec<ObjectId> {
        if self.compares() && self.compared().contains(&id) {
            return vec![id];
        }
        let mut all = self.clone();
        all.search.field.clear();
        all.others_shown = true;
        all.groups(view, interaction, Names::projected())
            .into_iter()
            .flat_map(|group| group.lines)
            .map(|line| line.copies)
            .find(|copies| copies.contains(&id))
            .unwrap_or_else(|| vec![id])
    }

    /// Puts equal cards on the line of the first of them.
    fn stacked(&self, rows: Vec<BrowseRow>, view: &PlayerView) -> Vec<Line> {
        let mut plain: HashMap<ObjectId, PublicObject> = HashMap::new();
        for zone in self.zones(view) {
            for object in objects_in(view, zone).iter().filter(|o| o.card.is_some()) {
                plain
                    .entry(object.id)
                    .or_insert_with(|| any_copy_of(object));
            }
        }
        let same = |a: &BrowseRow, b: &BrowseRow| {
            a.zone == b.zone
                && a.standing.selectable == b.standing.selectable
                && a.symbols == b.symbols
                && plain
                    .get(&a.id)
                    .is_some_and(|it| plain.get(&b.id) == Some(it))
                && exiled_with(view, a.id) == exiled_with(view, b.id)
        };
        let mut out: Vec<Line> = Vec::with_capacity(rows.len());
        // By name first: only a card's own copies are compared in full.
        let mut named: HashMap<String, Vec<usize>> = HashMap::new();
        for row in rows {
            let at = named.entry(row.name.clone()).or_default();
            if let Some(line) = at.iter().copied().find(|line| same(&out[*line].row, &row)) {
                out[line].joins(&row);
            } else {
                at.push(out.len());
                out.push(Line::of(row));
            }
        }
        out
    }
}

impl Line {
    /// A line of one card.
    #[must_use]
    pub fn of(row: BrowseRow) -> Self {
        Self {
            copies: vec![row.id],
            taken: usize::from(row.standing.selected),
            row,
        }
    }

    fn joins(&mut self, row: &BrowseRow) {
        self.copies.push(row.id);
        self.taken += usize::from(row.standing.selected);
        self.row.standing.selected |= row.standing.selected;
        self.row.standing.focused |= row.standing.focused;
        self.row.often = self.row.often.max(row.often);
    }
}

/// `lines` under one heading, or no group where there are none.
fn whole(heading: Option<Heading>, lines: Vec<Line>) -> Vec<Group> {
    if lines.is_empty() {
        return Vec::new();
    }
    vec![Group {
        heading,
        cards: lines.iter().map(|line| line.copies.len()).sum(),
        folded: None,
        lines,
    }]
}

/// A card without what tells two copies of it apart: which one it is and
/// which printing of it.
fn any_copy_of(object: &PublicObject) -> PublicObject {
    let mut plain = object.clone();
    plain.id = ObjectId::new(0, 0);
    if let Some(card) = &mut plain.card {
        card.print = baylee_core::ids::PrintRef::new(0);
    }
    plain
}

/// The permanent that holds the exiled card `id`.
#[must_use]
pub fn exiled_with(view: &PlayerView, id: ObjectId) -> Option<ObjectId> {
    view.battlefield
        .iter()
        .find(|host| host.linked_exile.contains(&id))
        .map(|host| host.id)
}

/// The kind a card is listed under: one, though it may be several, and the
/// one a deck list files it under ([`crate::deckbuilder::PoolCard::group`]).
#[must_use]
pub fn kind_of(types: TypeSet) -> CardGroup {
    [
        (TypeSet::LAND, CardGroup::Land),
        (TypeSet::CREATURE, CardGroup::Creature),
        (TypeSet::PLANESWALKER, CardGroup::Planeswalker),
        (TypeSet::INSTANT, CardGroup::Instant),
        (TypeSet::SORCERY, CardGroup::Sorcery),
        (TypeSet::ARTIFACT, CardGroup::Artifact),
        (TypeSet::ENCHANTMENT, CardGroup::Enchantment),
        (TypeSet::BATTLE, CardGroup::Battle),
    ]
    .into_iter()
    .find(|(kind, _)| types.contains(*kind))
    .map_or(CardGroup::Other, |(_, group)| group)
}
