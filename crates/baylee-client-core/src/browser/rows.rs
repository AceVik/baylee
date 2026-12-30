//! The rows the panel draws, derived from the view and the question.

use super::row::{row_art, shows};
use super::zone::objects_in;
use super::{
    BrowseRow, BrowseZone, Browser, Interaction, Names, ObjectId, Opening, PlayerView, RowMarks,
    RowStanding, shown_hands,
};
use crate::images::{ArtSize, ImageKey};
use baylee_core::types::SupertypeSet;

/// The most cards that are shown large at first: so many are read as cards,
/// and more of them as a list.
pub const FEW: usize = 8;

/// The most cards found before that stand first in a search.
const OFTEN: usize = 3;

impl Browser {
    /// The rows to draw, in tab order and then in each zone's own order.
    ///
    /// Pass `None` for the interaction to browse with no question pending —
    /// what tapping a pile does. Nothing is selectable then, which is
    /// the honest answer: there is nothing to select *for*.
    ///
    /// `names` is the seam [`Names`] documents; [`Names::projected`] is what
    /// a caller with no card text brings.
    #[must_use]
    pub fn rows(
        &self,
        view: &PlayerView,
        interaction: Option<&Interaction>,
        names: Names<'_>,
    ) -> Vec<BrowseRow> {
        let mine = interaction.filter(|it| it.is_mine());
        // Parsed here and not held beside the box, which is the opposite of
        // what `DeckBuilder` does and for a measured reason: this runs once
        // per frame and then asks the query about each of a zone's objects,
        // where the builder asks it about 1365 pool cards per keystroke. One
        // parse of one short line per frame is not worth a second field that
        // could disagree with the string it came from.
        let query = crate::cardquery::parse(self.search.field.text().trim());
        let mut out = Vec::new();
        for zone in self.zones(view) {
            if !self.shows(zone) {
                continue;
            }
            if let Some(rows) = self.hidden_rows(zone, &query, names) {
                out.extend(rows);
                continue;
            }
            out.extend(shown_hands::rows(
                view,
                zone,
                mine.filter(|_| self.peek != Some(zone)),
                &query,
                self.open,
                names,
            ));
            let rest = self.lists_the_rest(zone, view, mine);
            for object in objects_in(view, zone) {
                // The engine's explicit offer remains the selection authority.
                let selectable = mine.is_some_and(|it| it.selectable().contains(&object.id));
                if !selectable && !rest {
                    continue;
                }
                if let Some(row) = self.turned_up(object, zone, &query, names) {
                    out.extend(row);
                    continue;
                }
                let shown = (names.shown)(object).unwrap_or_else(|| object.name.to_string());
                // Both names are in the facts, because they are two ways of
                // naming the same card and a player knows the one they
                // learned it under. The projection is also the only name a
                // *token* has.
                let marks = RowMarks {
                    basic: object.supertypes.contains(SupertypeSet::BASIC),
                    castable: (names.castable)(object.id),
                    fresh: (names.fresh)(zone, object.id),
                };
                let selected = mine.is_some_and(|it| it.is_selected(object.id));
                if !query.is_anything()
                    && !shows(&query, object, &shown, (marks, selected), names.surface())
                {
                    continue;
                }
                out.push(BrowseRow {
                    id: object.id,
                    name: shown,
                    // Resolve art for cards, tokens, emblems, copies, and stack
                    // abilities (which carry no card of their own and borrow
                    // their token/source/rules card's picture, report 01a23111).
                    art: row_art(object, view, names.registry),
                    zone,
                    standing: RowStanding {
                        selectable,
                        selected,
                        focused: mine
                            .and_then(crate::interaction::Interaction::aim)
                            .is_some_and(|pick| {
                                pick == crate::interaction::Pick::Object(object.id)
                            }),
                    },
                    place: mine.and_then(|it| it.arrange_place(object.id)),
                    pile: mine
                        .and_then(crate::interaction::Interaction::arrangement)
                        .and_then(|a| a.slot(object.id))
                        .map(|(row, _)| row),
                    mana_value: object.mana_value,
                    types: object.types,
                    colors: object.colors,
                    token: object.token.is_some(),
                    marks,
                    time: crate::suspended::time_of(object),
                    symbols: mine.and_then(|it| it.symbols_of(object.id)),
                    often: None,
                    secret: None,
                });
            }
        }
        // A question about cards still in this seat's own hand — Library of
        // Leng's (`ArrangePrompt::DiscardToLibrary`: the cards an effect is
        // making it discard) — deals them from a zone no tab lists. They are
        // drawn here, whatever the tabs, as the cards the question is about:
        // otherwise its piles count cards nobody can see, and with two
        // different cards nobody can tell which went on top.
        if let Some(it) = mine
            && let Some(arrangement) = it.arrangement()
        {
            let drawn: Vec<ObjectId> = out.iter().map(|row| row.id).collect();
            out.extend(Self::hand_rows(view, it, arrangement, &drawn));
            out.extend(Self::trigger_rows(view, it));
        }
        // An arrangement is read in its own order and in no other: the
        // number on a card and where the card stands have to agree, or a
        // player moving one card watches the numbers shuffle under tiles
        // that stay put — and a sort by name would be a second answer drawn
        // over the one being built. Row by row, then place by place within
        // the row, which is also what keeps a graveyard pile, whose cards
        // carry no number, in the order they were put there. Stable, so
        // every row the arrangement does not hold keeps the zone's order
        // behind the ones it does.
        if let Some(arrangement) = mine.and_then(crate::interaction::Interaction::arrangement) {
            let rows = arrangement.rows();
            out.sort_by_key(|row| {
                arrangement
                    .slot(row.id)
                    .map_or((usize::MAX, 0), |(at, place)| {
                        (
                            rows.iter().position(|r| *r == at).unwrap_or(usize::MAX),
                            place,
                        )
                    })
            });
            return out;
        }
        self.arrange(&mut out);
        self.lift_the_often(&mut out);
        self.mark_the_spot(&mut out);
        out
    }

