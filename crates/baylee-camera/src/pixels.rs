//! What a camera's driver delivers, made NV12.
//!
//! Every loop here runs over whole lines and does one simple thing to each
//! byte, which the compiler turns into the processor's wide registers.

use crate::Plane;

/// A picture where the driver left it.
#[derive(Clone, Copy)]
pub(crate) enum Layout<'a> {
    /// Brightness, then blue and red difference in turn.
    Nv12([Plane<'a>; 2]),
    /// A plane each. 4:2:0.
    Yu12([Plane<'a>; 3]),
    /// Two pixels in four bytes, brightness first. 4:2:2.
    Yuyv(Plane<'a>),
    /// The same, colour first.
    Uyvy(Plane<'a>),
}

impl<'a> Layout<'a> {
    /// The planes of a picture that is one piece of memory, by the four
    /// letters of its kind. Each begins right behind the one before, and those
    /// of colour have half its lines.
    pub(crate) fn of(kind: [u8; 4], bytes: &'a [u8], stride: usize, high: usize) -> Option<Self> {
        let plane = |bytes: &'a [u8], stride: usize| Plane { bytes, stride };
        let behind = || bytes.get(stride.checked_mul(high)?..);
        Some(match &kind {
            b"NV12" => Self::Nv12([plane(bytes, stride), plane(behind()?, stride)]),
            b"YU12" => {
                let (half, blue) = (stride / 2, behind()?);
                let red = blue.get(half * high.div_ceil(2)..)?;
                Self::Yu12([plane(bytes, stride), plane(blue, half), plane(red, half)])
            }
            b"YUYV" => Self::Yuyv(plane(bytes, stride)),
            b"UYVY" => Self::Uyvy(plane(bytes, stride)),
            _ => return None,
        })
    }

    /// The bytes a line of this kind has at least.
    pub(crate) const fn line(kind: [u8; 4], wide: usize) -> usize {
        match &kind {
            b"YUYV" | b"UYVY" => wide * 2,
            _ => wide,
        }
    }
}

/// Bytes of an NV12 picture of this size without gaps.
pub(crate) const fn bytes((wide, high): (usize, usize)) -> usize {
    wide * high + wide * high / 2
}

/// Fills `out` with the picture, without gaps. Both sides of `size` are even.
/// Nothing if the driver left less than such a picture needs.
pub(crate) fn nv12(from: Layout<'_>, size: (usize, usize), out: &mut [u8]) -> Option<()> {
    let (wide, high) = size;
    if (wide | high) % 2 != 0 || out.len() != bytes(size) {
        return None;
    }
    let (bright, colour) = out.split_at_mut(wide * high);
    match from {
        Layout::Nv12([y, uv]) => {
            copy(y, wide, bright)?;
            copy(uv, wide, colour)
        }
        Layout::Yu12([y, u, v]) => {
            copy(y, wide, bright)?;
            let lines = u
                .lines(wide / 2, high / 2)?
                .zip(v.lines(wide / 2, high / 2)?);
            for ((u, v), out) in lines.zip(colour.chunks_exact_mut(wide)) {
                pairs(u, v, out);
            }
            Some(())
        }
        Layout::Yuyv(plane) => packed::<0, 1>(plane, wide, bright, colour),
        Layout::Uyvy(plane) => packed::<1, 0>(plane, wide, bright, colour),
    }
}

/// A plane without its gaps.
fn copy(from: Plane<'_>, wide: usize, out: &mut [u8]) -> Option<()> {
    let lines = from.lines(wide, out.len() / wide)?;
    if from.stride == wide {
        out.copy_from_slice(&from.bytes[..out.len()]);
    } else {
        for (line, out) in lines.zip(out.chunks_exact_mut(wide)) {
            out.copy_from_slice(line);
        }
    }
    Some(())
}

/// Two pixels in four bytes, the brightness at `BRIGHT` of each two and the
/// colour at `COLOUR`.
fn packed<const BRIGHT: usize, const COLOUR: usize>(
    from: Plane<'_>,
    wide: usize,
    bright: &mut [u8],
    colour: &mut [u8],
) -> Option<()> {
    let mut lines = from.lines(wide * 2, bright.len() / wide)?;
    let out = bright
        .chunks_exact_mut(wide * 2)
        .zip(colour.chunks_exact_mut(wide));
    for (bright, colour) in out {
        let (upper, lower) = (lines.next()?, lines.next()?);
        let (first, second) = bright.split_at_mut(wide);
        for (line, out) in [(upper, first), (lower, second)] {
            for (two, out) in line.as_chunks().0.iter().zip(out) {
                *out = half::<BRIGHT>(*two) as u8;
            }
        }
        // Blue and red take turns there as they do in NV12, so that the two
        // lines only have to be laid over one another.
        let lines = upper.as_chunks().0.iter().zip(lower.as_chunks().0);
        for ((upper, lower), out) in lines.zip(colour) {
            let sum = half::<COLOUR>(*upper) + half::<COLOUR>(*lower);
            *out = ((sum + 1) >> 1) as u8;
        }
    }
    Some(())
}

/// The first or the second of two bytes. As one number of sixteen bits, which
/// the compiler cuts in half in wide registers; with two bytes it took eight
/// times as long.
#[inline]
const fn half<const AT: usize>(two: [u8; 2]) -> u16 {
    (u16::from_le_bytes(two) >> (8 * AT)) & 0xff
}

/// The middle of both, rounded up as the processors' own instruction does.
#[inline]
pub(crate) const fn middle(a: u8, b: u8) -> u8 {
    ((a as u16 + b as u16 + 1) >> 1) as u8
}

/// Two planes' lines, in turn.
pub(crate) fn pairs(u: &[u8], v: &[u8], out: &mut [u8]) {
    for ((u, v), out) in u.iter().zip(v).zip(out.as_chunks_mut::<2>().0) {
        *out = [*u, *v];
    }
}

/// Two lines of each of two planes, laid over one another and in turn.
pub(crate) fn pairs_of_two(u: [&[u8]; 2], v: [&[u8]; 2], out: &mut [u8]) {
    let (u, v) = (u[0].iter().zip(u[1]), v[0].iter().zip(v[1]));
    for ((u, v), out) in u.zip(v).zip(out.as_chunks_mut::<2>().0) {
        *out = [middle(*u.0, *u.1), middle(*v.0, *v.1)];
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Bytes that repeat nowhere near.
    pub(crate) fn noise(len: usize) -> Vec<u8> {
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
        (0..len)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                (state >> 32) as u8
            })
            .collect()
    }

    /// The same, one sample after the other and by its place alone.
    fn plain(from: Layout<'_>, (wide, high): (usize, usize)) -> Vec<u8> {
        let at = |plane: Plane<'_>, x: usize, y: usize| plane.bytes[y * plane.stride + x];
        let two = |a: u8, b: u8| (f32::midpoint(f32::from(a), f32::from(b)) + 0.5) as u8;
        let mut out = vec![];
        for y in 0..high {
            for x in 0..wide {
                out.push(match from {
                    Layout::Nv12([plane, _]) | Layout::Yu12([plane, ..]) => at(plane, x, y),
                    Layout::Yuyv(plane) => at(plane, 2 * x, y),
                    Layout::Uyvy(plane) => at(plane, 2 * x + 1, y),
                });
            }
        }
        for y in 0..high / 2 {
            for x in 0..wide {
                out.push(match from {
                    Layout::Nv12([_, plane]) => at(plane, x, y),
                    Layout::Yu12(planes) => at(planes[1 + x % 2], x / 2, y),
                    Layout::Yuyv(plane) => {
                        two(at(plane, 2 * x + 1, 2 * y), at(plane, 2 * x + 1, 2 * y + 1))
                    }
                    Layout::Uyvy(plane) => {
                        two(at(plane, 2 * x, 2 * y), at(plane, 2 * x, 2 * y + 1))
                    }
                });
            }
        }
        out
    }

    fn all(noise: &[u8], (wide, high): (usize, usize), gap: usize) -> [Layout<'_>; 4] {
        let plane = |from: usize, stride: usize, high: usize, len: usize| Plane {
            // Cut right behind the last byte a picture needs.
            bytes: &noise[from..from + stride * (high - 1) + len],
            stride,
        };
        let half = wide / 2 + gap;
        [
            Layout::Nv12([
                plane(0, wide + gap, high, wide),
                plane(9, wide + gap, high / 2, wide),
            ]),
            Layout::Yu12([
                plane(0, wide + gap, high, wide),
                plane(5, half, high / 2, wide / 2),
                plane(99, half, high / 2, wide / 2),
            ]),
            Layout::Yuyv(plane(0, 2 * wide + gap, high, 2 * wide)),
            Layout::Uyvy(plane(3, 2 * wide + gap, high, 2 * wide)),
        ]
    }

    /// A picture in each layout, without gaps.
    pub(crate) fn tight(noise: &[u8], size: (usize, usize)) -> [Layout<'_>; 4] {
        all(noise, size, 0)
    }

    #[test]
    fn every_layout_is_what_the_plain_way_makes_of_it() {
        let noise = noise(400 * 2 * 64);
        for wide in (2..=70).step_by(2).chain([126, 130, 320]) {
            for (high, gap) in [(2, 0), (6, 0), (6, 1), (4, 64)] {
                let size = (wide, high);
                for (kind, layout) in all(&noise, size, gap).into_iter().enumerate() {
                    let mut out = vec![0; bytes(size)];
                    nv12(layout, size, &mut out).unwrap();
                    assert!(out == plain(layout, size), "{kind} {size:?} {gap}");
                }
            }
        }
    }

    #[test]
    fn planes_are_found_behind_one_another_and_never_beyond_the_end() {
        let bytes: Vec<u8> = (0..48).collect();
        let Some(Layout::Yu12([y, u, v])) = Layout::of(*b"YU12", &bytes, 8, 4) else {
            panic!("no planes")
        };
        assert_eq!((y.bytes[0], u.bytes[0], v.bytes[0]), (0, 32, 40));
        assert_eq!((y.stride, u.stride, v.stride), (8, 4, 4));
        let Some(Layout::Nv12([_, colour])) = Layout::of(*b"NV12", &bytes, 8, 4) else {
            panic!("no planes")
        };
        assert_eq!((colour.bytes[0], colour.stride), (32, 8));
        for cut in [*b"YU12", *b"NV12"] {
            assert!(Layout::of(cut, &bytes[..31], 8, 4).is_none());
            assert!(Layout::of(cut, &bytes, usize::MAX, 4).is_none());
        }
        assert!(Layout::of(*b"GREY", &bytes, 8, 4).is_none());
    }

    #[test]
    fn a_picture_that_is_cut_short_is_refused() {
        let noise = noise(4096);
        let size = (16, 8);
        let short = |plane: &mut Plane<'_>| plane.bytes = &plane.bytes[..plane.bytes.len() - 1];
        for mut layout in all(&noise, size, 3) {
            let mut out = vec![0; bytes(size)];
            assert!(nv12(layout, size, &mut out).is_some());
            assert!(nv12(layout, (16, 10), &mut out).is_none());
            assert!(nv12(layout, size, &mut out[1..]).is_none());
            match &mut layout {
                Layout::Nv12([_, last]) | Layout::Yu12([_, _, last]) => short(last),
                Layout::Yuyv(plane) | Layout::Uyvy(plane) => short(plane),
            }
            assert!(nv12(layout, size, &mut out).is_none());
        }
        assert!(nv12(all(&noise, (16, 8), 0)[0], (15, 8), &mut [0; 180]).is_none());
    }

    #[test]
    fn two_lines_over_one_another_round_up() {
        let mut out = [0; 4];
        pairs_of_two([&[0, 255], &[1, 255]], [&[10, 20], &[20, 21]], &mut out);
        assert_eq!(out, [1, 15, 255, 21]);
    }
}
