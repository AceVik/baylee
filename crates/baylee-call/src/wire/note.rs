//! What one end tells the other about itself while they talk: a few bytes that
//! travel beside the voice, in the header of some of its packets.
//!
//! Somebody on the way could read these bytes, unlike the voice and the
//! pictures, but not change them. They hold nothing that the size and number
//! of the packets would not tell them anyway.

use str0m::rtp::{Extension, ExtensionSerializer, ExtensionValues};

const NAME: &str = "urn:baylee:call:note";
const LEN: usize = 8;

/// What one end tells the other about itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Note {
    /// The microphone is off.
    pub mute: bool,
    /// Pictures are coming from here.
    pub film: bool,
    /// The other side's words break off here again and again.
    pub breaks: bool,
    /// How many packets of the voice go missing in a row, on average.
    pub run: u8,
    /// How many of them go missing, in parts of 255.
    pub lost: u8,
    /// The longer side of the largest picture that helps here, in 16 pixels;
    /// none at all at 0.
    pub side: u8,
    /// How many pictures a second this end keeps up with.
    pub pace: u8,
    /// How much later than the voice the pictures come here, in 4 ms.
    pub late: u8,
    /// The last picture this end could read, by the name its reader gives it;
    /// 0 before the first one.
    pub seen: u16,
}

pub(super) fn extension() -> Extension {
    Extension::with_serializer(NAME, Beside)
}

#[derive(Debug)]
struct Beside;

impl ExtensionSerializer for Beside {
    fn write_to(&self, room: &mut [u8], values: &ExtensionValues) -> usize {
        let (Some(note), Some(room)) = (
            values.user_values.get::<Note>(),
            room.first_chunk_mut::<LEN>(),
        ) else {
            return 0;
        };
        let flags = u8::from(note.mute) | u8::from(note.film) << 1 | u8::from(note.breaks) << 2;
        let [high, low] = note.seen.to_be_bytes();
        *room = [
            flags, note.run, note.lost, note.side, note.pace, note.late, high, low,
        ];
        LEN
    }

    fn parse_value(&self, bytes: &[u8], values: &mut ExtensionValues) -> bool {
        // A later program may say more.
        let Some([flags, run, lost, side, pace, late, high, low]) = bytes.first_chunk::<LEN>()
        else {
            return false;
        };
        values.user_values.set(Note {
            mute: flags & 1 != 0,
            film: flags & 2 != 0,
            breaks: flags & 4 != 0,
            run: *run,
            lost: *lost,
            side: *side,
            pace: *pace,
            late: *late,
            seen: u16::from_be_bytes([*high, *low]),
        });
        true
    }

    fn is_video(&self) -> bool {
        false
    }

    fn is_audio(&self) -> bool {
        true
    }
}
