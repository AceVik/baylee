//! The three quick picks use only confirmed lists. The deck sheet can
//! explore and edit every slot without changing the next encounter.
mod collection;
mod draft;
#[cfg(test)]
mod tests;

#[cfg(test)]
use baylee_cards_pool as _;
use baylee_client_core::Phrase;
use baylee_client_kit::{
    Role,
    controls::{self, Live, Weight},
    feel::Feel,
    glyph, px_fixed, tokens,
};
use baylee_world_protocol::{
    Character, Command as Intent,
    decks::{self, Counts},
};
use bevy::prelude::*;

use crate::{
    creator::starter,
    input::{Action, Panel, button, choice},
    shell::Canvas,
};

use draft::total;
pub(crate) use draft::{Draft, Edit};

fn emblem(slot: u8) -> char {
    match slot {
        0 => glyph::CREATURE,
        1 => glyph::SHIELD,
        _ => glyph::MOON,
    }
}

impl Canvas<'_, '_, '_> {
    pub(super) fn quick_decks(&mut self, me: &Character) {
        let m = self.kit.m;
        let dock = self.dock(
            self.root,
            Node {
                bottom: m.px(18.),
                ..default()
            },
        );
        for slot in 0..3 {
            let selected = slot == me.starter;
            let style = starter(slot);
            let (base, rim) = if selected {
                (Color::srgb(0.23, 0.17, 0.1), tokens::GOLD)
            } else {
                (tokens::OPAQUE, tokens::BORDER)
            };
            let face = self
                .cmd
                .spawn((
                    Role::Segment,
                    Feel::rising_to(base, Color::srgb(0.27, 0.24, 0.18)),
                    BackgroundColor(base),
                    BorderColor::all(rim),
                    Node {
                        width: m.px(55.),
                        height: px_fixed(m.hit),
                        border_radius: BorderRadius::all(m.px(4.)),
                        border: UiRect::all(px_fixed(if selected { 2. } else { 1. })),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        column_gap: m.px(6.),
                        ..default()
                    },
                ))
                .id();
            self.bold(
                face,
                &(slot + 1).to_string(),
                if selected { tokens::GOLD } else { tokens::INK },
            );
            self.icon(face, emblem(slot), m.text, style.color);
            let action = choice(
                "deck-pick",
                slot,
                selected,
                Action::Send(Intent::UseDeck(slot)),
            );
            let pick = controls::hit(self.cmd, self.kit, face, action);
            let hint = if me.decks[usize::from(slot)].is_empty() {
                format!("{} · {}", self.tr(style.title), self.tr(style.tip))
            } else {
                let count = me.decks[usize::from(slot)].iter().sum::<u8>();
                format!(
                    "{} · {count} {}",
                    self.tr(style.title),
                    self.tr(Phrase::PanelLogFilterCards)
                )
            };
            self.cmd.entity(pick).insert(controls::FocusTooltip);
            controls::attach_tooltip(self.cmd, pick, self.kit, &hint);
            self.cmd.entity(dock).add_child(pick);
        }
        self.shortcut(
            dock,
            glyph::LIBRARY,
            self.tr(Phrase::ShellDecks),
            "decks",
            Panel::Decks,
        );
    }

    pub(super) fn decks(&mut self, me: &Character, draft: &Draft) {
        let m = self.kit.m;
        let pane = self.glass(
            self.root,
            Node {
                width: m.px(1490.),
                max_width: Val::Percent(95.),
                max_height: Val::Percent(94.),
                flex_direction: FlexDirection::Column,
                row_gap: m.px(9.),
                padding: UiRect::all(px_fixed(m.pad)),
                ..default()
            },
        );
        self.engrave(pane);
        let header = self.row(pane, 14.);
        self.headline(header, glyph::LIBRARY, self.tr(Phrase::ShellDecks));
        let guide = self.column(header, 0.);
        self.note(guide, self.tr(Phrase::WorldDeckGuide), tokens::INK);
        self.compact(
            header,
            glyph::CLOSE,
            self.tr(Phrase::ShellClose),
            button("close", Action::Close),
        );
        self.deck_tabs(pane, me, draft);
        self.rule(pane);
        let counts = draft.counts(me);
        self.deck_summary(pane, me, &counts);
        let body = self.scroller(pane);
        self.collection(body, me, &counts);
        self.rule(pane);
        self.deck_footer(pane, me, draft, &counts);
    }

    fn deck_tabs(&mut self, pane: Entity, me: &Character, draft: &Draft) {
        let row = self.row(pane, 12.);
        for slot in 0..3 {
            let chosen = slot == draft.slot(me);
            let style = starter(slot);
            let mut title = format!("{}  {}", slot + 1, self.tr(style.title));
            if me.starter == slot {
                title.push_str(" · ");
                title.push_str(self.tr(Phrase::WorldDeckActive));
            }
            if draft.dirty(slot) {
                title.push_str("  *");
            }
            let tab = controls::button_with_icon(
                self.cmd,
                self.kit,
                emblem(slot),
                &title,
                if chosen {
                    Weight::Primary
                } else {
                    Weight::Secondary
                },
                Live::Yes,
                None,
                choice("deck-slot", slot, chosen, Action::Deck(Edit::Select(slot))),
            );
            self.cmd.entity(row).add_child(tab);
        }
    }

    fn deck_summary(&mut self, pane: Entity, me: &Character, counts: &Counts) {
        let row = self.row(pane, 12.);
        let n = total(counts);
        let color = if decks::SIZE.contains(&n) {
            tokens::GAIN
        } else {
            tokens::DANGER
        };
        self.badge(
            row,
            &format!("{}  {n}", self.tr(Phrase::PanelLogFilterCards)),
            color,
        );
        let lands: u8 = counts
            .iter()
            .zip(decks::CARDS)
            .filter(|&(_, name)| {
                baylee_cards::decks::by_name(name)
                    .and_then(baylee_cards::by_index)
                    .is_some_and(|card| card.land_faces_from_hand().next().is_some())
            })
            .map(|(&count, _)| count)
            .sum();
        self.badge(
            row,
            &format!("{}  {lands}", self.tr(Phrase::GroupLands)),
            tokens::INK,
        );
        self.spacer(row);
        if let Some(card) = decks::VICTORY_CARDS.get(me.victories as usize) {
            self.icon(row, glyph::TROPHY, self.kit.m.small, tokens::GOLD);
            self.badge(
                row,
                &format!("{} · +1 {card}", self.tr(Phrase::WorldDeckNext)),
                tokens::GOLD,
            );
        }
        self.spacer(row);
        self.badge(row, self.tr(Phrase::WorldDeckCopies), tokens::MUTED);
    }

    fn deck_footer(&mut self, pane: Entity, me: &Character, draft: &Draft, counts: &Counts) {
        let row = self.row(pane, 12.);
        self.compact(
            row,
            glyph::REFRESH,
            self.tr(Phrase::WorldDeckRestore),
            button("deck-reset", Action::Deck(Edit::Restore)),
        );
        let slot = draft.slot(me);
        let changed = draft.dirty(slot);
        if changed {
            self.compact(
                row,
                glyph::HISTORY,
                self.tr(Phrase::EchoesResetDeck),
                button("deck-revert", Action::Deck(Edit::Revert)),
            );
        }
        self.spacer(row);
        let label = if changed {
            Phrase::WorldDeckSave
        } else {
            Phrase::WorldDeckUse
        };
        let live = if !decks::valid_counts(counts, me.earned, me.victories) {
            Live::No(self.tr(Phrase::WorldDeckGuide))
        } else if !changed && slot == me.starter {
            self.icon(row, glyph::CHECK, self.kit.m.small, tokens::GAIN);
            self.badge(row, self.tr(Phrase::DeckIsSaved), tokens::GAIN);
            Live::No(self.tr(Phrase::WorldDeckActive))
        } else {
            Live::Yes
        };
        let title = self.tr(label);
        let save = controls::button_with_icon(
            self.cmd,
            self.kit,
            glyph::CHECK,
            title,
            Weight::Primary,
            live,
            None,
            button("deck-save", Action::Deck(Edit::Save)),
        );
        self.cmd.entity(row).add_child(save);
    }
}
