//! What a system that only decodes leaves to do: pictures are turned the way
//! the camera was held, and their colours become those of BT.709.
//!
//! On a Mac and on Linux the system does both itself.

// Short loops over whole lines are what the compiler turns into work on many
// samples at once, if they stand where they are called.
#![allow(clippy::inline_always)]

use crate::{Planes, Size};

/// More threads gain nothing at 4K.
const THREADS: usize = 8;
/// Lines and columns that are turned together, so that both stay in the
/// processor.
const TOGETHER: usize = 32;
/// No colour, in sixteen bits.
const GREY: f32 = 32_768.;

/// What has to be done so that a picture stands upright.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Turn {
    /// Nothing.
    Stay,
    /// Its left edge becomes the upper one.
    Right,
    /// It is upside down.
    Half,
    /// Its right edge becomes the upper one.
    Left,
}

impl Turn {
    /// Whether wide and high change places.
    pub(super) const fn lies(self) -> bool {
        matches!(self, Self::Right | Self::Left)
    }

    /// The size a picture has before it is turned.
    pub(super) const fn before(self, size: Size) -> Size {
        if self.lies() {
            Size {
                wide: size.high,
                high: size.wide,
            }
        } else {
            size
        }
    }

    /// Puts `from` into `to`, which has the size it has afterwards.
    pub(super) fn turn(self, from: &mut Planes, to: &mut Planes) {
        let (before, after) = (from.size(), to.size());
        assert_eq!(before, self.before(after));
        let (bright, colour) = from.samples_mut().split_at(before.area() as usize);
        let (to_bright, to_colour) = to.samples_mut().split_at_mut(after.area() as usize);
        let (wide, high) = (before.wide as usize, after.wide as usize);
        self.plane::<1>(bright, wide, to_bright, high);
        self.plane::<2>(colour, wide / 2, to_colour, high / 2);
    }

    /// One plane, whose lines have so many places of `EACH` samples before and
    /// after.
    fn plane<const EACH: usize>(self, from: &[u16], before: usize, to: &mut [u16], after: usize) {
        let from = from.as_chunks::<EACH>().0;
        let to = to.as_chunks_mut::<EACH>().0;
        let threads = if to.len() < 1 << 17 {
            1
        } else {
            crate::threads().min(THREADS)
        };
        let lines = (to.len() / after).div_ceil(threads);
        std::thread::scope(|scope| {
            for (at, to) in to.chunks_mut(lines * after).enumerate() {
                scope.spawn(move || self.lines(from, before, to, after, at * lines));
            }
        });
    }

    fn lines<T: Copy>(self, from: &[T], before: usize, to: &mut [T], after: usize, first: usize) {
        let high = from.len() / before;
        for (block, to) in to.chunks_mut(TOGETHER * after).enumerate() {
            let first = first + block * TOGETHER;
            for left in (0..after).step_by(TOGETHER) {
                for (y, line) in (first..).zip(to.chunks_exact_mut(after)) {
                    let right = (left + TOGETHER).min(after);
                    for (x, to) in (left..right).zip(&mut line[left..right]) {
                        *to = match self {
                            Self::Stay => from[y * before + x],
                            Self::Right => from[(high - 1 - x) * before + y],
                            Self::Half => from[(high - 1 - y) * before + before - 1 - x],
                            Self::Left => from[x * before + before - 1 - y],
                        };
                    }
                }
            }
        }
    }
}

/// How brightness and two differences stand for red, green and blue: the
/// shares of red and blue in what is bright.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Matrix {
    Bt601,
    Bt709,
    Bt2020,
}

impl Matrix {
    const fn shares(self) -> (f32, f32) {
        match self {
            Self::Bt601 => (0.299, 0.114),
            Self::Bt709 => (0.2126, 0.0722),
            Self::Bt2020 => (0.2627, 0.0593),
        }
    }
}

/// What makes the samples of one matrix those of another, in limited range.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Paint {
    /// What black is before, and what its steps are worth.
    bright: (f32, f32),
    /// What blue and red difference add to brightness.
    adds: [f32; 2],
    /// What they make of themselves.
    blue: [f32; 2],
    red: [f32; 2],
}

