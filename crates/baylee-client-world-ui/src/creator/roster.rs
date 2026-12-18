//! The realm supplies only the owner's saved adventurers. Selecting one
//! changes the live preview, leaving the other slots untouched.
use baylee_client_core::Phrase;
use baylee_client_kit::{Role, controls, feel::Feel, glyph, px_fixed, tokens};
use baylee_world_client_core::WorldClient;
use baylee_world_protocol::{Gender, HERO_LIMIT, Hero};
use bevy::prelude::*;

use super::{Pick, starter};
use crate::{
    input::{Action, button, choice},
    projection::{ancestry, zone_name},
    shell::Canvas,
};

impl Canvas<'_, '_, '_> {
    pub(super) fn hero_roster(&mut self, client: &WorldClient) {
        let pane = self.roster_shelf(true);
        self.shelf_heading(pane, glyph::CROWN, Phrase::WorldRoster);
        let body = self.shelf_body(pane, 10., true);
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
        if let Some(hero) = client
            .roster
            .iter()
            .find(|hero| Some(hero.id) == client.selected)
        {
            self.hero_detail(hero);
        }
    }

    fn hero_detail(&mut self, hero: &Hero) {
        let pane = self.roster_shelf(false);
        let look = hero.appearance;
        self.shelf_heading(pane, glyph::PERSON, ancestry(look.people));
        let body = self.shelf_body(pane, 12., false);
        let row = self.row(body, 14.);
        self.portrait(row, look.people, 98.);
        let info = self.column(row, 3.);
        let gender = match look.gender {
            Gender::Masculine | Gender::Legacy => Phrase::WorldGenderMasculine,
            Gender::Feminine => Phrase::WorldGenderFeminine,
        };
        self.bold(info, self.tr(gender), tokens::INK);
        self.note(
            info,
            &format!("{}  {}", self.tr(Phrase::SculptAge), look.apparent_age()),
            tokens::SILVER,
        );
        let zone = self.row(info, 6.);
        self.icon(zone, glyph::COMPASS, self.kit.m.small, tokens::GOLD);
        self.note(zone, self.tr(zone_name(hero.zone)), tokens::GOLD);
        self.rule(body);
        self.origin_story(body, look.people);
        let deck = starter(hero.starter);
        self.section(body, self.tr(Phrase::WorldStarter), "");
        let deck_row = self.row(body, 10.);
        self.deck_art(deck_row, hero.starter);
        self.bold(deck_row, self.tr(deck.title), deck.color);
        self.note(body, self.tr(deck.tip), tokens::INK);
    }

    fn hero_slot(&mut self, parent: Entity, index: u8, hero: &Hero, selected: bool) {
        let m = self.kit.m;
        let (base, edge, ink) = if selected {
            (tokens::GOLD.with_alpha(0.14), tokens::GOLD, tokens::GOLD)
        } else {
            (
                tokens::CONTROL.with_alpha(0.38),
                tokens::BORDER,
                tokens::INK,
            )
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
                    padding: UiRect::axes(m.px(9.), m.px(8.)),
                    border_radius: BorderRadius::all(m.px(14.)),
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
        self.cmd
            .entity(wrapper)
            .insert((ChildOf(parent), AccessibleLabel::new(hero.name.clone())));
    }
}
