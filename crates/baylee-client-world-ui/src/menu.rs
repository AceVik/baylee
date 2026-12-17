//! Local options never pause the realm or send player commands.
use crate::{
    input::{Action, ORDER, button},
    shell::Canvas,
};
use baylee_client_core::{Phrase, audiomix::Channel};
use baylee_client_kit::{
    controls::{self, Live, Slider, Weight},
    glyph, px_fixed, tokens,
};
use baylee_client_table::{settings::ClientSettings, shellkit::focus::Stop};
use baylee_client_world::{WorldCamera, WorldSun};
use bevy::{
    input::keyboard::{Key, KeyboardInput},
    input_focus::InputFocus,
    post_process::{bloom::Bloom, effect_stack::Vignette},
    prelude::*,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Page {
    Home,
    Audio,
    Graphics,
}

impl Page {
    pub(crate) fn back(self) -> Option<Self> {
        match self {
            Self::Home => None,
            Self::Audio | Self::Graphics => Some(Self::Home),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Switch {
    Mute,
    Background,
    Duck,
    Shadows,
}
impl Switch {
    pub(crate) fn apply(self, s: &mut ClientSettings) {
        let value = match self {
            Self::Mute => &mut s.audio.muted,
            Self::Background => &mut s.audio.mute_in_background,
            Self::Duck => &mut s.audio.lower_music,
            Self::Shadows => &mut s.adventure.shadows,
        };
        *value = !*value;
        s.save();
    }
}

#[derive(Component, Clone, Copy)]
pub(crate) enum Level {
    Master,
    Score,
    Effects,
    Trim(Channel),
    Dialogue,
    Bloom,
    Vignette,
}

impl Level {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn value(self, s: &ClientSettings) -> u8 {
        let level = match self {
            Self::Master => s.audio.master(),
            Self::Score if s.music.muted() => 0.,
            Self::Score => s.music.volume(),
            Self::Effects => s.audio.effects(),
            Self::Trim(c) => s.audio.channel(c),
            Self::Dialogue => return s.adventure.dialogue.min(100),
            Self::Bloom => return s.adventure.bloom.min(100),
            Self::Vignette => return s.adventure.vignette.min(100),
        };
        (level.clamp(0., 1.) * 100.).round() as u8
    }

    fn set(self, s: &mut ClientSettings, v: u8) {
        let level = f32::from(v) / 100.;
        match self {
            Self::Master => s.audio.set_master(level),
            Self::Score => {
                s.music.set_volume(level);
                s.music.set_muted(false);
            }
            Self::Effects => s.audio.set_effects(level),
            Self::Trim(c) => s.audio.set_channel(c, level),
            Self::Dialogue => s.adventure.dialogue = v,
            Self::Bloom => s.adventure.bloom = v,
            Self::Vignette => s.adventure.vignette = v,
        }
    }
}

pub(crate) fn adjust(
    mut settings: ResMut<ClientSettings>,
    outside: Res<baylee_client_table::outside::OuterKeys>,
    focus: Res<InputFocus>,
    keys: Option<Res<ButtonInput<Key>>>,
    mut events: MessageReader<KeyboardInput>,
    mut sliders: Query<(Entity, &Level, &mut Slider)>,
) {
    if outside.report {
        events.clear();
        return;
    }
    let step = if keys.is_some_and(|k| k.pressed(Key::Shift)) {
        10
    } else {
        1
    };
    let mut dirty = false;
    for (entity, &level, mut slider) in &mut sliders {
        if focus.get() == Some(entity) {
            for event in events.read().filter(|e| e.state.is_pressed()) {
                let next = match event.logical_key {
                    Key::ArrowLeft | Key::ArrowDown => slider.value.saturating_sub(step),
                    Key::ArrowRight | Key::ArrowUp => slider.value.saturating_add(step).min(100),
                    Key::Home => 0,
                    Key::End => 100,
                    _ => continue,
                };
                if slider.value != next {
                    slider.value = next;
                }
            }
        }
        if slider.is_changed_after(slider.added())
            && slider.is_changed()
            && level.value(&settings) != slider.value
        {
            level.set(&mut settings, slider.value);
            dirty = true;
        }
    }
    events.clear();
    if dirty {
        settings.save();
    }
}

/// Preserve the original strengths across slider edits, replace them when
/// a region creates a new camera. Never touch the duel or portrait lenses.
pub(crate) fn graphics(
    settings: Res<ClientSettings>,
    mut cameras: Query<(Entity, &mut Bloom, &mut Vignette), With<WorldCamera>>,
    mut suns: Query<&mut DirectionalLight, With<WorldSun>>,
    mut original: Local<Option<(Entity, f32, f32)>>,
) {
    let options = settings.adventure;
    for mut sun in &mut suns {
        if sun.shadow_maps_enabled != options.shadows {
            sun.shadow_maps_enabled = options.shadows;
        }
    }
    for (id, mut bloom, mut vignette) in &mut cameras {
        if original.is_some_and(|(previous, _, _)| previous != id) {
            *original = None;
        }
        let (_, b, v) = *original.get_or_insert((id, bloom.intensity, vignette.intensity));
        let glow = b * f32::from(options.bloom.min(100)) / 100.;
        let edge = v * f32::from(options.vignette.min(100)) / 100.;
        if (bloom.intensity - glow).abs() > f32::EPSILON {
            bloom.intensity = glow;
        }
        if (vignette.intensity - edge).abs() > f32::EPSILON {
            vignette.intensity = edge;
        }
    }
}

impl Canvas<'_, '_, '_> {
    pub(crate) fn options(&mut self, page: Page, s: &ClientSettings) {
        let m = self.kit.m;
        let pane = self.glass(
            self.root,
            Node {
                width: m.px(if page == Page::Home { 398. } else { 586. }),
                max_width: Val::Percent(94.),
                max_height: Val::Percent(92.),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px_fixed(m.pad)),
                row_gap: px_fixed(m.gap),
                ..default()
            },
        );
        let title = if page == Page::Home {
            Phrase::WorldMenu
        } else {
            Phrase::Settings
        };
        self.engrave(pane);
        let row = self.row(pane, 10.);
        let title_area = self.column(row, 0.);
        self.headline(title_area, glyph::GEAR, self.tr(title));
        self.close_icon(row);
        self.movable(pane, row);
        let body = self.scroller(pane);
        match page {
            Page::Home => {
                self.home_options(body);
                return;
            }
            Page::Audio => self.audio_options(body, s),
            Page::Graphics => self.graphics_options(body, s),
        }
        self.submit(
            pane,
            self.tr(Phrase::Back),
            button("back", Action::Menu(Page::Home)),
        );
    }

    fn home_options(&mut self, body: Entity) {
        self.body(body, self.tr(Phrase::WorldOnlineHint));
        self.submit(
            body,
            self.tr(Phrase::Continue),
            button("resume", Action::Close),
        );
        for (id, label, action) in [
            ("settings", Phrase::Settings, Action::Menu(Page::Audio)),
            ("graphics", Phrase::Graphics, Action::Menu(Page::Graphics)),
            ("exit", Phrase::BackToLobby, Action::Exit),
        ] {
            let text = self.tr(label);
            let row = controls::wide_button(
                self.cmd,
                self.kit,
                text,
                Weight::Secondary,
                Live::Yes,
                None,
                button(id, action),
            );
            self.cmd.entity(body).add_child(row);
        }
    }

    fn audio_options(&mut self, body: Entity, s: &ClientSettings) {
        self.section(body, self.tr(Phrase::SettingsAudioSection), "");
        for (id, label, level) in [
            ("master", Phrase::ShellMasterVolume, Level::Master),
            ("score", Phrase::RowMusic, Level::Score),
            (
                "ambient",
                Phrase::WorldAmbience,
                Level::Trim(Channel::Atmosphere),
            ),
            ("dialogue", Phrase::WorldVoice, Level::Dialogue),
            ("effects", Phrase::WorldEffects, Level::Effects),
            (
                "interface",
                Phrase::RowInterfaceLevel,
                Level::Trim(Channel::Interface),
            ),
            (
                "chat-level",
                Phrase::RowChatLevel,
                Level::Trim(Channel::Chat),
            ),
            (
                "battlefield",
                Phrase::RowBattlefieldLevel,
                Level::Trim(Channel::Battlefield),
            ),
        ] {
            self.fader(body, id, label, level, s);
        }
        self.toggle_option(
            body,
            "mute",
            Phrase::MuteAllAudio,
            Switch::Mute,
            s.audio.muted,
        );
        self.toggle_option(
            body,
            "background",
            Phrase::MuteInBackground,
            Switch::Background,
            s.audio.mute_in_background,
        );
        self.toggle_option(
            body,
            "duck",
            Phrase::RowLowerMusic,
            Switch::Duck,
            s.audio.lower_music,
        );
        self.compact(
            body,
            glyph::SUN,
            self.tr(Phrase::Graphics),
            button("graphics", Action::Menu(Page::Graphics)),
        );
    }

    fn graphics_options(&mut self, body: Entity, s: &ClientSettings) {
        self.section(body, self.tr(Phrase::Graphics), "");
        self.fader(body, "bloom", Phrase::WorldGlow, Level::Bloom, s);
        self.fader(body, "vignette", Phrase::WorldVignette, Level::Vignette, s);
        self.toggle_option(
            body,
            "shadows",
            Phrase::WorldShadows,
            Switch::Shadows,
            s.adventure.shadows,
        );
        self.compact(
            body,
            glyph::BELL,
            self.tr(Phrase::SettingsAudioSection),
            button("settings", Action::Menu(Page::Audio)),
        );
    }

    fn fader(
        &mut self,
        parent: Entity,
        id: &'static str,
        label: Phrase,
        level: Level,
        s: &ClientSettings,
    ) {
        let row = self.row(parent, 10.);
        let name = self.node(
            row,
            Node {
                width: Val::Percent(41.),
                flex_direction: FlexDirection::Column,
                flex_shrink: 0.,
                ..default()
            },
        );
        self.bold(name, self.tr(label), tokens::INK);
        let rail = self.node(
            row,
            Node {
                flex_grow: 1.,
                flex_basis: px_fixed(0.),
                min_width: px_fixed(0.),
                ..default()
            },
        );
        let slider = controls::slider(
            self.cmd,
            self.kit,
            level.value(s),
            (level, Stop::new(ORDER.name, id)),
        );
        self.cmd.entity(rail).add_child(slider);
    }

    fn toggle_option(
        &mut self,
        parent: Entity,
        id: &'static str,
        label: Phrase,
        which: Switch,
        on: bool,
    ) {
        let row = self.row(parent, 10.);
        let name = self.column(row, 0.);
        self.body(name, self.tr(label));
        let (icon, text) = if on {
            (glyph::CHECK, Phrase::SoundFull)
        } else {
            (glyph::MINUS, Phrase::SoundOff)
        };
        self.compact(row, icon, self.tr(text), button(id, Action::Switch(which)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_survive_muting_and_changing_the_master() {
        let mut settings = ClientSettings::default();
        for (level, value) in [
            (Level::Score, 31),
            (Level::Dialogue, 87),
            (Level::Trim(Channel::Atmosphere), 42),
            (Level::Effects, 0),
        ] {
            level.set(&mut settings, value);
        }
        Level::Master.set(&mut settings, 50);
        assert!((settings.audio.master_gain(true) - 0.25).abs() < f32::EPSILON);
        settings.audio.muted = true;
        assert!(settings.audio.master_gain(true).abs() < f32::EPSILON);
        assert_eq!(Level::Score.value(&settings), 31);
        assert_eq!(Level::Dialogue.value(&settings), 87);
        assert_eq!(Level::Trim(Channel::Atmosphere).value(&settings), 42);
        assert_eq!(Level::Effects.value(&settings), 0);
    }

    #[test]
    fn camera_edits_scale_the_region_once_and_leave_other_cameras_alone() {
        let mut app = App::new();
        app.init_resource::<ClientSettings>()
            .add_systems(Update, graphics);
        let sun = app
            .world_mut()
            .spawn((WorldSun, DirectionalLight::default()))
            .id();
        let other = app.world_mut().spawn(DirectionalLight::default()).id();
        let spawn = |app: &mut App, intensity| {
            app.world_mut()
                .spawn((
                    WorldCamera,
                    Bloom {
                        intensity,
                        ..default()
                    },
                    Vignette::default(),
                ))
                .id()
        };
        let first = spawn(&mut app, 0.2);
        app.world_mut()
            .resource_mut::<ClientSettings>()
            .adventure
            .bloom = 50;
        app.update();
        app.update();
        assert!((app.world().get::<Bloom>(first).unwrap().intensity - 0.1).abs() < f32::EPSILON);
        assert!(
            app.world()
                .get::<DirectionalLight>(sun)
                .unwrap()
                .shadow_maps_enabled
        );
        assert!(
            !app.world()
                .get::<DirectionalLight>(other)
                .unwrap()
                .shadow_maps_enabled
        );
        app.world_mut().despawn(first);
        let next = spawn(&mut app, 0.4);
        app.update();
        assert!((app.world().get::<Bloom>(next).unwrap().intensity - 0.2).abs() < f32::EPSILON);
    }
}
