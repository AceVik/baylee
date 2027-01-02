//! What a player has chosen about calls with friends: this device's
//! microphone, loudspeaker, camera and ring ([`CallSettings`]), and who of the
//! account's friends may ring at all ([`Callers`], kept with the account's chat
//! settings). `docs/client/calls.md` says what each of them does.

use serde::{Deserialize, Deserializer, Serialize};

/// The longest id of a device that is kept, in bytes. Systems name a device in
/// well under half of it.
const LONGEST: usize = 512;

/// Who may ring here.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Callers {
    /// Every friend. Nobody else can.
    #[default]
    Friends,
    /// Nobody. Calling others still works.
    Nobody,
}

/// This device's choices. A device is kept by the id its system gives it, and
/// `None` is the system's own choice, also when that changes later.
#[allow(clippy::struct_excessive_bools)] // switches, independent of each other
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CallSettings {
    /// What one speaks into.
    #[serde(deserialize_with = "device", skip_serializing_if = "Option::is_none")]
    pub microphone: Option<String>,
    /// What the other side is heard from. The ring comes from where every other
    /// sound of the client does.
    #[serde(deserialize_with = "device", skip_serializing_if = "Option::is_none")]
    pub speaker: Option<String>,
    /// What one is seen through.
    #[serde(deserialize_with = "device", skip_serializing_if = "Option::is_none")]
    pub camera: Option<String>,
    /// Takes fans, keys and the street out of one's own voice.
    #[serde(deserialize_with = "crate::graphics::lenient_or_on")]
    pub quiet_noise: bool,
    /// The player wears headphones, so nothing of what is heard gets into the
    /// microphone and no echo has to be taken out.
    #[serde(deserialize_with = "crate::graphics::lenient")]
    pub headphones: bool,
    /// A call rings. Off, its card alone says so.
    #[serde(deserialize_with = "crate::graphics::lenient_or_on")]
    pub ring: bool,
    /// How loud it rings, in percent of the master volume.
    #[serde(deserialize_with = "loudness")]
    pub ring_volume: u8,
    /// The player has read, before their first call, that a direct one shows
    /// the other side a network address, and wants it so.
    #[serde(deserialize_with = "crate::graphics::lenient")]
    pub direct: bool,
}

impl Default for CallSettings {
    fn default() -> Self {
        Self {
            microphone: None,
            speaker: None,
            camera: None,
            quiet_noise: true,
            headphones: false,
            ring: true,
            ring_volume: 70,
            direct: false,
        }
    }
}

impl CallSettings {
    /// Whether nothing was chosen yet.
    #[must_use]
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// The ring's share of the master volume, 0 when it does not ring.
    #[must_use]
    pub fn ring_gain(&self) -> f32 {
        if self.ring {
            f32::from(self.ring_volume.min(100)) / 100.
        } else {
            0.
        }
    }
}

/// An id within its bounds, or none.
fn device<'de, D: Deserializer<'de>>(from: D) -> Result<Option<String>, D::Error> {
    let kept: Option<String> = crate::graphics::lenient(from)?;
    Ok(kept.filter(|id| !id.is_empty() && id.len() <= LONGEST))
}

fn loudness<'de, D: Deserializer<'de>>(from: D) -> Result<u8, D::Error> {
    let kept: Option<u8> = crate::graphics::lenient(from)?;
    Ok(kept.map_or(CallSettings::default().ring_volume, |n| n.min(100)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_chosen_is_read_back_and_nothing_is_written_for_the_defaults() {
        let chosen = CallSettings {
            microphone: Some("usb-7".into()),
            headphones: true,
            ring: false,
            ring_volume: 25,
            ..CallSettings::default()
        };
        let text = serde_json::to_string(&chosen).unwrap();
        assert_eq!(serde_json::from_str::<CallSettings>(&text).unwrap(), chosen);
        assert!(CallSettings::default().is_default() && !chosen.is_default());
    }

    #[test]
    fn a_damaged_choice_falls_back_by_itself_and_leaves_the_others() {
        let long = "x".repeat(LONGEST + 1);
        let text = format!(
            r#"{{"microphone":"{long}","speaker":7,"camera":"front","quiet_noise":"loud","ring":null,"ring_volume":900}}"#
        );
        let read: CallSettings = serde_json::from_str(&text).unwrap();
        let want = CallSettings {
            camera: Some("front".into()),
            ..CallSettings::default()
        };
        assert_eq!(read, want);
        let loud: CallSettings = serde_json::from_str(r#"{"ring_volume":200}"#).unwrap();
        assert_eq!(loud.ring_volume, 100);
    }

    #[test]
    fn a_ring_that_is_off_has_no_loudness() {
        let mut calls = CallSettings::default();
        assert!((calls.ring_gain() - 0.7).abs() < 1e-6);
        calls.ring = false;
        assert!(calls.ring_gain().abs() < f32::EPSILON);
    }
}
