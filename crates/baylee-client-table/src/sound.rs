//! Gameplay, chat and reward effects. Each recording is embedded and shared
//! through one lazy Bevy asset cache. A muted or headless session still
//! decides and drains the same events, without loading or decoding audio.

mod bank;
#[cfg(test)]
mod tests;
pub mod tower;

use crate::Duel;
use crate::prefs::Prefs;
use crate::settings::ClientSettings;
use bank::{Clip, Voice};
use baylee_client_core::cue::{Beat, Cue, Loudness};
use baylee_client_core::social::ChatCue;
use bevy::audio::{
    AudioPlayer, AudioSink, AudioSinkPlayback, AudioSource, PlaybackSettings, Volume,
};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use std::collections::BTreeMap;
use std::time::Duration;

/// One handle per clip on first audible use. Repeated and counted cues
/// reference the same bytes and only change playback parameters.
#[derive(Resource, Default)]
pub struct Voices {
    handles: BTreeMap<Clip, Handle<AudioSource>>,
    priority_cycle: usize,
}

/// Headless runs omit the audio plugin and need no cache.
pub fn voice_the_cues(mut commands: Commands, sources: Option<Res<Assets<AudioSource>>>) {
    if sources.is_some() {
        commands.init_resource::<Voices>();
    }
}

/// The same account preference and device mix for every short effect.
#[derive(SystemParam)]
pub struct Effects<'w, 's> {
    commands: Commands<'w, 's>,
    voices: Option<ResMut<'w, Voices>>,
    sources: Option<ResMut<'w, Assets<AudioSource>>>,
    prefs: Option<Res<'w, Prefs>>,
    settings: Option<Res<'w, ClientSettings>>,
    windows: Query<'w, 's, &'static Window, With<bevy::window::PrimaryWindow>>,
}

impl Effects<'_, '_> {
    fn play(&mut self, voice: Voice) -> bool {
        let level = self
            .prefs
            .as_ref()
            .map_or_else(Loudness::default, |p| p.all().sound);
        let mix = self.settings.as_ref().map_or(1.0, |s| {
            if voice.clip == Clip::Priority && !s.audio.priority_cue {
                return 0.0;
            }
            s.audio.effects_gain(crate::quality::focused(&self.windows))
        });
        if !level.audible() || mix <= 0.0 {
            return false;
        }
        let (Some(voices), Some(sources)) = (&mut self.voices, &mut self.sources) else {
            return false;
        };
        let handle = voices.handles.entry(voice.clip).or_insert_with(|| {
            sources.add(AudioSource {
                bytes: voice.clip.wav().into(),
            })
        });
        let mut settings = PlaybackSettings::DESPAWN
            .with_speed(voice.speed)
            .with_volume(Volume::Linear(voice.gain * level.gain() * mix));
        if let Some(ms) = voice.stop_ms {
            settings = settings.with_duration(Duration::from_millis(ms));
        }
        self.commands
            .spawn((EffectPlayback, AudioPlayer::new(handle.clone()), settings));
        true
    }

    /// Play a single chat notification for this batch of confirmed events.
    pub fn chat(&mut self, cues: &[ChatCue]) {
        if let Some(voice) = bank::chat(cues) {
            self.play(voice);
        }
    }
}

/// Keep the debounce clock current without waking the whole board.
pub fn tell_the_cues_the_time(time: Res<Time>, mut duel: ResMut<Duel>) {
    duel.bypass_change_detection()
        .cues
        .tell_time(time.elapsed_secs());
}

/// The music listens for priority cues that actually played.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct Duck {
    cues: u32,
}

impl Duck {
    /// A priority cue was played.
    pub fn cue(&mut self) {
        self.cues = self.cues.wrapping_add(1);
    }

    /// How many priority cues were played, wrapping.
    #[must_use]
    pub fn cues(&self) -> u32 {
        self.cues
    }
}

/// Drain in `DuelSet::Present`, after an automatic answer can withdraw its
/// question. Empty frames leave the duel's change tick untouched.
pub fn play_the_cues(mut duel: ResMut<Duel>, mut effects: Effects, mut duck: Option<ResMut<Duck>>) {
    if duel.cues.pending().is_empty() {
        return;
    }
    let beats = duel.cues.take();
    if effects.voices.is_none() {
        return;
    }
    for beat in audible(&beats) {
        let cycle = if beat.cue == Cue::YourMove
            && let Some(voices) = effects.voices.as_mut()
        {
            let cycle = voices.priority_cycle;
            voices.priority_cycle = cycle.wrapping_add(1);
            cycle
        } else {
            0
        };
        if effects.play(bank::duel(beat, cycle))
            && (beat.cue == Cue::YourMove || rank(beat.cue) <= 1)
            && let Some(duck) = duck.as_mut()
        {
            duck.cue();
        }
    }
}

/// Refusals, the clock and combat take precedence over incidental details.
fn rank(cue: Cue) -> u8 {
    match cue {
        Cue::Refused | Cue::FirstStrike | Cue::CombatStrike | Cue::ClockLow => 0,
        Cue::MyLifeLost | Cue::MyLifeGained => 1,
        Cue::TheirLifeLost | Cue::TheirLifeGained => 2,
        Cue::CreatureShrank => 3,
        Cue::CreatureGrew => 4,
        Cue::CardDrawn => 5,
        Cue::LandPlayed | Cue::SpellCast | Cue::Activated => 6,
        _ => 7,
    }
}

/// Endings play alone. Keep the highest-priority beats that fit under a
/// common peak ceiling, preserving their original event order.
fn audible(beats: &[Beat]) -> Vec<Beat> {
    if let Some(&ending) = beats.iter().find(|beat| beat.cue.ends_the_game()) {
        return vec![ending];
    }
    let mut wanted = beats.to_vec();
    wanted.sort_by_key(|beat| rank(beat.cue));
    let mut room = 1.0;
    wanted.retain(|beat| {
        let peak = bank::duel(*beat, 0).gain;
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
pub struct EffectPlayback;

/// Background mute and both volume switches also stop audible tails.
pub fn silence_effects(
    settings: Option<Res<ClientSettings>>,
    prefs: Option<Res<Prefs>>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut playing: Query<&mut AudioSink, With<EffectPlayback>>,
) {
    if playing.is_empty() {
        return;
    }
    let silent = settings
        .is_some_and(|s| s.audio.effects_gain(crate::quality::focused(&windows)) <= 0.0)
        || prefs.is_some_and(|p| !p.all().sound.audible());
    for mut sink in &mut playing {
        match (silent, sink.is_muted()) {
            (true, false) => sink.mute(),
            (false, true) => sink.unmute(),
            _ => {}
        }
    }
}
