//! How loud this device plays: the overall volume, the groups of sounds, and
//! whether it falls silent behind other windows.
//!
//! Kept with the device beside the music's own level (`music::MusicLevel`),
//! for the reason that one gives: it applies before anybody has signed in.
//! The account's `Preferences::sound` (`cue::Loudness`, off, half or full)
//! stays what it is — a coarse switch that travels with the player — and the
//! four groups here are this machine's fine levels under it.
//!
//! Volumes are 0 to 1 on the slider and squared on the way to the speaker,
//! as the music's is: the ear hears amplitude roughly as its logarithm, so a
//! linear slider would do all its work in its first quarter.

use serde::{Deserialize, Serialize};

/// The groups of sounds a player sets one by one. Routing belongs
/// to the event: the same recording can be heard in a shop and during play.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Channel {
    /// Menus, purchases, priority, clocks and feedback on a refused action.
    Interface,
    /// Incoming messages, invitations and confirmed sends.
    Chat,
    /// Cards, abilities, combat, counters and life totals.
    Battlefield,
    /// Transitions, verdicts, Tower milestones and reward reveals.
    Atmosphere,
}

/// The device's volumes.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(from = "Stored")]
#[allow(
    clippy::struct_excessive_bools,
    reason = "independent device switches kept flat for existing settings files"
)]
pub struct AudioMix {
    master: f32,
    interface: f32,
    chat: f32,
    battlefield: f32,
    atmosphere: f32,
    /// Make brief room in the soundtrack for audible, important game cues.
    pub lower_music: bool,
    /// Mutes every channel while keeping its level.
    pub muted: bool,
    /// Silence while another window has the focus.
    pub mute_in_background: bool,
    /// Whether the priority cue (`cue::Cue::YourMove`) is played on this
    /// device (DESIGN-v7 §4.5, D22). Off, the cue is still decided and
    /// reported (`/state.last_cue`), and nothing is played: the
    /// `Loudness::Off` discipline, one cue wide. Never gated by the music,
    /// which is a different knob. On by default, and a file from before it
    /// reads on.
    pub priority_cue: bool,
    /// What is left of every sound while a voice is recorded (nothing) or
    /// heard (a little). Of the moment, so never in the file.
    #[serde(skip)]
    pub beside_a_voice: f32,
}

/// The mix as a settings file holds it. Until 22.12.2026 a file also had
/// `effects`, a combined level over the four groups; it is folded into them
/// here, so every sound keeps the gain it had, and is not written again. A
/// client from before that reads the new file at the same gain, because its
/// own `effects` starts at full.
#[derive(Deserialize)]
#[serde(default)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "the file's own flat switches"
)]
struct Stored {
    master: f32,
    effects: f32,
    interface: f32,
    chat: f32,
    battlefield: f32,
    atmosphere: f32,
    lower_music: bool,
    muted: bool,
    mute_in_background: bool,
    priority_cue: bool,
}

impl Default for Stored {
    fn default() -> Self {
        let mix = AudioMix::default();
        Self {
            master: mix.master,
            effects: 1.0,
            interface: mix.interface,
            chat: mix.chat,
            battlefield: mix.battlefield,
            atmosphere: mix.atmosphere,
            lower_music: mix.lower_music,
            muted: mix.muted,
            mute_in_background: mix.mute_in_background,
            priority_cue: mix.priority_cue,
        }
    }
}

impl From<Stored> for AudioMix {
    fn from(file: Stored) -> Self {
        let effects = level(file.effects, 1.0);
        let group = |own: f32| level(own, 1.0) * effects;
        Self {
            master: level(file.master, 1.0),
            interface: group(file.interface),
            chat: group(file.chat),
            battlefield: group(file.battlefield),
            atmosphere: group(file.atmosphere),
            lower_music: file.lower_music,
            muted: file.muted,
            mute_in_background: file.mute_in_background,
            priority_cue: file.priority_cue,
            beside_a_voice: 1.0,
        }
    }
}

impl Default for AudioMix {
    /// Everything at full and audible in the background: what this client did
    /// before the knobs existed.
    fn default() -> Self {
        Self {
            master: 1.0,
            interface: 1.0,
            chat: 1.0,
            battlefield: 1.0,
            atmosphere: 1.0,
            lower_music: true,
            muted: false,
            mute_in_background: false,
            priority_cue: true,
            beside_a_voice: 1.0,
        }
    }
}

/// A slider value kept from 0 to 1; anything that is not a number reads as
/// `fallback`.
fn level(value: f32, fallback: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        fallback
    }
}

impl AudioMix {
    /// The overall volume the slider shows, 0 to 1.
    #[must_use]
    pub fn master(self) -> f32 {
        level(self.master, 1.0)
    }

    /// The group's volume the slider shows, 0 to 1.
    #[must_use]
    pub fn channel(self, channel: Channel) -> f32 {
        level(
            match channel {
                Channel::Interface => self.interface,
                Channel::Chat => self.chat,
                Channel::Battlefield => self.battlefield,
                Channel::Atmosphere => self.atmosphere,
            },
            1.0,
        )
    }

    /// Change one channel without overwriting the user's other levels.
    pub fn set_channel(&mut self, channel: Channel, volume: f32) {
        let value = level(volume, self.channel(channel));
        match channel {
            Channel::Interface => self.interface = value,
            Channel::Chat => self.chat = value,
            Channel::Battlefield => self.battlefield = value,
            Channel::Atmosphere => self.atmosphere = value,
        }
    }