impl Paint {
    /// From a matrix, in full range or not, to another. None if that is what
    /// they already are.
    pub(super) fn new(from: Matrix, full: bool, to: Matrix) -> Option<Self> {
        if from == to && !full {
            return None;
        }
        let ((red, blue), (to_red, to_blue)) = (from.shares(), to.shares());
        let green = 1. - red - blue;
        // What one step of each difference adds to the three colours.
        let by_blue = [0., -2. * blue * (1. - blue) / green, 2. * (1. - blue)];
        let by_red = [2. * (1. - red), -2. * red * (1. - red) / green, 0.];
        let light = |[r, g, b]: [f32; 3]| to_red * r + (1. - to_red - to_blue) * g + to_blue * b;
        let differences = |of: [f32; 3]| {
            let light = light(of);
            [
                (of[2] - light) / (2. * (1. - to_blue)),
                (of[0] - light) / (2. * (1. - to_red)),
            ]
        };
        let [blue, red] = [by_blue, by_red].map(differences);
        // Full range has 255 steps for each, limited range 219 and 224.
        let (black, bright, colour) = if full {
            (0., 219. / 255., 224. / 255.)
        } else {
            (4096., 1., 1.)
        };
        // Differences have more steps than brightness in limited range.
        let step = 219. / 224. * colour;
        Some(Self {
            bright: (black, bright),
            adds: [light(by_blue) * step, light(by_red) * step],
            blue: [blue[0] * colour, red[0] * colour],
            red: [blue[1] * colour, red[1] * colour],
        })
    }

    /// Changes a whole picture.
    pub(super) fn lay(self, planes: &mut Planes) {
        let size = planes.size();
        let (wide, high) = (size.wide as usize, size.high as usize);
        let threads = if wide * high < 1 << 17 {
            1
        } else {
            crate::threads().min(THREADS)
        };
        let pairs = (high / 2).div_ceil(threads);
        let (bright, colour) = planes.samples_mut().split_at_mut(wide * high);
        std::thread::scope(|scope| {
            let parts = bright
                .chunks_mut(wide * 2 * pairs)
                .zip(colour.chunks_mut(wide * pairs));
            for (bright, colour) in parts {
                scope.spawn(move || {
                    let two = bright.chunks_exact_mut(wide * 2);
                    for (two, colour) in two.zip(colour.chunks_exact_mut(wide)) {
                        let (upper, lower) = two.split_at_mut(wide);
                        self.lines([upper, lower], colour);
                    }
                });
            }
        });
    }

    #[inline(always)]
    fn lines(self, two: [&mut [u16]; 2], colour: &mut [u16]) {
        let (black, step) = self.bright;
        for line in two {
            let places = line.as_chunks_mut::<2>().0.iter_mut();
            for (two, pair) in places.zip(colour.as_chunks::<2>().0) {
                let [blue, red] = pair.map(|sample| f32::from(sample) - GREY);
                let adds = self.adds[0] * blue + self.adds[1] * red;
                for sample in two {
                    *sample = ten(4096. + (f32::from(*sample) - black) * step + adds);
                }
            }
        }
        for pair in colour.as_chunks_mut::<2>().0 {
            let [blue, red] = pair.map(|sample| f32::from(sample) - GREY);
            pair[0] = ten(GREY + self.blue[0] * blue + self.blue[1] * red);
            pair[1] = ten(GREY + self.red[0] * blue + self.red[1] * red);
        }
    }
}

