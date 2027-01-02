//! The pictures people send each other, still and moving: any picture file of
//! the player's made into ten-bit AVIF on this device, and a received one
//! made into pixels.
//!
//! Both read files nobody vouches for, so neither happens in the client's own
//! process on a desktop. A moving picture is never held as a whole: its frames
//! come one by one while it is looked at, for a minute of them would fill the
//! memory of a phone.
//!
//! | What | Where |
//! | --- | --- |
//! | JPEG, PNG, WebP, GIF and AVIF to upright sRGB | `worker/native/source.rs` |
//! | The work itself, in a process of its own | `worker/native/apart.rs` |
//! | Frames in their time | `worker/native/reel.rs` |
//!
//! How a picture is coded, and how a received one is checked, is
//! `baylee_avif::picture`.

use serde::{Deserialize, Serialize};

/// The longer side of the frames that play in a line. Halves cost next to
/// nothing, and a line shows no more.
pub(crate) fn small((w, h): (u32, u32)) -> u32 {
    let mut side = w.max(h);
    while side > 640 {
        side /= 2;
    }
    side
}

/// What is kept of a picture, in its own pixels, and its quarter turns to the
/// right.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub(crate) struct Cut {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    pub turns: u8,
}

impl Cut {
    /// The size a picture has after it.
    pub fn size(self) -> (u32, u32) {
        if self.turns.is_multiple_of(2) {
            (self.w, self.h)
        } else {
            (self.h, self.w)
        }
    }

    /// Nothing is left out or turned.
    pub fn is_whole(self, size: (u32, u32)) -> bool {
        self.turns.is_multiple_of(4) && (self.x, self.y, self.w, self.h) == (0, 0, size.0, size.1)
    }

    pub fn apply(self, image: &image::RgbaImage) -> image::RgbaImage {
        use image::imageops;
        let area = imageops::crop_imm(image, self.x, self.y, self.w, self.h).to_image();
        match self.turns % 4 {
            1 => imageops::rotate90(&area),
            2 => imageops::rotate180(&area),
            3 => imageops::rotate270(&area),
            _ => area,
        }
    }
}

/// `size` brought down until no side is longer than `most`.
pub(crate) fn within((w, h): (u32, u32), most: u32) -> (u32, u32) {
    let longer = w.max(h);
    if longer <= most {
        return (w, h);
    }
    let of = |side: u32| {
        let side = (u64::from(side) * u64::from(most) + u64::from(longer) / 2) / u64::from(longer);
        u32::try_from(side).unwrap_or(most).max(1)
    };
    (of(w), of(h))
}