    /// Sets the overall volume; a value that is no number is ignored.
    pub fn set_master(&mut self, volume: f32) {
        if volume.is_finite() {
            self.master = volume.clamp(0.0, 1.0);
        }
    }

    /// What every sound's amplitude is multiplied by, the music's included.
    #[must_use]
    pub fn master_gain(self, focused: bool) -> f32 {
        if self.muted || (self.mute_in_background && !focused) {
            0.0
        } else {
            self.master() * self.master() * self.beside_a_voice
        }
    }

    /// Combined gain for an effect on this device. The account's sound
    /// preference and the clip's own level are applied separately.
    #[must_use]
    pub fn channel_gain(self, channel: Channel, focused: bool) -> f32 {
        let trim = self.channel(channel);
        self.master_gain(focused) * trim * trim
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHANNELS: [Channel; 4] = [
        Channel::Interface,
        Channel::Chat,
        Channel::Battlefield,
        Channel::Atmosphere,
    ];

    /// The defaults change nothing: what played before the knobs plays now.
    #[test]
    fn the_defaults_play_as_before() {
        let mix = AudioMix::default();
        assert!((mix.master_gain(true) - 1.0).abs() < f32::EPSILON);
        for channel in CHANNELS {
            assert!((mix.channel_gain(channel, false) - 1.0).abs() < f32::EPSILON);
        }
        let read: AudioMix = serde_json::from_str("{}").expect("reads");
        assert_eq!(read, mix);
    }

    /// The combined level of an old file moves into the four groups: every
    /// sound is as loud as it was, the sliders show it, and reading, writing
    /// and reading again changes nothing more. The old gain was
    /// master² · effects² · group².
    #[test]
    fn an_old_combined_level_moves_into_the_groups_once() {
        let file = r#"{"master":0.5,"effects":0.8,"interface":0.25,"chat":1.0,"battlefield":0.5}"#;
        let mut mix: AudioMix = serde_json::from_str(file).expect("an old file reads");
        for _ in 0..3 {
            for (channel, own) in CHANNELS.into_iter().zip([0.25_f32, 1.0, 0.5, 1.0]) {
                let before = (0.5_f32 * 0.8 * own).powi(2);
                assert!((mix.channel_gain(channel, true) - before).abs() < 1e-6);
                assert!((mix.channel(channel) - 0.8 * own).abs() < 1e-6);
            }
            let written = serde_json::to_value(mix).expect("writes");
            assert!(written.get("effects").is_none(), "{written}");
            mix = serde_json::from_value(written).expect("reads");
        }
        // Effects turned off stay off, where the player can see it.
        let off: AudioMix = serde_json::from_str(r#"{"effects":0.0}"#).expect("reads");
        assert!(CHANNELS.into_iter().all(|c| off.channel(c) == 0.0));
        assert!(off.master_gain(true) > 0.0, "the music plays on");
    }

    #[test]
    fn each_group_round_trips_independently() {
        let mut mix: AudioMix = serde_json::from_str(r#"{"master":0.5}"#).unwrap();
        assert!(mix.lower_music);
        for channel in CHANNELS {
            mix.set_channel(channel, 0.5);
            mix.set_channel(channel, f32::NAN);
            assert!((mix.channel_gain(channel, true) - 0.0625).abs() < 1e-6);
        }
        mix.set_channel(Channel::Chat, -1.0);
        mix.set_channel(Channel::Interface, 7.0);
        mix.lower_music = false;
        mix.mute_in_background = true;
        assert!(mix.channel_gain(Channel::Chat, true).abs() < f32::EPSILON);
        assert!((mix.channel_gain(Channel::Interface, true) - 0.25).abs() < 1e-6);
        assert!((mix.channel_gain(Channel::Battlefield, true) - 0.0625).abs() < 1e-6);
        assert!(
            CHANNELS
                .into_iter()
                .all(|c| mix.channel_gain(c, false).abs() < f32::EPSILON)
        );
        let saved = serde_json::to_string(&mix).unwrap();
        assert_eq!(serde_json::from_str::<AudioMix>(&saved).unwrap(), mix);
    }

    /// Squared on the way out, both multiply, and the background mute
    /// silences only an unfocused window.
    #[test]
    fn the_volumes_square_multiply_and_mute_in_the_background() {
        let chat = |mix: AudioMix, focused| mix.channel_gain(Channel::Chat, focused);
        let mut mix = AudioMix::default();
        mix.set_master(0.5);
        mix.set_channel(Channel::Chat, 0.5);
        assert!((mix.master_gain(true) - 0.25).abs() < 1e-6);
        assert!((chat(mix, true) - 0.0625).abs() < 1e-6);
        mix.mute_in_background = true;
        assert!(chat(mix, false).abs() < f32::EPSILON);
        assert!(mix.master_gain(true) > 0.0);
        mix.set_master(f32::NAN);
        assert!((mix.master() - 0.5).abs() < f32::EPSILON);
        mix.muted = true;
        assert!(mix.master_gain(true).abs() < f32::EPSILON);
        assert!(chat(mix, true).abs() < f32::EPSILON);
        let kept: AudioMix =
            serde_json::from_str(&serde_json::to_string(&mix).expect("writes")).expect("reads");
        assert_eq!(kept, mix);
        mix.muted = false;
        assert!((mix.master_gain(true) - 0.25).abs() < 1e-6);
    }
}
