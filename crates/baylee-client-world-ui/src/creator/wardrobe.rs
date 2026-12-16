//! The same swatches and cuts feed both the drafting controls and the stage.
use baylee_client_core::Phrase;
use baylee_client_kit::{Role, controls, feel::Feel, glyph, px_fixed, tokens};
use baylee_client_world::{
    CLOTH, EYES, FOX_FUR, FUR, HAIR, RIVER_SKIN, SKIN, STONE_SKIN, VAMPIRE_SKIN,
};
use baylee_world_protocol::{Appearance, Gender, People};
use bevy::prelude::*;

use super::Pick;
use crate::{
    input::{Action, Dye, button, choice},
    shell::Canvas,
};

impl Canvas<'_, '_, '_> {
    pub(super) fn wardrobe(&mut self, body: Entity, avatar: Appearance) {
        self.grooming(body, avatar);
        self.rule(body);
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
        let row = self.feature_row(body, Phrase::WorldStyle);
        self.compact(
            row,
            glyph::ARROW_LEFT,
            "",
            button("cut-before", Action::Haircut(false)),
        );
        self.feature_value(row, cut);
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
            let row = self.feature_row(body, Phrase::LookBeard);
            self.compact(
                row,
                glyph::ARROW_LEFT,
                "",
                choice("beard", 0, false, Action::Creator(Pick::Beard(false))),
            );
            self.feature_value(row, beards[usize::from(avatar.beard)]);
            self.compact(
                row,
                glyph::ARROW_RIGHT,
                "",
                choice("beard", 1, true, Action::Creator(Pick::Beard(true))),
            );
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
        self.note(row, self.tr(label), tokens::MUTED);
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
            let label = format!("{} · {}", self.tr(label), i + 1);
            self.cmd
                .entity(wrapper)
                .insert((ChildOf(row), AccessibleLabel::new(label)));
        }
    }
}
