//! The Baylee soundtrack: recorded music for sign-in, the lobby, the table,
//! the results, the Tower and each Adventure region, with two leitmotif
//! stingers at a game's epic moments.
//!
//! [`direct`] decides from the screen and the `PlayerView` what should play,
//! [`track`] says which file that is, and [`desk`] how it follows the last and how
//! loud it is. A native build mixes the files itself into one endless stereo
//! stream, [`Tune`]; the browser build has the browser play them.
//! [`MusicLevel`] is what the settings keep: how loud, and whether at all.
//!
//! Until 22.12.2026 fifteen synthesised suites and two instrument banks could
//! be chosen instead of the recording. They are gone; a settings file that
//! still names one opens as it is and plays the soundtrack.

pub mod desk;
mod direct;
#[cfg(not(target_arch = "wasm32"))]
mod recorded;
pub mod track;
mod tune;
pub use direct::{
    Ending, Memory, Place, STINGER_COOLDOWN, STINGER_GRACE, Scene, ScoreRequest, Stinger, direct,
};
pub use track::Track;
pub use tune::{ScoreControl, Tune};

/// The stream's rate, which is the recordings' own.
pub const RATE: u32 = 48_000;
/// Interleaved left and right channels.
pub const CHANNELS: u16 = 2;
/// Frames rendered at a time.
const BLOCK: usize = 256;

/// How loud the music is, as this device remembers it.
///
/// Kept with the device's own settings and not the account's, because it
/// plays before anybody has signed in. Its fields are private so the volume
/// is always a number from 0 to 1: a NaN would be written to the settings
/// file as `null`, and a `null` there refuses the whole file, gateways and
/// guest sessions with it.
///
/// A file from before 22.12.2026 also holds `theme`, `samples` and
/// `soundtrack`; they are read past and not written again.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct MusicLevel {
    volume: f32,
    muted: bool,
}

impl Default for MusicLevel {
    /// Half way, and playing: a player who never opens the settings hears it,
    /// under the room rather than over it.
    fn default() -> Self {
        Self {
            volume: 0.5,
            muted: false,
        }
    }
}

impl MusicLevel {
    /// The volume the slider shows, 0 to 1.
    #[must_use]
    pub fn volume(self) -> f32 {
        if self.volume.is_finite() {
            self.volume.clamp(0.0, 1.0)
        } else {
            Self::default().volume
        }
    }

    /// Sets the volume, kept from 0 to 1; anything that is not a number is
    /// ignored.
    pub fn set_volume(&mut self, volume: f32) {
        if volume.is_finite() {
            self.volume = volume.clamp(0.0, 1.0);
        }
    }

    /// Whether the player silenced it.
    #[must_use]
    pub const fn muted(self) -> bool {
        self.muted
    }

    /// Silences it, or lets it play at the volume it had.
    pub const fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
    }

    /// What the music's amplitude is multiplied by: nothing when muted, and
    /// [`Self::loudness`] otherwise.
    #[must_use]
    pub fn gain(self) -> f32 {
        if self.muted { 0.0 } else { self.loudness() }
    }

    /// Silences the music if it can be heard, and lets it be heard if not:
    /// what its switch does (#296). A switch pressed to play music whose
    /// volume is 0 would do nothing a player could hear, so that also brings
    /// the volume back to where it starts.
    pub fn toggle(&mut self) {
        if self.gain() > 0.0 {
            self.muted = true;
        } else {
            self.muted = false;
            if self.volume() <= 0.0 {
                self.set_volume(Self::default().volume());
            }
        }
    }

    /// The amplitude the volume stands for, muted or not: its square,
    /// because the ear hears amplitude roughly as its logarithm and a linear
    /// slider would do all its work in its first quarter. A player fades
    /// towards silence by this and does not jump there.
    #[must_use]
    pub fn loudness(self) -> f32 {
        self.volume() * self.volume()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The level: half way and playing by default, silent when muted
    /// whatever the volume, and a volume that is no number never taken.
    #[test]
    fn the_music_level_is_a_volume_and_a_mute() {
        let mut level = MusicLevel::default();
        assert!(level.gain() > 0.0);
        level.set_muted(true);
        assert!(level.gain().abs() < f32::EPSILON);
        level.set_muted(false);
        level.set_volume(f32::NAN);
        assert!((level.volume() - 0.5).abs() < f32::EPSILON);
        level.set_volume(3.0);
        assert!((level.gain() - 1.0).abs() < f32::EPSILON);
        level.set_volume(0.0);
        assert!(level.gain().abs() < f32::EPSILON);
        // A settings file from before the music opens with it playing.
        let old: MusicLevel = serde_json::from_str("{}").expect("reads");
        assert_eq!(old, MusicLevel::default());
    }

    /// A file written while the synthesised suites could be chosen opens
    /// with its volume and its mute, whichever suite and bank it names, and
    /// is written back without them.
    #[test]
    fn a_file_that_names_a_suite_keeps_its_volume_and_mute() {
        for theme in ["saga", "ember", "ballad", "iron", "rotating", "gone"] {
            for samples in ["studio48", "original441"] {
                let stored = format!(
                    r#"{{"volume":0.3,"muted":true,"theme":"{theme}","samples":"{samples}","soundtrack":true}}"#
                );
                let level: MusicLevel = serde_json::from_str(&stored).expect("an old file reads");
                assert!((level.volume() - 0.3).abs() < f32::EPSILON, "{theme}");
                assert!(level.muted(), "{theme}");
                let written = serde_json::to_value(level).expect("writes");
                for gone in ["theme", "samples", "soundtrack"] {
                    assert!(written.get(gone).is_none(), "{theme}: {gone}");
                }
                let again: MusicLevel = serde_json::from_value(written).expect("reads");
                assert_eq!(again, level);
            }
        }
    }

    /// The switch flips what is heard: a playing tune goes silent and keeps
    /// its volume, a silent one plays again, and one silenced by a volume of
    /// 0 comes back at the starting volume rather than staying silent.
    #[test]
    fn the_switch_flips_what_is_heard() {
        let mut level = MusicLevel::default();
        level.set_volume(0.8);
        level.toggle();
        assert!(level.muted() && level.gain().abs() < f32::EPSILON);
        level.toggle();
        assert!(!level.muted() && (level.volume() - 0.8).abs() < f32::EPSILON);
        level.set_volume(0.0);
        level.toggle();
        assert!(level.gain() > 0.0);
        assert!((level.volume() - MusicLevel::default().volume()).abs() < f32::EPSILON);
    }
}
