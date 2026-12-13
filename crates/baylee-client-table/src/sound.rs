//! Gameplay, chat and reward effects. Each recording is embedded and shared
//! through one lazy Bevy asset cache. A muted or headless session still
//! decides and drains the same events, without loading or decoding audio.

mod balance;
mod bank;
mod duck;
#[cfg(test)]
mod tests;
pub mod tower;

use crate::Duel;
use crate::prefs::Prefs;
use crate::settings::ClientSettings;
use balance::{Pan, Recording};
use bank::{Clip, Voice};
use baylee_client_core::audiomix::{AudioMix, Channel};
use baylee_client_core::cue::{Beat, Cue, Loudness};
use baylee_client_core::social::ChatCue;
use bevy::audio::{AudioPlayer, AudioSink, AudioSinkPlayback, PlaybackSettings, Volume};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use std::collections::BTreeMap;
use std::time::Duration;

pub use duck::Duck;

/// Register the effect stream only on a device with audio enabled.
pub fn install(app: &mut App) {
    use bevy::audio::{AddAudioSource, AudioPlugin};
    if app.is_plugin_added::<AudioPlugin>() {
        app.add_audio_source::<balance::Recording>();
    }
}

/// One handle per clip and pan on first audible use. Repeated and counted cues
/// reference the same bytes and only change playback parameters.
#[derive(Resource, Default)]
pub struct Voices {
    handles: BTreeMap<Recording, Handle<Recording>>,
    priority_cycle: usize,
}

/// Headless runs omit the audio plugin and need no cache.
pub(crate) fn voice_the_cues(mut commands: Commands, sources: Option<Res<Assets<Recording>>>) {
    if sources.is_some() {
        commands.init_resource::<Voices>();
    }
}

/// The same account preference and device mix for every short effect.
#[derive(SystemParam)]
pub struct Effects<'w, 's> {
    commands: Commands<'w, 's>,
    voices: Option<ResMut<'w, Voices>>,
    sources: Option<ResMut<'w, Assets<Recording>>>,
    prefs: Option<Res<'w, Prefs>>,
    settings: Option<Res<'w, ClientSettings>>,
    windows: Query<'w, 's, &'static Window, With<bevy::window::PrimaryWindow>>,
}

impl Effects<'_, '_> {
    fn mix(&self) -> AudioMix {
        self.settings
            .as_ref()
            .map_or_else(AudioMix::default, |s| s.audio)
    }

    fn play(&mut self, voice: Voice, channel: Channel, pan: Pan) -> bool {
        let playback = EffectPlayback { voice, channel };
        let gain = playback.gain(
            self.mix(),
            self.prefs.as_deref(),
            crate::quality::focused(&self.windows),
        );
        if gain <= 0.0 {
            return false;
        }
        let (Some(voices), Some(sources)) = (&mut self.voices, &mut self.sources) else {
            return false;
        };
        let recording = Recording(voice.clip, pan);
        let handle = voices
            .handles
            .entry(recording)
            .or_insert_with(|| sources.add(recording));
        let mut settings = PlaybackSettings::DESPAWN
            .with_speed(voice.speed)
            .with_volume(Volume::Linear(gain));
        if let Some(ms) = voice.stop_ms {
            settings = settings.with_duration(Duration::from_millis(ms));
        }
        self.commands
            .spawn((playback, AudioPlayer(handle.clone()), settings));
        true
    }

    /// Play a single chat notification for this batch of confirmed events.
    pub fn chat(&mut self, cues: &[ChatCue]) {
        if let Some(voice) = bank::chat(cues) {
            self.play(voice, Channel::Chat, Pan::default());
        }
    }

    /// A short, representative sound when a group slider comes to rest.
    pub fn preview(&mut self, channel: Channel) {
        let voice = match channel {
            Channel::Interface => Clip::Select.at(0.16, 1.0),
            Channel::Chat => Clip::Whisper.at(0.16, 1.0),
            Channel::Battlefield => Clip::Land.at(0.17, 1.0),
            Channel::Atmosphere => Clip::Turn.at(0.14, 1.0),
        };
        self.play(voice, channel, Pan::default());
    }

    /// A quiet page turn or a drawer opening in the lobby.
    pub fn navigate(&mut self, drawer: bool) {
        let voice = if drawer {
            Clip::Clasp.at(0.095, 0.89)
        } else {
            Clip::Tab.at(0.085, 1.04)
        };
        self.play(voice, Channel::Interface, Pan::default());
    }
}

/// Keep the debounce clock current without waking the whole board.
pub fn tell_the_cues_the_time(time: Res<Time>, mut duel: ResMut<Duel>) {
    duel.bypass_change_detection()
        .cues
        .tell_time(time.elapsed_secs());
}

