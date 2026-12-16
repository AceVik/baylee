//! Keep the stage unobstructed while switching between the full outfit and
//! the face magnifier. Both use a single, keyboard-navigable control column.
use baylee_client_core::Phrase;
use baylee_client_kit::{controls, fonts::tf_bold, glyph, px_fixed, tokens};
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
        let pane = self.shelf(false);
        let m = self.kit.m;
        let avatar = client.appearance;
        if let Some(editor) = client.face_editor {
            self.shelf_heading(pane, glyph::MAGNIFIER, Phrase::SculptFace);
            let body = self.shelf_body(pane, if self.short_shelves() { 4. } else { 12. }, true);
            self.sculpt(body, editor.group, avatar);
            return;
        }

        let header = self.shelf_heading(pane, glyph::ARTIST, Phrase::WorldWardrobe);
        self.tool(
            header,
            glyph::REFRESH,
            Phrase::OriginRandomize,
            "look-random",
            Action::Creator(Pick::Randomize),
        );
        self.tool(
            header,
            glyph::HISTORY,
            Phrase::OriginReset,
            "look-reset",
            Action::Creator(Pick::Reset),
        );

        let gap = if self.short_shelves() {
            1.
        } else if self.size.y < m.scaled(980.) {
            4.
        } else {
            7.
        };
        let body = self.shelf_body(pane, gap, true);
        let gender = match avatar.gender {
            Gender::Masculine | Gender::Legacy => Phrase::WorldGenderMasculine,
            Gender::Feminine => Phrase::WorldGenderFeminine,
        };
        self.feature(body, Phrase::WorldGender, gender, "gender", |_| {
            Pick::ToggleGender
        });

        self.age(body, avatar);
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

        if !self.short_shelves() {
            self.compact(
                body,
                glyph::MAGNIFIER,
                self.tr(Phrase::SculptFace),
                button("sculpt", Action::Creator(Pick::Sculpt)),
            );
        }
        self.rule(body);
        let build = match avatar.physique {
            1 => Phrase::WorldBuildSlim,
            2 => Phrase::WorldBuildSturdy,
            _ => Phrase::WorldBalanced,
        };
        self.feature(body, Phrase::WorldBuild, build, "build", Pick::Build);
        self.proportions(body, avatar);

        self.rule(body);
        self.wardrobe(body, avatar);
    }

    pub(super) fn feature_row(&mut self, parent: Entity, label: Phrase) -> Entity {
        let m = self.kit.m;
        let row = self.row(parent, 2.);
        let caption = self.node(
            row,
            Node {
                width: m.px(if self.shelf_extent().1 < m.scaled(370.) {
                    88.
                } else {
                    110.
                }),
                align_items: AlignItems::Center,
                ..default()
            },
        );
        if label == Phrase::WorldFace && self.short_shelves() {
            // Keep a full-size, labelled target even when there isn't room
            // for a dedicated line between the two selectors.
            let text = self.tr(label);
            let action = controls::button_compact(
                self.cmd,
                self.kit,
                Some(glyph::MAGNIFIER),
                text,
                controls::Weight::Secondary,
                controls::Live::Yes,
                button("sculpt", Action::Creator(Pick::Sculpt)),
            );
            let hint = self.tr(Phrase::SculptFace);
            self.cmd.entity(action).insert((
                ChildOf(caption),
                AccessibleLabel::new(hint),
                controls::FocusTooltip,
            ));
            controls::attach_tooltip(self.cmd, action, self.kit, hint);
        } else {
            self.note(caption, self.tr(label), tokens::MUTED);
        }
        row
    }

    fn feature(
        &mut self,
        parent: Entity,
        label: Phrase,
        value: Phrase,
        id: &'static str,
        pick: fn(bool) -> Pick,
    ) {
        let row = self.feature_row(parent, label);
        self.compact(
            row,
            glyph::ARROW_LEFT,
            "",
            choice(id, 0, false, Action::Creator(pick(false))),
        );

        self.feature_value(row, value);
        self.compact(
            row,
            glyph::ARROW_RIGHT,
            "",
            choice(id, 1, true, Action::Creator(pick(true))),
        );
    }

    pub(super) fn feature_value(&mut self, row: Entity, value: Phrase) {
        let label = self.tr(value);
        self.cmd.spawn((
            Text::new(label),
            tf_bold(
                self.kit.fonts,
                if label.chars().count() > 11 || self.shelf_extent().1 < self.kit.m.scaled(380.) {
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
    }
}
