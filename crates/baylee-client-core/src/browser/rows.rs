//! The rows the panel draws, derived from the view and the question.

use super::row::{row_art, shows};
use super::zone::objects_in;
use super::{
    BrowseRow, BrowseZone, Browser, Interaction, Names, ObjectId, Opening, PlayerView, RowStanding,
    shown_hands,
};
use crate::images::{ArtSize, ImageKey};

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
                mine.filter(|_| self.peek.is_none()),
                &query,
                self.open,
                names,
            ));
            for object in objects_in(view, zone) {
                // The engine's explicit offer remains the selection authority.
                let selectable = mine.is_some_and(|it| it.selectable().contains(&object.id));
                if !self.shows_choice_row(zone, mine, selectable) {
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
                if !query.is_anything() && !shows(&query, object, &shown, names.surface()) {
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
                        selected: mine.is_some_and(|it| it.is_selected(object.id)),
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
                    token: object.token.is_some(),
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

    /// The row the keyboard stands on, where it was walked there. Until then
    /// it is the one the question's own aim names.
    fn mark_the_spot(&self, rows: &mut [BrowseRow]) {
        if let Some(super::spot::Spot::Row(at)) = self.spot() {
            for row in rows {
                row.standing.focused = row.id == at;
            }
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
        if picked.is_empty() {
            return Vec::new();
        }
        let mut all = self.clone();
        all.search.field.clear();
        all.tabs.clear();
        all.peek = None;
        let mut rows = all.rows(view, Some(interaction), names);
        rows.retain(|row| picked.contains(&row.id));
        rows.sort_by_key(|row| picked.iter().position(|id| *id == row.id));
        rows.dedup_by_key(|row| row.id);
        rows
    }

    /// Names the cards that stand first in this search, and how often each
    /// was found before. Empty for every other question.
    pub fn remember(&mut self, often: Vec<(ObjectId, u16)>) {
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

    /// The zone tab's count, before the text filter. During a library search,
    /// the shown-card tab counts eligible inspected cards, just as its rows do.
    /// Other zones retain their full pile counts, including during choices.
    #[must_use]
    pub fn tab_count(
        &self,
        zone: BrowseZone,
        view: &PlayerView,
        interaction: Option<&Interaction>,
    ) -> usize {
        if let Some(count) = self.hidden_count(zone) {
            return count;
        }
        if zone != BrowseZone::Looking || self.open != Opening::ForChoice {
            return zone.count_in(view);
        }
        let mine = interaction.filter(|it| it.is_mine());
        // If even an ineligible row is shown, this inspection needs no scan.
        if self.shows_choice_row(zone, mine, false) {
            return zone.count_in(view);
        }
        view.looking_at
            .iter()
            .filter(|object| mine.is_some_and(|it| it.selectable().contains(&object.id)))
            .count()
    }

    /// Whether a row belongs in this choice's presentation. Ordinary browsing
    /// keeps everything. A search lists only the engine's eligible ids, while
    /// other private inspections and positional pile choices need all shown
    /// cards, including those that cannot be selected individually.
    fn shows_choice_row(
        &self,
        zone: BrowseZone,
        interaction: Option<&Interaction>,
        selectable: bool,
    ) -> bool {
        if self.open != Opening::ForChoice || selectable || self.peek.is_some() {
            return true;
        }
        let Some(interaction) = interaction else {
            return true;
        };
        zone == BrowseZone::Looking
            && !matches!(
                interaction.pending(),
                baylee_engine::choice::Pending::ChooseCards {
                    prompt: baylee_engine::choice::ChoicePrompt::SearchLibrary
                        | baylee_engine::choice::ChoicePrompt::SearchLibraryOrGraveyard
                        | baylee_engine::choice::ChoicePrompt::SearchLibraryTappedAndHand,
                    ..
                }
            )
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
                token: false,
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
                token: false,
                time: None,
                symbols: None,
                often: None,
                secret: None,
            })
            .collect()
    }
}