    /// The row the keyboard stands on, where it was walked there. A
    /// question's list has none before that: its own aim walks the offer and
    /// not the list, and would mark a row in the middle of it.
    fn mark_the_spot(&self, rows: &mut [BrowseRow]) {
        let at = match self.spot() {
            Some(super::spot::Spot::Row(at)) => Some(at),
            _ if self.open == Opening::ForChoice => None,
            _ => return,
        };
        for row in rows {
            row.standing.focused = Some(row.id) == at;
        }
    }

    /// The cards the answer holds, in the order they were taken, whatever
    /// the list is showing.
    #[must_use]
    pub fn taken(
        &self,
        view: &PlayerView,
        interaction: &Interaction,
        names: Names<'_>,
    ) -> Vec<BrowseRow> {
        let picked: Vec<ObjectId> = interaction.selected().collect();
        self.rows_of(&picked, view, Some(interaction), names)
    }

    /// The rows of `cards`, in that order, whatever the list is showing.
    pub(super) fn rows_of(
        &self,
        cards: &[ObjectId],
        view: &PlayerView,
        interaction: Option<&Interaction>,
        names: Names<'_>,
    ) -> Vec<BrowseRow> {
        if cards.is_empty() {
            return Vec::new();
        }
        let mut all = self.clone();
        all.search.field.clear();
        all.tabs.clear();
        all.peek = None;
        let mut rows = all.rows(view, interaction, names);
        rows.retain(|row| cards.contains(&row.id));
        rows.sort_by_key(|row| cards.iter().position(|id| *id == row.id));
        rows.dedup_by_key(|row| row.id);
        rows
    }

    /// Names the cards that stand first in this search, and how often each
    /// was found before. Empty for every other question. Only the first
    /// [`OFTEN`] do: more of them would be a second list before the list.
    pub fn remember(&mut self, mut often: Vec<(ObjectId, u16)>) {
        often.truncate(OFTEN);
        self.often = often;
    }

    /// What [`Self::remember`] was told last.
    #[must_use]
    pub fn often(&self) -> &[(ObjectId, u16)] {
        &self.often
    }

    /// Puts the cards found often before ahead of the list, in their own
    /// order. Only a card the question offers is one: what was remembered for
    /// the last search says nothing about this one.
    fn lift_the_often(&self, rows: &mut [BrowseRow]) {
        if self.often.is_empty() {
            return;
        }
        let place = |row: &BrowseRow| {
            self.often
                .iter()
                .position(|(id, _)| *id == row.id && row.standing.selectable)
        };
        for row in rows.iter_mut() {
            row.often = place(row).map(|at| self.often[at].1);
        }
        rows.sort_by_key(|row| place(row).unwrap_or(usize::MAX));
    }

    /// The zone tab's count, before the text filter: every card in the pile,
    /// whether a question offers it or not.
    #[must_use]
    pub fn tab_count(&self, zone: BrowseZone, view: &PlayerView) -> usize {
        self.hidden_count(zone)
            .unwrap_or_else(|| zone.count_in(view))
    }

