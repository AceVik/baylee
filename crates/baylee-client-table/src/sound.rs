//! Gameplay, chat and reward effects. Each recording is embedded and shared
//! through one lazy Bevy asset cache. A muted or headless session still
//! decides and drains the same events, without loading or decoding audio.

mod balance;
mod bank;
mod call;
mod duck;
#[cfg(test)]
mod tests;
pub mod tower;

use crate::prefs::Prefs;
use crate::settings::ClientSettings;
use crate::{Duel, elimination::Bursts};
use balance::{Pan, Recording};
use bank::{Clip, Voice};
use baylee_client_core::audiomix::{AudioMix, Channel};
use baylee_client_core::cue::{Beat, Cue, Loudness};
use baylee_client_core::lobby::home::Thing;
use baylee_client_core::social::ChatCue;
use baylee_dice::throw::Contact;
use bevy::audio::{AudioPlayer, AudioSink, AudioSinkPlayback, PlaybackSettings, Volume};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use std::collections::BTreeMap;
use std::time::Duration;

pub use call::{CallSound, CallTone};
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

/// One attack for all plates broken in one frame. A lone plate sounds
/// from its last screen position, a simultaneous group from the centre.
#[derive(Default)]
pub(crate) struct Finale {
    attack: Option<Pan>,
    verdict: Option<Beat>,
}

impl Finale {
    pub(crate) fn strike(&mut self, x: f32, width: f32) {
        self.attack = Some(if self.attack.is_some() {
            Pan::default()
        } else {
            Pan::at(x, width)
        });
    }

    pub(crate) fn pending(&self, light: Option<f32>) -> bool {
        self.attack.is_some() || (light.is_some_and(|x| x > 0.) && self.verdict.is_some())
    }

    fn arrange(
        &mut self,
        light: Option<f32>,
        effects: &mut Effects,
        playing: &Query<&EffectPlayback>,
        beats: &mut Vec<Beat>,
    ) -> f32 {
        // Adjacent frames of the same exchange can eliminate different
        // seats. Do not layer the same bass attack over itself. The audio
        // always runs at its recorded pitch, regardless of visual speed.
        let wave = Clip::ManaBurst.at(0.159, 1.);
        let pan = self.attack.take();
        let sounding = playing.iter().any(|p| p.voice.clip == wave.clip)
            || pan.is_some_and(|at| effects.play(wave, Channel::Battlefield, at));

        if sounding
            && light == Some(0.)
            && let Some(&ending) = beats.iter().find(|beat| beat.cue.ends_the_game())
        {
            // Only defer a verdict that could be heard now. Unmuting during
            // the build-up must not resurrect a notification.
            let playback = EffectPlayback {
                voice: bank::duel(ending, 0),
                group: Group::Mixed(group(ending.cue)),
            };
            if effects.voices.is_some() && effects.gain(&playback) > 0. {
                self.verdict = Some(ending);
            }
            beats.clear();
        } else if light.is_some_and(|x| x > 0.)
            && let Some(ending) = self.verdict.take()
        {
            beats.push(ending);
        }
        if sounding { 1. - wave.gain } else { 1. }
    }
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

    fn gain(&self, playback: &EffectPlayback) -> f32 {
        playback.gain(
            self.settings.as_deref(),
            self.prefs.as_deref(),
            crate::quality::focused(&self.windows),
        )
    }

    fn play(&mut self, voice: Voice, channel: Channel, pan: Pan) -> bool {
        self.start(voice, Group::Mixed(channel), pan).is_some()
    }

    /// Starts a voice that can be heard, `None` where it cannot.
    fn start(&mut self, voice: Voice, group: Group, pan: Pan) -> Option<Entity> {
        let playback = EffectPlayback { voice, group };
        let gain = self.gain(&playback);
        if gain <= 0.0 {
            return None;
        }
        let (voices, sources) = (self.voices.as_mut()?, self.sources.as_mut()?);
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
        let playing = self
            .commands
            .spawn((playback, AudioPlayer(handle.clone()), settings));
        Some(playing.id())
    }

    /// A die, or a coin, touches the felt: the `die`th of `of` on the table,
    /// at `side` from 0 on the left to 1 on the right. The throw says when
    /// and how hard.
    pub(crate) fn die_contact(
        &mut self,
        contact: Contact,
        coin: bool,
        (die, of): (usize, usize),
        side: f32,
    ) {
        self.play(
            bank::die(contact, coin, die, of),
            Channel::Battlefield,
            Pan::at(side, 1.0),
        );
    }

