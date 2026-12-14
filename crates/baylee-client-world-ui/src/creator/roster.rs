//! The realm supplies only the owner's saved adventurers. Selecting one
//! changes the live preview, leaving the other slots untouched.
use baylee_client_core::Phrase;
use baylee_client_kit::{Role, controls, feel::Feel, glyph, px_fixed, tokens};
use baylee_world_client_core::WorldClient;
use baylee_world_protocol::{HERO_LIMIT, Hero};
use bevy::prelude::*;

use super::{Pick, starter};
use crate::{
    input::{Action, button, choice},
    projection::{ancestry, zone_name},
    shell::Canvas,
};

impl Canvas<'_, '_, '_> {
    pub(super) fn hero_roster(&mut self, client: &WorldClient) {
        let pane = self.sheet(true);
        self.headline(pane, glyph::CROWN, self.tr(Phrase::WorldRoster));
        let body = self.scroller(pane);
        let count = client.roster.len();
        self.section(
            body,
            self.tr(Phrase::WorldCharacter),
            &format!("{count} / {HERO_LIMIT}"),
        );
        for (index, hero) in (0u8..).zip(&client.roster) {
            self.hero_slot(body, index, hero, Some(hero.id) == client.selected);
        }
        if count < HERO_LIMIT {
            self.compact(
                pane,
                glyph::USER_PLUS,
                self.tr(Phrase::WorldHeroNew),
                button("hero-new", Action::Creator(Pick::New)),
            );
        }
        self.submit(
            pane,
            self.tr(Phrase::WorldEnter),
            button("enter", Action::Enter),
        );
    }

    fn hero_slot(&mut self, parent: Entity, index: u8, hero: &Hero, selected: bool) {
        let m = self.kit.m;
        let (base, edge, ink) = if selected {
            (Color::srgb(0.21, 0.15, 0.11), tokens::GOLD, tokens::GOLD)
        } else {
            (tokens::OPAQUE, tokens::BORDER, tokens::INK)
        };
        let row = self
            .cmd
            .spawn((
                Role::Segment,
                Feel::rising_to(base, Color::srgb(0.24, 0.21, 0.18)),
                Node {
                    width: Val::Percent(100.),
                    align_items: AlignItems::Center,
                    column_gap: m.px(12.),
                    padding: UiRect::axes(m.px(9.), m.px(4.)),
                    border_radius: BorderRadius::all(m.px(4.)),
                    border: UiRect::all(px_fixed(1.)),
                    ..default()
                },
                BackgroundColor(base),
                BorderColor::all(edge),
            ))
            .id();
        self.portrait(row, hero.appearance.people, 60.);
        let info = self.node(
            row,
            Node {
                flex_direction: FlexDirection::Column,
                width: Val::Percent(100.),
                min_width: px_fixed(0.),
                ..default()
            },
        );
        self.bold(info, &hero.name, ink);
        let people = self.tr(ancestry(hero.appearance.people));
        let zone = self.tr(zone_name(hero.zone));
        self.badge(info, &format!("{people} · {zone}"), tokens::INK);
        let deck = starter(hero.starter);
        let detail = self.row(info, 6.);
        self.icon(detail, glyph::LIBRARY, m.small, deck.color);
        self.badge(detail, self.tr(deck.title), deck.color);
        if selected {
            self.icon(row, glyph::CHECK, m.text, tokens::GOLD);
        }
        let pick = choice(
            "hero",
            index,
            selected,
            Action::Creator(Pick::Hero(hero.id)),
        );
        let wrapper = controls::hit(self.cmd, self.kit, row, pick);
        self.cmd.entity(parent).add_child(wrapper);
    }
}
