//! The preview and this palette read the same authored swatches.
mod actions;
mod identity;
mod name;
mod origin;
mod panels;
mod portrait;
mod proportions;
mod roster;
mod sculpt;
#[cfg(test)]
mod tests;
mod wardrobe;

pub(crate) use actions::{Pick, edit};
pub(crate) use name::{NameFocus, NamePlugin};
pub(crate) use proportions::adjust;

use baylee_client_core::Phrase;
use baylee_client_kit::{glyph, tokens};
use baylee_world_client_core::WorldClient;
use baylee_world_protocol::decks::expedition;
use bevy::prelude::*;

use crate::{
    input::{Action, button},
    shell::Canvas,
};

pub(crate) struct Starter {
    pub(crate) title: Phrase,
    pub(crate) tip: Phrase,
    pub(crate) color: Color,
    pub(crate) reward: &'static str,
}

pub(crate) fn starter(index: u8) -> Starter {
    match index {
        1 => Starter {
            title: Phrase::WorldWhite,
            tip: Phrase::WorldWhiteTip,
            color: tokens::INK,
            reward: "Serra Angel",
        },
        2 => Starter {
            title: Phrase::WorldBlue,
            tip: Phrase::WorldBlueTip,
            color: tokens::ACCENT,
            reward: "Vendilion Clique",
        },
        _ => Starter {
            title: Phrase::WorldGreen,
            tip: Phrase::WorldGreenTip,
            color: tokens::GAIN,
            reward: "Thrun, the Last Troll",
        },
    }
}

impl Canvas<'_, '_, '_> {
    pub(crate) fn editor(&mut self, client: &WorldClient) {
        self.portrait_controls(client);
        if client.selected.is_some() {
            self.hero_roster(client);
            return;
        }

        let left = self.shelf(true);
        self.origin_heading(left, !client.roster.is_empty());
        let body = self.shelf_body(left, if self.short_shelves() { 4. } else { 10. }, false);
        let people = client.appearance.people;
        self.ancestries(body, people);
        self.origin_story(body, people);
        self.rule(body);
        self.starting_traits(body, people);
        self.starter_deck(left, client);
        self.identity(client);
    }

    fn starter_deck(&mut self, pane: Entity, client: &WorldClient) {
        let deck = starter(client.starter);
        let footer = self.node(
            pane,
            Node {
                flex_direction: FlexDirection::Column,
                flex_shrink: 0.,
                row_gap: self.kit.m.px(3.),
                padding: UiRect::horizontal(self.kit.m.px(5.)),
                ..default()
            },
        );
        let count = Phrase::ExpeditionCards.fill(self.lang(), &[&expedition::SIZES[0].to_string()]);
        self.section(footer, self.tr(Phrase::WorldStarter), &count);
        let row = self.row(footer, 8.);
        self.compact(
            row,
            glyph::ARROW_LEFT,
            "",
            button("deck-before", Action::Starter(false)),
        );
        self.deck_art(row, client.starter);
        let names = self.column(row, 0.);
        self.bold(names, self.tr(deck.title), deck.color);
        self.compact(
            row,
            glyph::ARROW_RIGHT,
            "",
            button("deck-after", Action::Starter(true)),
        );
        if let Some(key) = expedition::commander(client.starter) {
            let leader = self.row(footer, 7.);
            self.icon(leader, glyph::CROWN, self.kit.m.small, tokens::GOLD);
            self.badge(leader, expedition::CARDS[usize::from(key)], tokens::GOLD);
        }
        self.note(footer, self.tr(deck.tip), tokens::INK);
    }

    /// Train recognition of the same three deck paintings used by the HUD.
    fn deck_art(&mut self, row: Entity, slot: u8) {
        let side = self.kit.m.px(44.);
        let frame = self.node(
            row,
            Node {
                width: side,
                height: side,
                flex_shrink: 0.,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
        );
        self.painting(frame, slot, true);
    }
}
