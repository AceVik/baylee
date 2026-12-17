//! Age is an absolute value. Other measures are offsets from the preset.
//! Keep the shell's pointer grab alive and adjust the preview in place.
use baylee_client_core::Phrase;
use baylee_client_kit::{
    controls::{self, Slider},
    px_fixed, tokens,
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
    Age,
    Height,
    Fullness,
    Sculpt(usize),
}

impl Measure {
    fn bounds(self) -> (i16, i16) {
        let limit = i16::from(match self {
            Self::Age => {
                return (
                    i16::from(Appearance::MIN_AGE),
                    i16::from(Appearance::MAX_AGE),
                );
            }
            Self::Height => Appearance::MAX_HEIGHT,
            Self::Fullness => Appearance::MAX_FULLNESS,
            Self::Sculpt(_) => Appearance::MAX_SCULPT,
        });
        (-limit, limit)
    }

    pub(super) fn value(self, position: u8) -> i16 {
        let (min, max) = self.bounds();
        let value = 100 * min + i16::from(position.min(100)) * (max - min);
        (value + value.signum() * 50) / 100
    }

    pub(super) fn position(self, value: i16) -> u8 {
        let (min, max) = self.bounds();
        let span = max - min;
        let distance = value.clamp(min, max) - min;
        u8::try_from((distance * 100 + span / 2) / span).unwrap_or(50)
    }

    fn key(self, position: u8, key: &Key, step: i16) -> u8 {
        let current = self.value(position);
        let (min, max) = self.bounds();
        self.position(match key {
            Key::ArrowLeft | Key::ArrowDown => current - step,
            Key::ArrowRight | Key::ArrowUp => current + step,
            Key::Home => min,
            Key::End => max,
            Key::Enter | Key::Space if matches!(self, Self::Age) => {
                i16::from(Appearance::default().apparent_age())
            }
            Key::Enter | Key::Space => 0,
            _ => return position,
        })
    }
}

impl Canvas<'_, '_, '_> {
    fn measure_group(&mut self, parent: Entity, title: Phrase, range: &str) -> Entity {
        let m = self.kit.m;
        if self.size.y >= m.scaled(980.) {
            let group = self.column(parent, 0.);
            self.section(group, self.tr(title), range);
            return group;
        }
        let row = self.row(parent, 3.);
        let caption = self.node(
            row,
            Node {
                width: m.px(if self.shelf_extent().1 < m.scaled(365.) {
                    115.
                } else {
                    142.
                }),
                flex_direction: FlexDirection::Column,
                flex_shrink: 0.,
                ..default()
            },
        );
        self.note(caption, self.tr(title), tokens::INK);
        if !range.is_empty() {
            self.note(caption, range, tokens::MUTED);
        }
        let slider = self.column(row, 0.);
        self.cmd
            .entity(slider)
            .entry::<Node>()
            .and_modify(|mut node| node.flex_basis = px_fixed(0.));
        slider
    }

    pub(super) fn age(&mut self, parent: Entity, avatar: Appearance) {
        let age = Measure::Age;
        let range = format!("{} – {}", Appearance::MIN_AGE, Appearance::MAX_AGE);
        let group = self.measure_group(parent, Phrase::SculptAge, &range);
        let row = controls::slider_with_readout(
            self.cmd,
            self.kit,
            age.position(i16::from(avatar.apparent_age())),
            (age, Stop::new(ORDER.name, "age")),
            |v| Measure::Age.value(v).to_string(),
        );
        self.add_track(group, row);
    }

    pub(super) fn proportions(&mut self, parent: Entity, avatar: Appearance) {
        let height = Measure::Height;
        let group = self.measure_group(parent, Phrase::WorldHeight, "");
        let row = controls::slider_with_readout(
            self.cmd,
            self.kit,
            height.position(i16::from(avatar.height)),
            (height, Stop::new(ORDER.name, "height")),
            |v| format!("{} %", 100 + Measure::Height.value(v)),
        );
        self.add_track(group, row);

        let fullness = Measure::Fullness;
        let range = format!(
            "{} – {}",
            self.tr(Phrase::WorldBuildSlim),
            self.tr(Phrase::WorldBuildSturdy)
        );
        let group = self.measure_group(parent, Phrase::WorldFullness, &range);
        let row = controls::slider_with_readout(
            self.cmd,
            self.kit,
            fullness.position(i16::from(avatar.fullness)),
            (fullness, Stop::new(ORDER.name, "fullness")),
            |v| Measure::Fullness.value(v).to_string(),
        );
        self.add_track(group, row);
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
    outside: Res<baylee_client_table::outside::OuterKeys>,
    focus: Res<InputFocus>,
    keys: Option<Res<ButtonInput<Key>>>,
    mut keyboard: MessageReader<KeyboardInput>,
    mut sliders: Query<(Entity, &Measure, &mut Slider)>,
) {
    let Some(mut client) = client.filter(|c| {
        c.phase == Phase::Editor
            && c.selected.is_none()
            && !c.deck_builder
            && !holds.0
            && !outside.report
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
        let value = measure.value(slider.value);
        if matches!(measure, Measure::Age) {
            if let Ok(age) = u8::try_from(value) {
                client.appearance.age = age;
            }
            continue;
        }
        let Ok(value) = i8::try_from(value) else {
            continue;
        };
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
        for measure in [
            Measure::Age,
            Measure::Height,
            Measure::Fullness,
            Measure::Sculpt(0),
        ] {
            let (min, max) = measure.bounds();
            for value in min..=max {
                assert_eq!(measure.value(measure.position(value)), value);
            }
            for position in 0..=100 {
                let value = measure.value(position);
                assert!((min..=max).contains(&value));
                if min == -max {
                    assert_eq!(value, -measure.value(100 - position));
                }
            }
        }
    }
}
