//! Pick a confirmed slot here. Editing belongs to the shell's deck builder.
#[cfg(test)]
mod tests;

use baylee_client_core::Phrase;
use baylee_client_kit::{
    Role,
    controls::{self, Live, Weight},
    feel::Feel,
    glyph, px_fixed, tokens,
};
use baylee_world_protocol::{Character, Command as Intent};
use bevy::prelude::*;

use crate::{
    creator::starter,
    input::{Action, DECK_SHORTCUT, button, choice},
    shell::Canvas,
};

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
        for (slot, emblem) in (0u8..).zip([glyph::CREATURE, glyph::SHIELD, glyph::MOON]) {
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
            self.icon(face, emblem, m.text, style.color);
            let action = choice(
                "deck-pick",
                slot,
                selected,
                Action::Send(Intent::UseDeck(slot)),
            );
            let pick = controls::hit(self.cmd, self.kit, face, action);
            let deck = &me.decks[usize::from(slot)];
            let hint = if let Some(hint) = super::growth::expedition::hint(me, slot, self.lang()) {
                hint
            } else if deck.is_empty() {
                format!("{} · {}", self.tr(style.title), self.tr(style.tip))
            } else {
                let count = deck.iter().map(|&n| usize::from(n)).sum::<usize>();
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
        let title = self.tr(Phrase::ShellDecks);
        let builder = controls::button_with_icon(
            self.cmd,
            self.kit,
            glyph::LIBRARY,
            title,
            Weight::Secondary,
            Live::Yes,
            Some(DECK_SHORTCUT),
            button("decks", Action::DeckBuilder),
        );
        self.cmd.entity(dock).add_child(builder);
    }
}
