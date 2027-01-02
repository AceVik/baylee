//! One picture of a camera, as an encoder takes it.

use std::time::{Duration, Instant};

use crate::shelf::Buffer;

/// One plane of a picture: lines of bytes, each `stride` after the one before.
#[derive(Clone, Copy, Debug)]
pub struct Plane<'a> {
    /// All of them. After the last line nothing needs to follow.
    pub bytes: &'a [u8],
    /// Bytes from one line to the next.
    pub stride: usize,
}

impl<'a> Plane<'a> {
    /// The first `len` bytes of each of `high` lines, if they are all there.
    pub(crate) fn lines(
        self,
        len: usize,
        high: usize,
    ) -> Option<impl Iterator<Item = &'a [u8]> + Clone> {
        let needed = self.stride.checked_mul(high.checked_sub(1)?)?;
        if len == 0 || len > self.stride || needed.checked_add(len)? > self.bytes.len() {
            return None;
        }
        Some(
            self.bytes
                .chunks(self.stride)
                .take(high)
                .map(move |line| &line[..len]),
        )
    }
}

/// What the numbers of a picture stand for. Cameras differ, and an encoder
/// writes it into its stream instead of changing every pixel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Colours {
    /// How brightness and colour were made of red, green and blue.
    pub matrix: Matrix,
    /// Black is 0 and white is 255, as in a JPEG, not 16 and 235.
    pub full: bool,
}

/// The standard that says how much of each colour is in the brightness.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Matrix {
    /// BT.601, what most webcams use at any size.
    Bt601,
    /// BT.709.
    Bt709,
    /// BT.2020.
    Bt2020,
}

/// How far a picture has to be turned clockwise to stand upright.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Turned {
    /// It stands upright.
    #[default]
    No,
    /// By 90 degrees.
    Quarter,
    /// By 180 degrees.
    Half,
    /// By 270 degrees.
    ThreeQuarters,
}

/// One picture: a plane of brightness, and one of half its width and height
/// with blue and red difference in turn (NV12).
///
/// It is as others see the person in front of the camera. Whoever shows
/// people themselves mirrors it there.
///
/// Its memory goes back to the camera with it, which has little, so it is
/// dropped as soon as it was coded or shown.
pub struct Picture {
    /// Pixels in a line, an even number.
    pub wide: u32,
    /// Lines, an even number.
    pub high: u32,
    /// When the camera took it, as near as the system says.
    pub at: Instant,
    /// How it has to be turned.
    pub turned: Turned,
    /// What its numbers stand for.
    pub colours: Colours,
    pub(crate) memory: Memory,
}

/// So many microseconds ago. Some drivers count wrongly, and a picture that
/// is just here was not taken in the future or a second ago.
pub(crate) fn taken(now: Instant, ago: i64) -> Instant {
    match u64::try_from(ago) {
        Ok(ago @ 0..=1_000_000) => now.checked_sub(Duration::from_micros(ago)).unwrap_or(now),
        _ => now,
    }
}

/// Who holds the pixels.
pub(crate) enum Memory {
    /// We, without a gap between lines or planes.
    Ours(Buffer),
    /// The system, in the memory its encoder reads too.
    #[cfg(target_os = "macos")]
    Apple(crate::apple::Surface),
}

impl Picture {
    /// The brightness, `wide` bytes in each of `high` lines.
    pub fn bright(&self) -> Plane<'_> {
        self.planes().0
    }

    /// The colours, `wide` bytes in each of `high / 2` lines: blue, then red
    /// difference of each two by two pixels.
    pub fn colour(&self) -> Plane<'_> {
        self.planes().1
    }

    fn planes(&self) -> (Plane<'_>, Plane<'_>) {
        match &self.memory {
            Memory::Ours(buffer) => {
                let stride = self.wide as usize;
                let (bright, colour) = buffer.split_at(stride * self.high as usize);
                (
                    Plane {
                        bytes: bright,
                        stride,
                    },
                    Plane {
                        bytes: colour,
                        stride,
                    },
                )
            }
            #[cfg(target_os = "macos")]
            Memory::Apple(surface) => surface.planes(),
        }
    }

    /// The picture as the system holds it, which its encoder takes as it is.
    #[cfg(target_os = "macos")]
    pub fn pixels(&self) -> Option<&objc2_core_video::CVPixelBuffer> {
        match &self.memory {
            Memory::Ours(_) => None,
            Memory::Apple(surface) => Some(surface.pixels()),
        }
    }
}

impl std::fmt::Debug for Picture {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Picture")
            .field("wide", &self.wide)
            .field("high", &self.high)
            .field("at", &self.at)
            .field("turned", &self.turned)
            .field("colours", &self.colours)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::shelf::Home;
    use std::sync::Arc;

    /// Four by two pixels of one value.
    pub(crate) fn picture(home: &Arc<Home>, value: u8) -> Picture {
        let mut buffer = home.buffer(12);
        buffer.fill(value);
        of(buffer)
    }

    fn of(buffer: Buffer) -> Picture {
        Picture {
            wide: 4,
            high: 2,
            at: Instant::now(),
            turned: Turned::No,
            colours: Colours {
                matrix: Matrix::Bt601,
                full: false,
            },
            memory: Memory::Ours(buffer),
        }
    }

    #[test]
    fn both_planes_lie_behind_one_another() {
        let mut buffer = Arc::<Home>::default().buffer(12);
        buffer[..8].fill(1);
        buffer[8..].fill(2);
        let picture = of(buffer);
        assert_eq!(picture.bright().bytes, [1; 8]);
        assert_eq!(picture.colour().bytes, [2; 4]);
        assert_eq!(picture.colour().stride, 4);
    }

    #[test]
    fn a_time_that_cannot_be_is_now() {
        let now = Instant::now();
        assert_eq!(now - taken(now, 20_000), Duration::from_millis(20));
        assert_eq!(taken(now, 0), now);
        for wrong in [-1, 1_000_001, i64::MAX, i64::MIN] {
            assert_eq!(taken(now, wrong), now);
        }
    }

    #[test]
    fn a_plane_that_is_too_short_has_no_lines() {
        let plane = |len, stride| Plane {
            bytes: &[7; 64][..len],
            stride,
        };
        // The last line needs no padding behind it.
        assert_eq!(plane(26, 10).lines(6, 3).unwrap().count(), 3);
        assert!(plane(25, 10).lines(6, 3).is_none());
        assert!(plane(64, 5).lines(6, 3).is_none());
        assert!(plane(64, 8).lines(8, 0).is_none());
        assert!(plane(64, 0).lines(0, 1).is_none());
        assert!(plane(64, usize::MAX).lines(8, 3).is_none());
    }
}