    /// How many cards the list holds before anything is typed, up to `most`.
    #[must_use]
    pub fn lists_at_most(
        &self,
        most: usize,
        view: &PlayerView,
        interaction: Option<&Interaction>,
    ) -> bool {
        // Counted by pile first: a library is not read to learn that it is
        // long.
        let piles: usize = self
            .zones(view)
            .into_iter()
            .filter(|zone| self.shows(*zone))
            .map(|zone| match zone {
                BrowseZone::Battlefield | BrowseZone::Stack => 0,
                _ => self.tab_count(zone, view),
            })
            .sum();
        if piles > most {
            return false;
        }
        let mut all = self.clone();
        all.search.field.clear();
        let listed = all.rows(view, interaction, Names::projected()).len();
        (1..=most).contains(&listed)
    }

    /// Whether a question's list shows the cards of `zone` it does not offer.
    /// It does for every pile it takes a card from, and for the cards shown:
    /// what may not be taken is read beside what may. The table and the stack
    /// are no piles, and what else lies there is seen there. A question for a
    /// target names its cards on the table as well, and lists only those.
    fn lists_the_rest(
        &self,
        zone: BrowseZone,
        view: &PlayerView,
        interaction: Option<&Interaction>,
    ) -> bool {
        if self.open != Opening::ForChoice || self.peek == Some(zone) || interaction.is_none() {
            return true;
        }
        let aims = interaction.is_some_and(|it| {
            matches!(
                it.pending(),
                baylee_engine::choice::Pending::ChooseTargets { .. }
            )
        });
        match zone {
            BrowseZone::Looking => true,
            BrowseZone::Battlefield | BrowseZone::Stack => false,
            _ if aims => false,
            _ => self.offers_from(zone, view, interaction),
        }
    }

    /// The cards of this seat's own hand that `it` arranges, but for the ones
    /// already `drawn`.
    fn hand_rows(
        view: &PlayerView,
        it: &Interaction,
        arrangement: &crate::arrange::Arrangement,
        drawn: &[ObjectId],
    ) -> Vec<BrowseRow> {
        view.hand
            .iter()
            .filter(|h| arrangement.dealt().contains(&h.id) && !drawn.contains(&h.id))
            .map(|card| BrowseRow {
                id: card.id,
                name: card.name.clone(),
                art: Some(ImageKey::of(card.card, ArtSize::Small)),
                zone: BrowseZone::Hand,
                standing: RowStanding {
                    selectable: it.selectable().contains(&card.id),
                    selected: it.is_selected(card.id),
                    focused: it.aim() == Some(crate::interaction::Pick::Object(card.id)),
                },
                place: it.arrange_place(card.id),
                pile: arrangement.slot(card.id).map(|(row, _)| row),
                mana_value: card.mana_value,
                types: card.types,
                colors: card.colors,
                token: false,
                marks: RowMarks::default(),
                time: None,
                symbols: None,
                often: None,
                secret: None,
            })
            .collect()
    }

    /// Triggers going on the stack are no objects yet and stand in no zone,
    /// so their rows are the view's own account of them
    /// ([`PlayerView::trigger_order`]). What each is about tells apart two of
    /// one card's, which is the whole of the question.
    fn trigger_rows(view: &PlayerView, it: &Interaction) -> Vec<BrowseRow> {
        let Some(arrangement) = it.arrangement() else {
            return Vec::new();
        };
        view.trigger_order
            .iter()
            .filter(|trigger| arrangement.dealt().contains(&trigger.handle))
            .map(|trigger| BrowseRow {
                id: trigger.handle,
                name: match &trigger.about_name {
                    Some(about) => format!("{} · {about}", trigger.name),
                    None => trigger.name.clone(),
                },
                art: crate::triggerorder::sheet::art_of(trigger, view),
                zone: BrowseZone::Stack,
                standing: RowStanding {
                    selectable: it.selectable().contains(&trigger.handle),
                    selected: it.is_selected(trigger.handle),
                    focused: it.aim() == Some(crate::interaction::Pick::Object(trigger.handle)),
                },
                place: it.arrange_place(trigger.handle),
                pile: arrangement.slot(trigger.handle).map(|(row, _)| row),
                mana_value: 0,
                types: baylee_core::types::TypeSet::EMPTY,
                colors: baylee_core::color::ColorSet::EMPTY,
                token: false,
                marks: RowMarks::default(),
                time: None,
                symbols: None,
                often: None,
                secret: None,
            })
            .collect()
    }
}
