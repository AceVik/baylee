//! A camera that was mounted sideways, as in some tablets.

use baylee_camera::Turned;
use baylee_video::live::send::{Lines, Seen};

/// Pixels at a time each way, so that near ones stay near in memory.
const BLOCK: usize = 32;

/// Turns a picture clockwise, and gives how large it is then and its lines in
/// `room`, without a gap between them. None if it has fewer than it says.
pub(super) fn turn(seen: &Seen<'_>, turned: Turned, room: &mut Vec<u8>) -> Option<(u32, u32)> {
    let (wide, high) = (seen.size.0 as usize, seen.size.1 as usize);
    let light = wide * high;
    room.resize(light + light / 2, 0);
    let (bright, colour) = room.split_at_mut(light);
    plane::<1>(seen.bright, (wide, high), turned, bright)?;
    plane::<2>(seen.colour, (wide / 2, high / 2), turned, colour)?;
    Some(match turned {
        Turned::No | Turned::Half => seen.size,
        Turned::Quarter | Turned::ThreeQuarters => (seen.size.1, seen.size.0),
    })
}

/// One plane of `N` bytes a pixel.
fn plane<const N: usize>(
    from: Lines<'_>,
    (wide, high): (usize, usize),
    turned: Turned,
    to: &mut [u8],
) -> Option<()> {
    if wide == 0 || high == 0 || from.bytes.len() < (high - 1) * from.stride + wide * N {
        return None;
    }
    let (to_wide, to_high) = match turned {
        Turned::No | Turned::Half => (wide, high),
        Turned::Quarter | Turned::ThreeQuarters => (high, wide),
    };
    // The line and the column it comes from.
    let of = |x: usize, y: usize| match turned {
        Turned::No => (y, x),
        Turned::Quarter => (high - 1 - x, y),
        Turned::Half => (high - 1 - y, wide - 1 - x),
        Turned::ThreeQuarters => (x, wide - 1 - y),
    };
    for top in (0..to_high).step_by(BLOCK) {
        for left in (0..to_wide).step_by(BLOCK) {
            let right = (left + BLOCK).min(to_wide);
            for y in top..(top + BLOCK).min(to_high) {
                let line = &mut to[(y * to_wide + left) * N..(y * to_wide + right) * N];
                for (x, pixel) in (left..).zip(line.as_chunks_mut::<N>().0) {
                    let (line, column) = of(x, y);
                    pixel.copy_from_slice(&from.bytes[line * from.stride + column * N..][..N]);
                }
            }
        }
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_video::live::colours::Colours;

    /// Four quarter turns are none, and the first brings the upper left corner
    /// to the upper right.
    #[test]
    fn a_picture_goes_round() {
        let size = (70_u32, 38_u32);
        let (wide, high) = (70_usize, 38_usize);
        // With a gap behind each line.
        let stride = 80;
        let mut bright = vec![0; stride * high];
        let mut colour = vec![0; stride * high / 2];
        for (at, sample) in bright.iter_mut().chain(&mut colour).enumerate() {
            *sample = (at * 31 % 251) as u8;
        }
        let seen = |size, bright, colour, stride| Seen {
            size,
            bright: Lines {
                bytes: bright,
                stride,
            },
            colour: Lines {
                bytes: colour,
                stride,
            },
            colours: Colours::SENT,
            at: 0,
        };
        let begin = seen(size, &bright, &colour, stride);
        let mut plain = Vec::new();
        assert_eq!(turn(&begin, Turned::No, &mut plain), Some(size));
        assert_eq!(plain[..wide], bright[..wide]);
        assert_eq!(plain[wide..2 * wide], bright[stride..][..wide]);

        // One with fewer lines than it says is not read beyond its end.
        let short = seen(size, &bright[..stride * 20], &colour, stride);
        assert_eq!(turn(&short, Turned::Half, &mut Vec::new()), None);

        let (mut now, mut at) = (plain.clone(), size);
        for step in 1..=4 {
            let mut next = Vec::new();
            let (light, pairs) = now.split_at(wide * high);
            let lines = |bytes| Lines {
                bytes,
                stride: at.0 as usize,
            };
            let old = Seen {
                size: at,
                bright: lines(light),
                colour: lines(pairs),
                ..begin
            };
            at = turn(&old, Turned::Quarter, &mut next).unwrap();
            if step == 1 {
                assert_eq!(at, (38, 70));
                assert_eq!(next[high - 1], plain[0]);
                assert_eq!(
                    next[wide * high + high - 2..][..2],
                    plain[wide * high..][..2]
                );
            }
            let whole = match step {
                2 => Turned::Half,
                3 => Turned::ThreeQuarters,
                4 => Turned::No,
                _ => Turned::Quarter,
            };
            let mut once = Vec::new();
            assert_eq!(turn(&begin, whole, &mut once), Some(at));
            assert_eq!(next, once, "{whole:?}");
            now = next;
        }
    }
}