/// The nearest sample of ten bits.
#[inline(always)]
fn ten(sample: f32) -> u16 {
    (sample + 32.).clamp(0., 65_535.) as u16 & 0xFFC0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A picture whose samples say where they were.
    fn marked(size: Size) -> Planes {
        let mut planes = Planes::new(size);
        let (wide, bright) = (size.wide as usize, size.area() as usize);
        for (at, sample) in planes.samples_mut().iter_mut().enumerate() {
            let (x, y) = (at % wide, at / wide);
            *sample = if at < bright {
                (x * 100 + y) as u16
            } else {
                ((x / 2) * 200 + (y - bright / wide) * 2 + x % 2) as u16
            };
        }
        planes
    }

    #[test]
    fn a_camera_can_be_held_in_four_ways() {
        let size = Size { wide: 96, high: 64 };
        for (turn, corner) in [
            // What stands in the upper left corner afterwards: where it was.
            (Turn::Stay, (0, 0)),
            (Turn::Right, (0, 63)),
            (Turn::Half, (95, 63)),
            (Turn::Left, (95, 0)),
        ] {
            let after = turn.before(size);
            let (mut from, mut to) = (marked(size), Planes::new(after));
            turn.turn(&mut from, &mut to);
            let (x, y): (u16, u16) = corner;
            let samples = to.samples_mut();
            assert_eq!(samples[0], x * 100 + y, "{turn:?}");
            let colour = &samples[after.area() as usize..];
            let pair = x / 2 * 200 + y / 2 * 2;
            assert_eq!(colour[..2], [pair, pair + 1], "{turn:?}");
            // The way back is the other one.
            let back = match turn {
                Turn::Right => Turn::Left,
                Turn::Left => Turn::Right,
                same => same,
            };
            let mut again = Planes::new(size);
            back.turn(&mut to, &mut again);
            assert!(again.samples_mut() == from.samples_mut(), "{turn:?}");
        }
    }

    /// The same by the formulas of the standards, one step after the other.
    #[allow(clippy::many_single_char_names)] // As they write them.
    fn exact([y, u, v]: [f64; 3], from: Matrix, full: bool, to: Matrix) -> [f64; 3] {
        let shares = |of: Matrix| {
            let (red, blue) = of.shares();
            (f64::from(red), f64::from(blue))
        };
        let (y, u, v) = if full {
            (y / 255., (u - 128.) / 255., (v - 128.) / 255.)
        } else {
            ((y - 16.) / 219., (u - 128.) / 224., (v - 128.) / 224.)
        };
        let (red, blue) = shares(from);
        let r = y + 2. * (1. - red) * v;
        let b = y + 2. * (1. - blue) * u;
        let g = (y - red * r - blue * b) / (1. - red - blue);
        let (red, blue) = shares(to);
        let y = red * r + (1. - red - blue) * g + blue * b;
        [
            16. + 219. * y,
            128. + 224. * (b - y) / (2. * (1. - blue)),
            128. + 224. * (r - y) / (2. * (1. - red)),
        ]
    }

    #[test]
    fn colours_are_the_same_in_another_matrix() {
        let size = Size { wide: 64, high: 32 };
        for from in [Matrix::Bt601, Matrix::Bt709, Matrix::Bt2020] {
            for to in [Matrix::Bt709, Matrix::Bt2020] {
                for full in [false, true] {
                    let Some(paint) = Paint::new(from, full, to) else {
                        assert!(from == to && !full);
                        continue;
                    };
                    for colour in [
                        [126, 128, 128],
                        [90, 100, 160],
                        [150, 150, 90],
                        [60, 140, 120],
                    ] {
                        let mut planes = Planes::new(size);
                        let samples = planes.samples_mut();
                        samples[..64 * 32].fill(colour[0] << 8);
                        for pair in samples[64 * 32..].as_chunks_mut::<2>().0 {
                            *pair = [colour[1] << 8, colour[2] << 8];
                        }
                        paint.lay(&mut planes);
                        let should = exact(colour.map(f64::from), from, full, to);
                        let samples = planes.samples_mut();
                        for (is, should) in [0, 64 * 32, 64 * 32 + 1].into_iter().zip(should) {
                            let is = f64::from(samples[is]) / 256.;
                            assert!(
                                (is - should).abs() < 0.14,
                                "{from:?} {full} {to:?} {colour:?}: {is} {should}"
                            );
                        }
                    }
                }
            }
        }
    }
}
