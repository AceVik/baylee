//! Selection uses the same deck tiles and ordering as Ranked. Keep its
//! filters local: opening a gift must not reset the library's search.
use super::{
    Action, Page, deck_picker,
    draw::{choice, stop},
};
use crate::{
    hud::glyph,
    lobby::parts,
    reward,
    shellkit::{
        controls::{self, Kit, Live, Weight},
        tokens,
    },
};
use baylee_client_core::{
    Phrase,
    lobby::shelf::{self, Sort},
};
use bevy::prelude::*;
use uuid::Uuid;

const PER_PAGE: usize = 6;

impl Page {
    fn choices(&self) -> Vec<usize> {
        deck_picker::filter_and_sort(&self.decks, None, self.format.as_deref(), "", &self.picker)
    }

    fn visible(&self, choices: &[usize]) -> impl Iterator<Item = (usize, Uuid)> {
        choices
            .iter()
            .skip(self.list_index.saturating_mul(PER_PAGE))
            .take(PER_PAGE)
            .filter_map(|&i| Uuid::parse_str(&self.decks[i].id).ok().map(|id| (i, id)))
    }

    pub(super) fn navigate(&mut self, action: Action) {
        if self.reading.is_some() {
            if action == Action::Back {
                self.last_viewed = self.reading.take();
                self.deck = None;
                self.saved = false;
                self.problem = None;
            }
            return;
        }
        let choices = self.choices();
        match action {
            Action::Deck(id) => {
                // A stale click, e.g. after changing pages, cannot open the
                // wrong deck. Selection only loads it; applying is explicit.
                let listed = self.visible(&choices).any(|(_, candidate)| candidate == id);
                if listed {
                    self.read(id);
                }
            }
            Action::Page(n) if n < choices.len().div_ceil(PER_PAGE) => self.list_index = n,
            Action::Format => {
                self.format = self
                    .decks
                    .iter()
                    .map(|row| row.format.as_str())
                    .filter(|&f| self.format.as_deref().is_none_or(|current| f > current))
                    .min()
                    .map(str::to_owned);
                self.list_index = 0;
                self.picker.revision = self.picker.revision.wrapping_add(1);
            }
            Action::Sort => {
                let index = Sort::ALL
                    .iter()
                    .position(|&s| s == self.picker.sort)
                    .unwrap_or_default();
                self.picker.sort = Sort::ALL[(index + 1) % Sort::ALL.len()];
                self.list_index = 0;
                self.picker.revision = self.picker.revision.wrapping_add(1);
            }
            _ => {}
        }
    }
}

pub(super) fn draw(c: &mut Commands, kit: Kit, body: Entity, foot: Entity, page: &Page) {
    let lang = kit.lang();
    if page.decks.is_empty() {
        let empty = crate::shellkit::states::empty(
            c,
            kit,
            glyph::LIBRARY,
            Phrase::DeckAppearanceNoDecks.text(lang),
            None,
        );
        c.entity(body).add_child(empty);
        return;
    }
    let choices = page.choices();
    let bar = parts::row(c, kit, true);
    let count = parts::badge_with(
        c,
        kit,
        glyph::LIBRARY,
        &format!("{} / {}", choices.len(), page.decks.len()),
        tokens::ACCENT,
    );
    c.entity(bar).add_child(count);
    if page.decks.iter().any(|d| d.format != page.decks[0].format) {
        let label = page.format.as_deref().map_or_else(
            || Phrase::DecksAllFormats.text(lang).to_owned(),
            |fmt| shelf::format_label(lang, fmt),
        );
        let format = controls::button_compact(
            c,
            kit,
            Some(glyph::CHEVRON_DOWN),
            &label,
            Weight::Secondary,
            Live::Yes,
            (Action::Format, stop("format")),
        );
        c.entity(bar).add_child(format);
    }
    let sort = controls::button_compact(
        c,
        kit,
        Some(glyph::BARS),
        page.picker.sort.phrase().text(lang),
        Weight::Ghost,
        Live::Yes,
        (Action::Sort, stop("sort")),
    );
    c.entity(bar).add_child(sort);
    let tiles: Vec<_> = page
        .visible(&choices)
        .enumerate()
        .map(|(index, (i, id))| {
            deck_picker::choice_card(
                c,
                kit,
                &page.decks[i],
                None,
                page.last_viewed == Some(id),
                (Action::Deck(id), choice(index)),
            )
        })
        .collect();
    let grid = deck_picker::choice_grid(c, kit, &tiles);
    c.entity(body).add_children(&[bar, grid]);
    pages(
        c,
        kit,
        foot,
        page.list_index,
        choices.len().div_ceil(PER_PAGE),
    );
}

fn pages(c: &mut Commands, kit: Kit, foot: Entity, index: usize, total: usize) {
    if total < 2 {
        return;
    }
    if index > 0 {
        reward::action(
            c,
            foot,
            kit,
            glyph::ARROW_LEFT,
            Phrase::DeckAppearancePrevious,
            Weight::Secondary,
            (Action::Page(index - 1), stop("previous")),
        );
    }
    let number = parts::badge(c, kit, &format!("{} / {total}", index + 1), tokens::INK);
    c.entity(foot).add_child(number);
    if index + 1 < total {
        reward::action(
            c,
            foot,
            kit,
            glyph::ARROW_RIGHT,
            Phrase::DeckAppearanceNext,
            Weight::Secondary,
            (Action::Page(index + 1), stop("next")),
        );
    }
}