fn group(cue: Cue) -> Channel {
    match cue {
        Cue::YourMove | Cue::Refused | Cue::ClockLow => Channel::Interface,
        Cue::GameWon
        | Cue::GameLost
        | Cue::GameDrawn
        | Cue::TurnPassed
        | Cue::Day
        | Cue::Night
        | Cue::Crowned
        | Cue::Initiative => Channel::Atmosphere,
        _ => Channel::Battlefield,
    }
}

/// Drain in `DuelSet::Present`, after an automatic answer can withdraw its
/// question. Empty frames leave the duel's change tick untouched.
pub fn play_the_cues(
    mut duel: ResMut<Duel>,
    mut effects: Effects,
    mut duck: Option<ResMut<Duck>>,
    shown: Option<Res<crate::table::ShownRig>>,
    ui: Option<Res<UiScale>>,
) {
    if duel.cues.pending().is_empty() {
        return;
    }
    let beats = duel.cues.take();
    if effects.voices.is_none() {
        return;
    }
    let mix = effects.mix();
    let lens = shown
        .and_then(|shown| shown.rig())
        .zip(effects.windows.single().ok())
        .map(|(rig, window)| {
            crate::table::Lens::new(rig, crate::hud::scale::space(window, ui.as_deref()))
        });
    let text = effects
        .settings
        .as_ref()
        .map_or(1.0, |s| s.text_size.factor());
    for beat in audible(&beats, mix) {
        let cycle = if beat.cue == Cue::YourMove
            && let Some(voices) = effects.voices.as_mut()
        {
            let cycle = voices.priority_cycle;
            voices.priority_cycle = cycle.wrapping_add(1);
            cycle
        } else {
            0
        };
        let channel = group(beat.cue);
        let pan = Pan::on_table(beat, &duel, lens.as_ref(), text);
        if effects.play(bank::duel(beat, cycle), channel, pan)
            && mix.lower_music
            && let Some(duck) = duck.as_mut()
        {
            let account = effects
                .prefs
                .as_ref()
                .map_or_else(Loudness::default, |p| p.all().sound);
            duck.hear(
                beat.cue,
                mix.channel(channel) * mix.effects() * account.gain(),
            );
        }
    }
}

/// Refusals, the clock and combat take precedence over incidental details.
fn rank(cue: Cue) -> u8 {
    match cue {
        Cue::Refused | Cue::FirstStrike | Cue::CombatStrike | Cue::ClockLow => 0,
        Cue::MyLifeLost | Cue::MyLifeGained | Cue::Countered => 1,
        Cue::TheirLifeLost | Cue::TheirLifeGained => 2,
        Cue::CreatureShrank => 3,
        Cue::CreatureGrew | Cue::Crowned | Cue::Initiative => 4,
        Cue::CardDrawn | Cue::Discarded => 5,
        Cue::LandPlayed | Cue::SpellCast | Cue::Activated => 6,
        _ => 7,
    }
}

/// Endings play alone. Keep the highest-priority beats that fit under a
/// common peak ceiling, preserving their original event order.
fn audible(beats: &[Beat], mix: AudioMix) -> Vec<Beat> {
    if let Some(&ending) = beats.iter().find(|beat| beat.cue.ends_the_game()) {
        return vec![ending];
    }
    let mut wanted = beats.to_vec();
    wanted.sort_by_key(|beat| rank(beat.cue));
    let mut room = 1.0;
    wanted.retain(|beat| {
        let trim = mix.channel(group(beat.cue));
        let peak = if beat.cue == Cue::YourMove && !mix.priority_cue {
            0.0
        } else {
            bank::duel(*beat, 0).gain * trim * trim
        };
        if peak > room {
            return false;
        }
        room -= peak;
        true
    });
    wanted.sort_by_key(|beat| beats.iter().position(|b| b == beat).unwrap_or_default());
    wanted
}

/// A playing short cue. The music mixer has its own lifecycle.
#[derive(Component)]
pub struct EffectPlayback {
    voice: Voice,
    channel: Channel,
}

impl EffectPlayback {
    fn gain(&self, mix: AudioMix, prefs: Option<&Prefs>, focused: bool) -> f32 {
        if self.voice.clip == Clip::Priority && !mix.priority_cue {
            return 0.0;
        }
        let level = prefs.map_or_else(Loudness::default, |p| p.all().sound);
        self.voice.gain * level.gain() * mix.channel_gain(self.channel, focused)
    }
}

/// Apply live changes and background mute to already playing tails.
pub fn silence_effects(
    settings: Option<Res<ClientSettings>>,
    prefs: Option<Res<Prefs>>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut playing: Query<(&EffectPlayback, &mut AudioSink)>,
) {
    if playing.is_empty() {
        return;
    }
    let mix = settings.map_or_else(AudioMix::default, |s| s.audio);
    let focused = crate::quality::focused(&windows);
    for (playing, mut sink) in &mut playing {
        let gain = playing.gain(mix, prefs.as_deref(), focused);
        if (sink.volume().to_linear() - gain).abs() > f32::EPSILON {
            sink.set_volume(Volume::Linear(gain));
        }
    }
}