    /// The turn hand passes a peg of the dial, running out on who begins:
    /// `speed` from 1 as fast as it searched to 0 at rest.
    pub(crate) fn peg(&mut self, speed: f32) {
        self.play(bank::peg(speed), Channel::Battlefield, Pan::default());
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

    /// The aperture returning to the lobby, once when the cover appears.
    pub fn homeward(&mut self) {
        self.play(
            Clip::Homeward.at(0.0557, 1.0),
            Channel::Atmosphere,
            Pan::default(),
        );
    }

    /// Opens a thing on the lobby's painted tables.
    pub fn open(&mut self, thing: Thing) {
        if let Some(voice) = bank::thing(thing) {
            self.play(voice, Channel::Interface, Pan::default());
        }
    }

    /// A burst of the new year's fireworks ([`bank::burst`]), `side` from 0 at
    /// the window's left to 1 at its right.
    pub fn firework(&mut self, of: u8, large: f32, side: f32) {
        self.play(
            bank::burst(of, large),
            Channel::Atmosphere,
            Pan::at(side, 1.0),
        );
    }

    /// A rocket on its way up.
    pub fn rocket(&mut self, side: f32) {
        self.play(
            Clip::Rocket.at(0.022, 1.0),
            Channel::Atmosphere,
            Pan::at(side, 1.0),
        );
    }

    /// Presses what cannot be entered now.
    pub fn refuse(&mut self) {
        self.play(
            Clip::Refused.at(0.24, 1.0),
            Channel::Interface,
            Pan::default(),
        );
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
        | Cue::Initiative
        | Cue::MyRingTempts
        | Cue::TheirRingTempts
        | Cue::MyRoomEntered
        | Cue::TheirRoomEntered
        | Cue::MyDungeonCompleted
        | Cue::TheirDungeonCompleted => Channel::Atmosphere,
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
    mut bursts: Option<ResMut<Bursts>>,
    playing: Query<&EffectPlayback>,
) {
    let light = bursts.as_ref().and_then(|b| b.reveal());
    if duel.cues.pending().is_empty() && !bursts.as_ref().is_some_and(|b| b.sound.pending(light)) {
        return;
    }
    // Keep diagnostics current even if the verdict will only be heard
    // after the wave, or if this client has no audio device.
    let mut beats = if duel.cues.pending().is_empty() {
        Vec::new()
    } else {
        duel.cues.take()
    };
    let room = bursts.as_mut().map_or(1., |bursts| {
        bursts
            .bypass_change_detection()
            .sound
            .arrange(light, &mut effects, &playing, &mut beats)
    });
    if beats.is_empty() || effects.voices.is_none() {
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
    for beat in audible(&beats, mix, room) {
        // What comes often never sounds twice alike.
        let cycle = if matches!(
            beat.cue,
            Cue::YourMove | Cue::MyRoomEntered | Cue::TheirRoomEntered
        ) && let Some(voices) = effects.voices.as_mut()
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
            duck.hear(beat.cue, mix.channel(channel) * account.gain());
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
        Cue::CreatureGrew
        | Cue::Crowned
        | Cue::Initiative
        | Cue::MyRingTempts
        | Cue::TheirRingTempts
        | Cue::MyDungeonCompleted
        | Cue::TheirDungeonCompleted => 4,
        Cue::CardDrawn | Cue::Discarded => 5,
        Cue::LandPlayed | Cue::SpellCast | Cue::Activated => 6,
        _ => 7,
    }
}

/// Endings play alone. Keep the highest-priority beats that fit under a
/// common peak ceiling, preserving their original event order.
fn audible(beats: &[Beat], mix: AudioMix, mut room: f32) -> Vec<Beat> {
    if let Some(&ending) = beats.iter().find(|beat| beat.cue.ends_the_game()) {
        return vec![ending];
    }
    let mut wanted = beats.to_vec();
    wanted.sort_by_key(|beat| rank(beat.cue));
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

/// What a sound's loudness hangs on.
#[derive(Clone, Copy)]
enum Group {
    /// One of the device's four groups, and the account's table sounds.
    Mixed(Channel),
    Call(CallSound),
}

/// A playing short cue. The music mixer has its own lifecycle.
#[derive(Component)]
pub struct EffectPlayback {
    voice: Voice,
    group: Group,
}

impl EffectPlayback {
    fn gain(&self, settings: Option<&ClientSettings>, prefs: Option<&Prefs>, focused: bool) -> f32 {
        let mix = settings.map_or_else(AudioMix::default, |s| s.audio);
        let channel = match self.group {
            Group::Mixed(channel) => channel,
            Group::Call(sound) => return self.voice.gain * sound.gain(mix, settings),
        };
        if self.voice.clip == Clip::Priority && !mix.priority_cue {
            return 0.0;
        }
        let level = prefs.map_or_else(Loudness::default, |p| p.all().sound);
        self.voice.gain * level.gain() * mix.channel_gain(channel, focused)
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
    let focused = crate::quality::focused(&windows);
    for (playing, mut sink) in &mut playing {
        let gain = playing.gain(settings.as_deref(), prefs.as_deref(), focused);
        if (sink.volume().to_linear() - gain).abs() > f32::EPSILON {
            sink.set_volume(Volume::Linear(gain));
        }
    }
}
