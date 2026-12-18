//! Pick a confirmed slot here. Editing belongs to the shell's deck builder.
#[cfg(test)]
mod tests;

use baylee_client_core::Phrase;
use baylee_client_kit::tokens;
use baylee_world_protocol::{Character, Command as Intent};
use bevy::prelude::*;

use crate::{
    creator::starter,
    input::{Action, DECK_SHORTCUT, button, choice},
    shell::Canvas,
};

impl Canvas<'_, '_, '_> {
    pub(super) fn quick_decks(&mut self, me: &Character, dock: Entity, side: f32) {
        for slot in 0u8..3 {
            let selected = slot == me.starter;
            let style = starter(slot);
            let face = self.socket(dock, side, selected);
            self.painting(face, slot, true);
            let number = self.node(
                face,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(2.),
                    bottom: Val::Px(0.),
                    ..default()
                },
            );
            self.cmd
                .entity(number)
                .insert(BackgroundColor(tokens::OPAQUE.with_alpha(0.86)));
            self.badge(
                number,
                &(slot + 1).to_string(),
                if selected { tokens::GOLD } else { tokens::INK },
            );
            let action = choice(
                "deck-pick",
                slot,
                selected,
                Action::Send(Intent::UseDeck(slot)),
            );
            self.cmd.entity(face).insert(action);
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
            self.slot_hint(face, &format!("{} · {hint}", slot + 1));
        }
        let builder = self.socket(dock, side, false);
        self.painting(builder, 3, true);
        self.cmd
            .entity(builder)
            .insert(button("decks", Action::DeckBuilder));
        self.slot_hint(
            builder,
            &format!("{} · {DECK_SHORTCUT}", self.tr(Phrase::ShellDecks)),
        );
    }
}
