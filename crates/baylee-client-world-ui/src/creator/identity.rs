//! Keep the preview and the deck controls in view at laptop sizes.
use baylee_client_core::Phrase;
use baylee_client_kit::{Role, glyph, px_fixed, scroll::WheelScrolls, tokens};
use baylee_world_client_core::WorldClient;
use baylee_world_protocol::Gender;
use bevy::prelude::*;

use super::Pick;
use crate::{
    input::{Action, button, choice},
    shell::Canvas,
};

impl Canvas<'_, '_, '_> {
    pub(super) fn identity(&mut self, client: &WorldClient) {
        let m = self.kit.m;
        let clearance = m.hit + m.scaled(44.);
        let top = (self.size.y * 0.5 - m.scaled(294.)).max(clearance);
        let compact = self.size.y < m.scaled(800.);
        let bottom = if self.size.x < m.scaled(1100.) {
            2. * m.hit + m.scaled(48.)
        } else {
            clearance
        };
        let pane = self.glass(
            self.root,
            Node {
                position_type: PositionType::Absolute,
                right: m.px(20.),
                top: px_fixed(top),
                width: m.px(294.),
                max_width: Val::Percent(23.),
                max_height: px_fixed((self.size.y - top - bottom).max(2. * m.hit)),
                flex_direction: FlexDirection::Column,
                padding: UiRect::axes(
                    px_fixed(m.pad),
                    if compact { m.px(8.) } else { px_fixed(m.pad) },
                ),
                ..default()
            },
        );
        self.engrave(pane);
        let view = self
            .cmd
            .spawn((
                Role::Scroll,
                WheelScrolls,
                ScrollPosition::default(),
                Node {
                    min_height: px_fixed(0.),
                    overflow: Overflow::scroll_y(),
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                ChildOf(pane),
                Pickable::default(),
            ))
            .id();
        let body = self.node(
            view,
            Node {
                flex_shrink: 0.,
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(m.px(4.)),
                row_gap: m.px(if compact { 3. } else { 7. }),
                ..default()
            },
        );
        let avatar = client.appearance;
        if let Some(editor) = client.face_editor {
            self.sculpt(body, editor.group, avatar);
            return;
        }
        let gender = match avatar.gender {
            Gender::Masculine | Gender::Legacy => Phrase::WorldGenderMasculine,
            Gender::Feminine => Phrase::WorldGenderFeminine,
        };
        self.feature(body, Phrase::WorldGender, gender, "gender", |_| {
            Pick::ToggleGender
        });
        let face = match avatar.face {
            1 => Phrase::WorldFaceAngular,
            2 => Phrase::WorldFaceSoft,
            3 => Phrase::WorldFaceWeathered,
            4 => Phrase::LookOval,
            5 => Phrase::LookHeart,
            6 => Phrase::LookChiselled,
            7 => Phrase::LookFreckles,
            _ => Phrase::WorldBalanced,
        };
        self.feature(body, Phrase::WorldFace, face, "face", Pick::Face);
        self.age(body, avatar);
        self.compact(
            body,
            glyph::MAGNIFIER,
            self.tr(Phrase::SculptFace),
            button("sculpt", Action::Creator(Pick::Sculpt)),
        );
        let build = match avatar.physique {
            1 => Phrase::WorldBuildSlim,
            2 => Phrase::WorldBuildSturdy,
            _ => Phrase::WorldBalanced,
        };
        self.feature(body, Phrase::WorldBuild, build, "build", Pick::Build);
        self.proportions(body, avatar);
        if !client.roster.is_empty() {
            self.rule(body);
            self.compact(
                body,
                glyph::ARROW_LEFT,
                self.tr(Phrase::WorldRoster),
                button("hero-roster", Action::Creator(Pick::Roster)),
            );
        }
    }

    fn feature(
        &mut self,
        parent: Entity,
        label: Phrase,
        value: Phrase,
        id: &'static str,
        pick: fn(bool) -> Pick,
    ) {
        self.section(parent, self.tr(label), "");
        let row = self.row(parent, 4.);
        self.compact(
            row,
            glyph::ARROW_LEFT,
            "",
            choice(id, 0, false, Action::Creator(pick(false))),
        );
        let label = self.tr(value);
        self.cmd.spawn((
            Text::new(label),
            baylee_client_kit::fonts::tf_bold(
                self.kit.fonts,
                if label.chars().count() > 11 {
                    self.kit.m.small
                } else {
                    self.kit.m.text
                },
            ),
            TextLayout::new(Justify::Center, bevy::text::LineBreak::WordOrCharacter),
            TextColor(tokens::INK),
            Node {
                flex_grow: 1.,
                flex_basis: px_fixed(0.),
                min_width: px_fixed(0.),
                ..default()
            },
            ChildOf(row),
            Pickable::IGNORE,
        ));
        self.compact(
            row,
            glyph::ARROW_RIGHT,
            "",
            choice(id, 1, true, Action::Creator(pick(true))),
        );
    }
}
