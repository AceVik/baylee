//! A few cards laid side by side, to be read against each other.
//!
//! The player asks for it, names a first card and a second, and with the
//! second the comparison stands in the list's place. One more is named the
//! same way. It chooses nothing: a card in it is taken like one in the list.

use super::{
    BrowseRow, BrowseZone, Browser, Interaction, Names, ObjectId, PlayerView, sides, spot::Spot,
};

/// The most cards that stand side by side.
pub const MOST: usize = 4;
/// The most of them on a phone.
pub const MOST_ON_A_PHONE: usize = 2;

/// The cards being compared, and whether the next one is being named.
#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct Compare {
    cards: Vec<ObjectId>,
    gathers: bool,
}

impl Compare {
    /// The comparison has replaced the list.
    #[must_use]
    pub const fn stands(&self) -> bool {
        !self.gathers && self.cards.len() > 1
    }
}

impl Browser {
    /// Space for the two layouts. A change of width never changes an answer.
    pub fn fit_lists(&mut self, phone: bool, single: bool) {
        self.narrow = phone || single;
        self.phone = phone;
        if self.compare.cards.len() >= self.compare_limit() {
            self.compare.cards.truncate(self.compare_limit());
            self.compare.gathers = false;
            self.keep_focus();
        }
    }

    /// Maximum number of cards that fit on this display.
    #[must_use]
    pub const fn compare_limit(&self) -> usize {
        if self.phone { MOST_ON_A_PHONE } else { MOST }
    }

    /// Only a face this seat sees in a pile counts. A borrowed picture on a
    /// stack ability or an administrator's extra view grants no such right.
    #[must_use]
    pub fn can_read(&self, view: &PlayerView, id: ObjectId) -> bool {
        self.zones(view).into_iter().any(|zone| {
            sides::in_pile(view, zone, id)
                && (matches!(zone, BrowseZone::ShownHand(_))
                    || view.object(id).is_some_and(|o| {
                        !o.status.is_face_down() && (o.card.is_some() || o.token.is_some())
                    }))
        })
    }

    /// The button and the shortcut have the same offer. Once gathering,
    /// the way out stays even if a filter hides the entire list.
    #[must_use]
    pub fn offers_compare(
        &self,
        view: &PlayerView,
        interaction: Option<&Interaction>,
        listed: impl IntoIterator<Item = ObjectId>,
    ) -> bool {
        if interaction.is_some_and(Interaction::is_ordering)
            || self.compact_targets(view, interaction)
        {
            return false;
        }
        let mut first = None;
        self.gathers()
            || self.compares()
            || listed
                .into_iter()
                .any(|id| self.can_read(view, id) && *first.get_or_insert(id) != id)
    }

    /// Begins a comparison, or ends the one there is.
    pub fn toggle_compare(&mut self) {
        self.stop_typing();
        if !self.end_compare() {
            self.compare.gathers = true;
        }
    }

    /// A press while gathering names a card and never takes it.
    pub fn compare_card(&mut self, view: &PlayerView, card: ObjectId) {
        if !self.gathers() || !self.can_read(view, card) {
            return;
        }
        if self.compared().contains(&card) {
            self.remove_compared(card);
        } else if self.compared().len() < self.compare_limit() {
            self.compare.cards.push(card);
            self.compare.gathers = self.compared().len() < 2;
            self.stand_on(Spot::Row(card));
        }
    }

    /// Takes one card out. With one left, ask for its neighbour again.
    pub fn remove_compared(&mut self, card: ObjectId) {
        if !self.compared().contains(&card) {
            return;
        }
        self.compare.cards.retain(|id| *id != card);
        self.compare.gathers = self.compared().len() < 2;
        self.keep_focus();
    }

    fn keep_focus(&mut self) {
        if let Some(Spot::Row(card)) = self.spot
            && !self.compared().contains(&card)
        {
            self.spot = self.compared().first().copied().map(Spot::Row);
        }
    }

    /// Back to the list for one more card.
    pub fn compare_further(&mut self) {
        if self.compares() && self.compared().len() < self.compare_limit() {
            self.stop_typing();
            self.compare.gathers = true;
        }
    }

    /// Ends the comparison. Whether there was one.
    pub fn end_compare(&mut self) -> bool {
        let was = self.gathers() || self.compares();
        self.compare = Compare::default();
        was
    }

    /// Whether the next card pressed is laid into the comparison.
    #[must_use]
    pub const fn gathers(&self) -> bool {
        self.compare.gathers
    }

    /// Whether the comparison stands in the list's place.
    #[must_use]
    pub const fn compares(&self) -> bool {
        self.compare.stands()
    }

    /// The cards named so far.
    #[must_use]
    pub fn compared(&self) -> &[ObjectId] {
        &self.compare.cards
    }

    /// All of it, for what redraws when it moves.
    #[must_use]
    pub const fn comparison(&self) -> &Compare {
        &self.compare
    }

    /// The compared cards as rows, in the order they were named, whatever the
    /// list is showing.
    #[must_use]
    pub fn compared_rows(
        &self,
        view: &PlayerView,
        interaction: Option<&Interaction>,
        names: Names<'_>,
    ) -> Vec<BrowseRow> {
        let mut rows = self.rows_of(self.compared(), view, None, names);
        rows.retain(|row| row.secret.is_none() && self.can_read(view, row.id));
        if let Some(it) = interaction.filter(|it| it.is_mine()) {
            for row in &mut rows {
                row.standing.selectable = it.selectable().contains(&row.id);
                row.standing.selected = it.is_selected(row.id);
                row.symbols = it.symbols_of(row.id);
            }
        }
        rows
    }

    /// Lets go of cards that lie in none of the piles any more. A card that
    /// went somewhere else is another one there (CR 400.7).
    pub(super) fn compare_what_is_there(&mut self, view: &PlayerView) {
        if self.compare.cards.is_empty() {
            return;
        }
        let mut cards = std::mem::take(&mut self.compare.cards);
        let had = cards.len();
        cards.retain(|card| self.can_read(view, *card));
        self.compare.cards = cards;
        if self.compared().len() < had {
            self.keep_focus();
            if self.compared().len() < 2 {
                self.end_compare();
            }
        }
    }
}
