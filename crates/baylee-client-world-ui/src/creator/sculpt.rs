//! The face magnifier temporarily replaces the identity controls. Each group
//! owns four consecutive offsets from the selected facial preset.
use baylee_client_core::Phrase;
use baylee_client_kit::{controls, fonts::tf_serif, glyph, px_fixed, tokens};
use baylee_client_table::shellkit::focus::Stop;
use baylee_world_client_core::{FaceEditor, FaceGroup, WorldClient};
use baylee_world_protocol::Appearance;
use bevy::prelude::*;

use super::{Pick, proportions::Measure};
use crate::{
    input::{Action, ORDER, button},
    shell::Canvas,
};

const LANDMARKS: [(Phrase, &str); 12] = [
    (Phrase::SculptWidth, "sculpt-width"),
    (Phrase::SculptJaw, "sculpt-jaw"),
    (Phrase::SculptChin, "sculpt-chin"),
    (Phrase::SculptCheeks, "sculpt-cheeks"),
    (Phrase::SculptEyeSize, "sculpt-eye-size"),
    (Phrase::SculptSpacing, "sculpt-spacing"),
    (Phrase::SculptTilt, "sculpt-tilt"),
    (Phrase::SculptBrow, "sculpt-brow"),
    (Phrase::SculptNoseWidth, "sculpt-nose-width"),
    (Phrase::SculptNoseLength, "sculpt-nose-length"),
    (Phrase::SculptMouth, "sculpt-mouth"),
    (Phrase::SculptLips, "sculpt-lips"),
];

pub(super) fn edit(client: &mut WorldClient, pick: Pick) -> bool {
    use FaceGroup::{Contours, Eyes, Profile};
    match pick {
        Pick::Sculpt if client.face_editor.is_none() => {
            client.face_editor = Some(FaceEditor {
                group: Contours,
                previous_zoom: client.preview_zoom,
            });
            client.preview_zoom = 4.;
        }
        Pick::SculptPage(next) => {
            if let Some(editor) = &mut client.face_editor {
                editor.group = match (editor.group, next) {
                    (Contours, true) | (Profile, false) => Eyes,
                    (Eyes, true) | (Contours, false) => Profile,
                    (Profile, true) | (Eyes, false) => Contours,
                };
            }
        }
        Pick::SculptReset if client.face_editor.is_some() => {
            client.appearance.sculpt.fill(0);
            // Sliders keep their pointer target during a drag. A deliberate
            // reset must also return all visible thumbs to their midpoint.
            client.revision = client.revision.wrapping_add(1);
        }
        Pick::SculptBack => client.close_face_editor(),
        _ => return false,
    }
    true
}

fn readout(position: u8) -> String {
    let value = Measure::Sculpt(0).value(position);
    if value > 0 {
        format!("+{value}")
    } else {
        value.to_string()
    }
}

impl Canvas<'_, '_, '_> {
    pub(super) fn sculpt(&mut self, body: Entity, group: FaceGroup, avatar: Appearance) {
        let (page, heading) = match group {
            FaceGroup::Contours => (0, Phrase::SculptShape),
            FaceGroup::Eyes => (1, Phrase::SculptEyes),
            FaceGroup::Profile => (2, Phrase::SculptProfile),
        };
        let row = self.row(body, 6.);
        self.compact(
            row,
            glyph::ARROW_LEFT,
            self.tr(Phrase::WorldFace),
            button("sculpt-back", Action::Creator(Pick::SculptBack)),
        );
        self.spacer(row);
        self.badge(row, &format!("{} / 3", page + 1), tokens::GOLD);
        let steps = self.row(body, 4.);
        for step in 0..3 {
            let colour = if step == page {
                tokens::GOLD
            } else {
                tokens::BRONZE.with_alpha(0.35)
            };
            self.cmd.spawn((
                Node {
                    height: self.kit.m.px(2.),
                    flex_grow: 1.,
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(colour),
                Pickable::IGNORE,
                ChildOf(steps),
            ));
        }
        self.sculpt_heading(body, heading);
        let first = page * 4;
        for (i, &(phrase, id)) in LANDMARKS[first..first + 4].iter().enumerate() {
            let index = first + i;
            let measure = Measure::Sculpt(index);
            let block = self.column(body, 0.);
            self.bold(block, self.tr(phrase), tokens::INK);
            let track = controls::slider_with_readout(
                self.cmd,
                self.kit,
                measure.position(i16::from(avatar.sculpt[index])),
                (measure, Stop::new(ORDER.name, id)),
                readout,
            );
            self.add_track(block, track);
        }
        self.age(body, avatar);
        self.rule(body);
        self.compact(
            body,
            glyph::REFRESH,
            self.tr(Phrase::SculptReset),
            button("sculpt-reset", Action::Creator(Pick::SculptReset)),
        );
    }

    fn sculpt_heading(&mut self, body: Entity, heading: Phrase) {
        let row = self.row(body, 4.);
        self.compact(
            row,
            glyph::ARROW_LEFT,
            "",
            button("sculpt-before", Action::Creator(Pick::SculptPage(false))),
        );
        self.cmd.spawn((
            Text::new(self.tr(heading)),
            tf_serif(self.kit.fonts, self.kit.m.text, 640),
            TextColor(tokens::GOLD),
            TextLayout::new(Justify::Center, bevy::text::LineBreak::WordOrCharacter),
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
            button("sculpt-after", Action::Creator(Pick::SculptPage(true))),
        );
    }
}
