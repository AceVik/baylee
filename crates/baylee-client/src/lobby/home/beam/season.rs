//! The season's place on the beam, among the server's chip and the others'.

use super::{Along, CHIP_INK, Size, chip, hit, label, sign};
use crate::ambience::{Feel, FeelBorder};
use crate::shellkit::controls::Kit;
use crate::shellkit::{ShellMetrics, tokens};
use baylee_client_core::i18n::Lang;
use bevy::prelude::*;

/// The season's present.
const PRESENT: Color = Color::srgb(0.941, 0.690, 0.314);

/// Where the season's calendar hangs its chip, for the module that has one
/// on this device to fill (`lobby/advent`).
#[derive(Component, Clone, Copy)]
pub(in crate::lobby) struct SeasonPlace {
    size: Size,
    metrics: ShellMetrics,
}

/// Keeps the place on this beam.
pub(super) fn keep(commands: &mut Commands, bar: Entity, kit: Kit, size: Size) {
    let place = SeasonPlace {
        size,
        metrics: kit.m,
    };
    let place = commands
        .spawn((place, Node::default(), Pickable::IGNORE))
        .id();
    commands.entity(bar).add_child(place);
}

/// How the season's chip stands.
pub(in crate::lobby) struct SeasonLook<'a, B: Bundle> {
    /// Its own sign.
    pub(in crate::lobby) mark: char,
    pub(in crate::lobby) words: &'a str,
    /// Marks the label, for whoever keeps its words fresh.
    pub(in crate::lobby) label: B,
    /// Whether it can be pressed; otherwise it stands quiet.
    pub(in crate::lobby) awake: bool,
}

impl SeasonPlace {
    /// The season's chip, which lies among the server's and the others'.
    /// Whoever calls puts its action on what this returns.
    pub(in crate::lobby) fn chip<B: Bundle>(
        &self,
        commands: &mut Commands,
        fonts: &crate::hud::UiFonts,
        lang: Lang,
        look: SeasonLook<'_, B>,
    ) -> Entity {
        let kit = Kit {
            fonts,
            m: self.metrics,
            language: lang,
        };
        let face = chip(commands, self.size);
        let (tone, ink) = if look.awake {
            (PRESENT, CHIP_INK)
        } else {
            commands.entity(face).remove::<(Feel, FeelBorder)>();
            (tokens::MUTED, tokens::MUTED)
        };
        let icon = sign(commands, kit, self.size, look.mark, tone);
        let name = label(commands, kit, self.size, look.words.to_owned(), ink);
        commands.entity(name).insert(look.label);
        commands.entity(face).add_children(&[icon, name]);
        let chip = hit(commands, kit, face, ());
        if look.awake {
            commands.entity(chip).insert(Along("advent"));
        }
        chip
    }
}
