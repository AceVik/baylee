//! The sounds of a call with a friend (`art/baylee/foley/call.rs`). They stand
//! outside the four groups of sounds: a ring is meant to be heard behind other
//! windows too, has its own loudness in the settings, and is no table sound
//! that the account turns down. Silencing everything silences it.
use super::{
    Effects, Group, Pan,
    bank::{Clip, Voice},
};
use crate::settings::ClientSettings;
use baylee_client_core::audiomix::AudioMix;
use bevy::prelude::*;

/// What is heard of a call besides the voices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallSound {
    /// Somebody calls.
    Ring,
    /// It rings on the other side.
    RingBack,
    /// Both are connected.
    Joined,
    /// It is over.
    Over,
}

/// A sound of a call while it plays. Who despawns it stops it.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct CallTone(pub CallSound);

impl CallSound {
    const fn voice(self) -> Voice {
        match self {
            Self::Ring => Clip::CallRing.at(0.60, 1.0),
            Self::RingBack => Clip::CallBack.at(0.16, 1.0),
            Self::Joined => Clip::CallJoined.at(0.17, 1.0),
            Self::Over => Clip::CallOver.at(0.17, 1.0),
        }
    }

    /// Its share of the loudest it may be on this device.
    pub(super) fn gain(self, mix: AudioMix, settings: Option<&ClientSettings>) -> f32 {
        let own = match self {
            // Squared, as every other slider's.
            Self::Ring => settings
                .map_or_else(
                    || baylee_client_core::calls::CallSettings::default().ring_gain(),
                    |s| s.calls.ring_gain(),
                )
                .powi(2),
            Self::RingBack | Self::Joined | Self::Over => 1.,
        };
        // As if Baylee were in front, for a call is not missed behind a
        // browser; and as loud as ever while the game stands back for a voice.
        let mix = AudioMix {
            beside_a_voice: 1.,
            ..mix
        };
        mix.master_gain(true) * own
    }
}

impl Effects<'_, '_> {
    /// Plays one sound of a call once, and says whether it is heard.
    pub fn call(&mut self, sound: CallSound) -> bool {
        let Some(playing) = self.start(sound.voice(), Group::Call(sound), Pan::default()) else {
            return false;
        };
        self.commands.entity(playing).insert(CallTone(sound));
        true
    }
}
