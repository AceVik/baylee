//! The preview and this palette read the same authored swatches.
mod actions;
mod identity;
mod name;
mod portrait;
mod proportions;
mod roster;
mod sculpt;
#[cfg(test)]
mod tests;

pub(crate) use actions::{Pick, edit};
pub(crate) use name::{NameFocus, NamePlugin};
pub(crate) use proportions::adjust;

use baylee_client_core::Phrase;
use baylee_client_kit::{Role, controls, feel::Feel, fonts::tf_bold, glyph, px_fixed, tokens};
use baylee_client_world::{
    CLOTH, EYES, FOX_FUR, FUR, HAIR, RIVER_SKIN, SKIN, STONE_SKIN, VAMPIRE_SKIN,
};
use baylee_world_client_core::WorldClient;
use baylee_world_protocol::{
    Appearance, Gender, People,
    rpg::{Attribute, Attributes, attributes, max_life},
};
use bevy::prelude::*;

use crate::{
    input::{Action, Dye, button, choice},
    projection::ancestry,
    rpg::attribute_name,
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
        self.identity(client);
        let pane = self.sheet(true);
        self.headline(pane, glyph::SUN, self.tr(Phrase::WorldCreate));
        let body = self.scroller(pane);
        let avatar = client.appearance;
        if self.size.y < self.kit.m.scaled(900.) {
            let gap = self.kit.m.px(2.);
            self.cmd
                .entity(body)
                .entry::<Node>()
                .and_modify(move |mut node| {
                    node.row_gap = gap;
                });
        }
        let stats = attributes(avatar.people, 1, [0; Attribute::ALL.len()]);
        self.ancestries(body, avatar.people);
        self.ancestry_summary(body, stats);

        self.section(body, self.tr(Phrase::WorldWardrobe), "");
        self.grooming(body, avatar);

        let dyes = self.column(body, 0.);
        let (label, palette) = match avatar.people {
            People::Catfolk => (Phrase::WorldFur, FUR),
            People::Foxfolk => (Phrase::WorldFur, FOX_FUR),
            People::Riverfolk => (Phrase::WorldSkin, RIVER_SKIN),
            People::Stoneborn => (Phrase::WorldSkin, STONE_SKIN),
            People::Vampire => (Phrase::WorldSkin, VAMPIRE_SKIN),
            People::Human | People::Elf | People::Dwarf => (Phrase::WorldSkin, SKIN),
        };
        self.swatches(dyes, Dye::Skin, label, palette, avatar.skin);
        self.swatches(dyes, Dye::Hair, Phrase::WorldHair, HAIR, avatar.hair);
        self.swatches(dyes, Dye::Eyes, Phrase::WorldEyes, EYES, avatar.eyes);
        self.swatches(dyes, Dye::Cloak, Phrase::WorldCloak, CLOTH, avatar.cloak);
        self.ancestry_attributes(body, stats);
        self.starter_deck(pane, client);
    }

    fn ancestry_summary(&mut self, body: Entity, stats: Attributes) {
        let row = self.row(body, 12.);
        let vitality = stats[Attribute::Vitality.index()];
        let life = max_life(vitality, 1, 0, 0);
        self.badge(
            row,
            &format!("{}  {life}", self.tr(Phrase::GrowthMaximum)),
            tokens::GAIN,
        );
        self.badge(
            row,
            &format!("{}  {vitality}", self.tr(Phrase::WorldRpgVitality)),
            tokens::INK,
        );
    }

    fn ancestry_attributes(&mut self, body: Entity, values: Attributes) {
        let average = values.iter().map(|&v| usize::from(v)).sum::<usize>() / values.len();
        let hint = Phrase::WorldRpgAttributeAverage.fill(self.lang(), &[&average.to_string()]);
        self.section(body, self.tr(Phrase::WorldRpgAttributes), &hint);
        let rows = self.row(body, 12.);
        for column in Attribute::ALL.chunks(4) {
            let stats = self.column(rows, 1.);
            for &attribute in column {
                let row = self.row(stats, 5.);
                let label = self.column(row, 0.);
                self.note(label, self.tr(attribute_name(attribute)), tokens::INK);
                let value = values[attribute.index()];
                let ink = match usize::from(value).cmp(&average) {
                    std::cmp::Ordering::Less => tokens::MUTED,
                    std::cmp::Ordering::Equal => tokens::INK,
                    std::cmp::Ordering::Greater => tokens::GAIN,
                };
                self.badge(row, &value.to_string(), ink);
            }
        }
    }

    fn grooming(&mut self, body: Entity, avatar: Appearance) {
        let cuts: [Phrase; Appearance::STYLES as usize] = if avatar.gender == Gender::Feminine {
            [
                Phrase::LookSideSweep,
                Phrase::LookBobCut,
                Phrase::LookHighBun,
                Phrase::LookTwins,
                Phrase::LookPixie,
                Phrase::LookUndercut,
                Phrase::LookCrownCurls,
                Phrase::LookHighPony,
                Phrase::LookLongWaves,
                Phrase::LookCrownBraid,
            ]
        } else {
            [
                Phrase::LookSidePart,
                Phrase::LookPageboy,
                Phrase::LookTopknot,
                Phrase::LookWarriorBraids,
                Phrase::LookCrew,
                Phrase::LookMohawk,
                Phrase::LookCurls,
                Phrase::LookPony,
                Phrase::LookWaves,
                Phrase::LookCrest,
            ]
        };
        let cut = cuts[usize::from(avatar.style)];
        let row = self.row(body, 6.);
        self.note(row, self.tr(Phrase::WorldStyle), tokens::MUTED);
        self.spacer(row);
        self.compact(
            row,
            glyph::ARROW_LEFT,
            "",
            button("cut-before", Action::Haircut(false)),
        );
        self.cut_label(row, cut);
        self.compact(
            row,
            glyph::ARROW_RIGHT,
            "",
            button("cut-after", Action::Haircut(true)),
        );

        if avatar.supports_beard() {
            let beards: [Phrase; Appearance::BEARDS as usize] = [
                Phrase::LookAncestry,
                Phrase::LookClean,
                Phrase::LookStubble,
                Phrase::LookMoustache,
                Phrase::LookGoatee,
                Phrase::LookShort,
                Phrase::LookFull,
                Phrase::LookPlaits,
            ];
            let row = self.row(body, 6.);
            self.note(row, self.tr(Phrase::LookBeard), tokens::MUTED);
            self.spacer(row);
            self.compact(
                row,
                glyph::ARROW_LEFT,
                "",
                choice("beard", 0, false, Action::Creator(Pick::Beard(false))),
            );
            self.cut_label(row, beards[usize::from(avatar.beard)]);
            self.compact(
                row,
                glyph::ARROW_RIGHT,
                "",
                choice("beard", 1, true, Action::Creator(Pick::Beard(true))),
            );
        }
    }

    fn cut_label(&mut self, row: Entity, key: Phrase) {
        let label = self.tr(key);
        let m = self.kit.m;
        self.cmd.spawn((
            Text::new(label),
            tf_bold(
                self.kit.fonts,
                if label.chars().count() > 12 {
                    m.small
                } else {
                    m.text
                },
            ),
            TextLayout::new(Justify::Center, bevy::text::LineBreak::WordOrCharacter),
            TextColor(tokens::INK),
            Node {
                width: m.px(118.),
                min_width: px_fixed(0.),
                ..default()
            },
            ChildOf(row),
            Pickable::IGNORE,
        ));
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
        self.section(footer, self.tr(Phrase::WorldStarter), "");
        let row = self.row(footer, 8.);
        self.compact(
            row,
            glyph::ARROW_LEFT,
            "",
            button("deck-before", Action::Starter(false)),
        );
        self.icon(row, glyph::LIBRARY, self.kit.m.head, deck.color);
        let names = self.column(row, 0.);
        self.bold(names, self.tr(deck.title), deck.color);
        self.compact(
            row,
            glyph::ARROW_RIGHT,
            "",
            button("deck-after", Action::Starter(true)),
        );
        self.note(footer, self.tr(deck.tip), tokens::INK);
        let live = actions::name_error(client)
            .map_or(controls::Live::Yes, |why| controls::Live::No(self.tr(why)));
        let label = self.tr(Phrase::WorldEnter);
        let enter = controls::wide_button(
            self.cmd,
            self.kit,
            label,
            controls::Weight::Primary,
            live,
            None,
            button("enter", Action::Enter),
        );
        self.cmd.entity(pane).add_child(enter);
    }

    fn ancestries(&mut self, parent: Entity, current: People) {
        let m = self.kit.m;
        self.section(parent, self.tr(Phrase::WorldPeople), "");
        let compact = self.size.y < m.scaled(900.);
        let mut row = self.row(parent, 6.);
        for (index, people) in (0u8..).zip(People::PLAYABLE) {
            if index == 4 {
                row = self.row(parent, 6.);
            }
            let selected = people == current;
            let (base, edge, ink) = if selected {
                (Color::srgb(0.21, 0.15, 0.11), tokens::GOLD, tokens::GOLD)
            } else {
                (tokens::OPAQUE, tokens::BORDER, tokens::INK)
            };
            let face = self
                .cmd
                .spawn((
                    Role::Segment,
                    Feel::rising_to(base, Color::srgb(0.24, 0.21, 0.18)),
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        width: Val::Percent(100.),
                        row_gap: m.px(if compact { 1. } else { 3. }),
                        padding: UiRect::vertical(m.px(if compact { 2. } else { 5. })),
                        border_radius: BorderRadius::all(m.px(4.)),
                        border: UiRect::all(px_fixed(1.)),
                        ..default()
                    },
                    BackgroundColor(base),
                    BorderColor::all(edge),
                ))
                .id();
            self.portrait(face, people, if compact { 31. } else { 57. });
            self.cmd.spawn((
                Text::new(self.tr(ancestry(people))),
                tf_bold(self.kit.fonts, m.small),
                TextColor(ink),
                TextLayout::new(Justify::Center, bevy::text::LineBreak::WordOrCharacter),
                Pickable::IGNORE,
                ChildOf(face),
            ));
            if selected {
                let mark = self.node(
                    face,
                    Node {
                        position_type: PositionType::Absolute,
                        top: m.px(3.),
                        right: m.px(3.),
                        width: m.px(18.),
                        height: m.px(18.),
                        border_radius: BorderRadius::MAX,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                );
                self.cmd.entity(mark).insert(BackgroundColor(tokens::GOLD));
                self.icon(mark, glyph::CHECK, m.small * 0.9, tokens::INK_ON_LIGHT);
            }
            let action = choice("people", index, selected, Action::People(people));
            let wrapper = controls::hit(self.cmd, self.kit, face, action);
            self.cmd
                .entity(wrapper)
                .insert(ChildOf(row))
                .entry::<Node>()
                .and_modify(|mut node| {
                    node.flex_basis = px_fixed(0.);
                    node.flex_grow = 1.;
                });
        }
    }

    fn swatches(
        &mut self,
        parent: Entity,
        dye: Dye,
        label: Phrase,
        palette: [[u8; 3]; 6],
        current: u8,
    ) {
        let row = self.row(parent, 0.);
        self.note(row, self.tr(label), tokens::INK);
        self.spacer(row);
        for (i, [r, g, b]) in (0u8..).zip(palette) {
            let selected = i == current;
            let base = Color::srgb_u8(r, g, b);
            let edge = if selected {
                tokens::GOLD
            } else {
                tokens::BRONZE.with_alpha(0.54)
            };
            let diameter = self.kit.m.px(if selected { 34. } else { 29. });
            let face = self
                .cmd
                .spawn((
                    Role::Button,
                    Feel::new(base),
                    Node {
                        width: diameter,
                        height: diameter,
                        border_radius: BorderRadius::MAX,
                        border: UiRect::all(px_fixed(if selected { 2.5 } else { 1. })),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(base),
                    BorderColor::all(edge),
                ))
                .id();
            if selected {
                let ink = if u16::from(r) + 2 * u16::from(g) + u16::from(b) > 550 {
                    tokens::INK_ON_LIGHT
                } else {
                    tokens::INK
                };
                self.icon(face, glyph::CHECK, self.kit.m.small, ink);
            }
            let wrapper = controls::hit(
                self.cmd,
                self.kit,
                face,
                choice(dye.stop(), i, selected, Action::Dye(dye, i)),
            );
            self.cmd.entity(row).add_child(wrapper);
        }
    }
}
