//! Shared appearance values are signed offsets from each ancestry's build.
//! Keep the shell's pointer grab alive and adjust the preview in place.
use baylee_client_core::Phrase;
use baylee_client_kit::{
    controls::{self, Slider},
    px_fixed,
};
use baylee_client_table::shellkit::{KitHolds, focus::Stop};
use baylee_world_client_core::{Phase, WorldClient};
use baylee_world_protocol::Appearance;
use bevy::{
    input::keyboard::{Key, KeyboardInput},
    input_focus::InputFocus,
    prelude::*,
};

use crate::{input::ORDER, shell::Canvas};

#[derive(Component, Clone, Copy)]
pub(crate) enum Measure {
    Height,
    Fullness,
    Sculpt(usize),
}

impl Measure {
    fn limit(self) -> i16 {
        i16::from(match self {
            Self::Height => Appearance::MAX_HEIGHT,
            Self::Fullness => Appearance::MAX_FULLNESS,
            Self::Sculpt(_) => Appearance::MAX_SCULPT,
        })
    }

    pub(super) fn offset(self, position: u8) -> i8 {
        let value = (i16::from(position.min(100)) - 50) * self.limit();
        i8::try_from((value + value.signum() * 25) / 50).unwrap_or_default()
    }

    pub(super) fn position(self, offset: i16) -> u8 {
        let limit = self.limit();
        let value = offset.clamp(-limit, limit);
        u8::try_from(50 + value * 50 / limit).unwrap_or(50)
    }

    fn key(self, position: u8, key: &Key, step: i16) -> u8 {
        let current = i16::from(self.offset(position));
        self.position(match key {
            Key::ArrowLeft | Key::ArrowDown => current - step,
            Key::ArrowRight | Key::ArrowUp => current + step,
            Key::Home => -self.limit(),
            Key::End => self.limit(),
            Key::Enter | Key::Space => 0,
            _ => return position,
        })
    }
}

impl Canvas<'_, '_, '_> {
    pub(super) fn proportions(&mut self, parent: Entity, avatar: Appearance) {
        let height = Measure::Height;
        self.section(parent, self.tr(Phrase::WorldHeight), "");
        let row = controls::slider_with_readout(
            self.cmd,
            self.kit,
            height.position(i16::from(avatar.height)),
            (height, Stop::new(ORDER.name, "height")),
            |v| format!("{} %", 100 + i16::from(Measure::Height.offset(v))),
        );
        self.add_track(parent, row);

        let fullness = Measure::Fullness;
        let range = format!(
            "{} – {}",
            self.tr(Phrase::WorldBuildSlim),
            self.tr(Phrase::WorldBuildSturdy)
        );
        self.section(parent, self.tr(Phrase::WorldFullness), &range);
        let row = controls::slider_with_readout(
            self.cmd,
            self.kit,
            fullness.position(i16::from(avatar.fullness)),
            (fullness, Stop::new(ORDER.name, "fullness")),
            |v| Measure::Fullness.offset(v).to_string(),
        );
        self.add_track(parent, row);
    }

    pub(super) fn add_track(&mut self, parent: Entity, row: Entity) {
        // The circular thumb extends ten pixels to the left of the rail at
        // its minimum, inside a scroll viewport that clips all children.
        self.cmd
            .entity(row)
            .insert(ChildOf(parent))
            .entry::<Node>()
            .and_modify(|mut node| {
                node.padding.left = px_fixed(10.);
            });
    }
}

/// Sliders are local until Enter Adventure submits the appearance. Never
/// allow stale keyboard events or the previous screen to edit a saved hero.
pub(crate) fn adjust(
    client: Option<ResMut<WorldClient>>,
    holds: Res<KitHolds>,
    focus: Res<InputFocus>,
    keys: Option<Res<ButtonInput<Key>>>,
    mut keyboard: MessageReader<KeyboardInput>,
    mut sliders: Query<(Entity, &Measure, &mut Slider)>,
) {
    let Some(mut client) = client.filter(|c| {
        c.phase == Phase::Editor && c.selected.is_none() && !c.deck_builder && !holds.0
    }) else {
        keyboard.clear();
        return;
    };
    let step = if keys.is_some_and(|k| k.pressed(Key::Shift)) {
        10
    } else {
        1
    };
    for (entity, &measure, mut slider) in &mut sliders {
        if focus.get() == Some(entity) {
            for key in keyboard.read().filter(|k| k.state.is_pressed()) {
                let position = measure.key(slider.value, &key.logical_key, step);
                if position != slider.value {
                    slider.value = position;
                }
            }
        }
        if !slider.is_changed() || !slider.is_changed_after(slider.added()) {
            continue;
        }
        let value = measure.offset(slider.value);
        match measure {
            Measure::Height if client.appearance.height != value => {
                client.appearance.height = value;
            }
            Measure::Fullness if client.appearance.fullness != value => {
                client.appearance.fullness = value;
            }
            Measure::Sculpt(index) if client.face_editor.is_some() => {
                client.appearance.sculpt[index] = value;
            }
            _ => {}
        }
    }
    keyboard.clear();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_wire_value_survives_a_redraw_and_every_pixel_is_bounded() {
        for measure in [Measure::Height, Measure::Fullness, Measure::Sculpt(0)] {
            let limit = measure.limit();
            for value in -limit..=limit {
                assert_eq!(i16::from(measure.offset(measure.position(value))), value);
            }
            for position in 0..=100 {
                let offset = measure.offset(position);
                assert!(i16::from(offset).abs() <= limit);
                assert_eq!(offset, -measure.offset(100 - position));
            }
        }
    }
}
