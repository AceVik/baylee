//! Keep the preview and the deck controls in view at laptop sizes.
use baylee_client_core::Phrase;
use baylee_client_kit::{Role, glyph, px_fixed, scroll::WheelScrolls, tokens};
use baylee_world_client_core::WorldClient;
use baylee_world_protocol::{Gender, NAME_LIMIT};
use bevy::prelude::*;

use super::{Pick, actions};
use crate::{
    input::{Action, button, choice},
    shell::Canvas,
};

impl Canvas<'_, '_, '_> {
    pub(super) fn identity(&mut self, client: &WorldClient) {
        let m = self.kit.m;
        // Anchor the name field even if an error appears beneath it.
        let clearance = m.hit + m.scaled(44.);
        let top = (self.size.y * 0.5 - m.scaled(262.)).max(clearance);
        let pane = self.glass(
            self.root,
            Node {
                position_type: PositionType::Absolute,
                right: m.px(20.),
                top: px_fixed(top),
                width: m.px(294.),
                max_width: Val::Percent(23.),
                max_height: px_fixed((self.size.y - top - clearance).max(2. * m.hit)),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px_fixed(m.pad)),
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
                row_gap: m.px(if self.size.y < m.scaled(800.) { 5. } else { 7. }),
                ..default()
            },
        );
        self.section(
            body,
            self.tr(Phrase::WorldHeroName),
            &format!("2–{NAME_LIMIT}"),
        );
        self.name_field(body, client);
        if let Some(reason) = actions::name_error(client).filter(|_| !client.name.trim().is_empty())
        {
            self.note(body, self.tr(reason), tokens::DANGER);
        }
        let avatar = client.appearance;
        let gender = match avatar.gender {
            Gender::Neutral => Phrase::WorldGenderNeutral,
            Gender::Masculine => Phrase::WorldGenderMasculine,
            Gender::Feminine => Phrase::WorldGenderFeminine,
        };
        self.feature(body, Phrase::WorldGender, gender, "gender", Pick::Gender);
        let face = match avatar.face {
            1 => Phrase::WorldFaceAngular,
            2 => Phrase::WorldFaceSoft,
            3 => Phrase::WorldFaceWeathered,
            _ => Phrase::WorldBalanced,
        };
        self.feature(body, Phrase::WorldFace, face, "face", Pick::Face);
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
        self.spacer(row);
        self.bold(row, self.tr(value), tokens::INK);
        self.spacer(row);
        self.compact(
            row,
            glyph::ARROW_RIGHT,
            "",
            choice(id, 1, true, Action::Creator(pick(true))),
        );
    }
}
