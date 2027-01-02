//! What a camera means by its numbers, and the one meaning they have on their
//! way: BT.709 in limited range.
//!
//! So whoever receives a picture need not believe what its stream says of
//! colours, and another camera needs no new stream. Most webcams mean BT.601.
//! From one standard to the other the brightness changes by a little of each
//! colour, and the colours only among themselves, so a 1080p picture takes
//! well under a millisecond on each of a few threads.

use crate::view::bytes;

/// What the numbers of a picture stand for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Colours {
    /// How brightness and colour were made of red, green and blue.
    pub matrix: Matrix,
    /// Black is 0 and white is 255, not 16 and 235.
    pub full: bool,
}

/// The standard that says how much of each colour is in the brightness.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Matrix {
    /// Of standard television, and of JPEGs.
    Bt601,
    /// Of HD.
    Bt709,
    /// Of Ultra HD.
    Bt2020,
}

impl Colours {
    /// What encoders are told.
    pub const SENT: Self = Self {
        matrix: Matrix::Bt709,
        full: false,
    };
}

impl Matrix {
    /// The share of red and of blue in the brightness.
    const fn shares(self) -> (f64, f64) {
        match self {
            Self::Bt601 => (0.299, 0.114),
            Self::Bt709 => (0.2126, 0.0722),
            Self::Bt2020 => (0.2627, 0.0593),
        }
    }
}

/// Bits behind the point.
const POINT: u32 = 14;
/// A thread more for so many pixels.
const EACH: usize = 1 << 19;

/// What of each old number goes into a new one.
#[derive(Clone, Copy)]
struct Mix {
    /// Brightness, from itself, blue and red difference, and what is added.
    bright: [i32; 4],
    /// Blue difference, from blue and red.
    blue: [i32; 2],
    red: [i32; 2],
}

impl Mix {
    #[allow(clippy::cast_possible_truncation)] // all of them are below 4
    fn new(from: Colours) -> Self {
        let ((red, blue), (to_red, to_blue)) = (from.matrix.shares(), Matrix::Bt709.shares());
        let green = 1. - red - blue;
        let to_green = 1. - to_red - to_blue;
        // Red and blue are the brightness and so much of a difference, and
        // green has a little of both.
        let (of_red, of_blue) = (2. * (1. - red), 2. * (1. - blue));
        let (green_red, green_blue) = (-red * of_red / green, -blue * of_blue / green);
        // The same of the new brightness, beside the old one.
        let bright_red = to_red * of_red + to_green * green_red;
        let bright_blue = to_blue * of_blue + to_green * green_blue;
        let (to_of_red, to_of_blue) = (2. * (1. - to_red), 2. * (1. - to_blue));

        let (light, colour, black) = if from.full {
            (219. / 255., 224. / 255., 0.)
        } else {
            (1., 1., 16.)
        };
        // Brightness has 219 steps where a colour has 224.
        let beside = colour * 219. / 224.;
        let whole = |share: f64| (share * f64::from(1 << POINT)).round() as i32;
        Self {
            bright: [
                whole(light),
                whole(beside * bright_blue),
                whole(beside * bright_red),
                whole(16. - black * light + 0.5),
            ],
            blue: [
                whole(colour * (of_blue - bright_blue) / to_of_blue),
                whole(colour * -bright_red / to_of_blue),
            ],
            red: [
                whole(colour * -bright_blue / to_of_red),
                whole(colour * (of_red - bright_red) / to_of_red),
            ],
        }
    }

    /// Two lines of brightness at a time, and the colours between them.
    fn lines(self, wide: usize, bright: &mut [u8], colour: &mut [u8]) {
        let half = 1 << (POINT - 1);
        let whole = |sum: i32| (sum >> POINT).clamp(0, 255) as u8;
        let mut beside = vec![0; wide];
        for (bright, colour) in bright
            .chunks_mut(2 * wide)
            .zip(colour.chunks_exact_mut(wide))
        {
            let pairs = colour.as_chunks_mut::<2>().0;
            for (pair, beside) in pairs.iter_mut().zip(beside.as_chunks_mut::<2>().0) {
                let [blue, red] = pair.map(|value| i32::from(value) - 128);
                let of = |mix: [i32; 2]| mix[0] * blue + mix[1] * red;
                *beside = [of([self.bright[1], self.bright[2]]) + self.bright[3]; 2];
                *pair = [self.blue, self.red].map(|mix| whole(of(mix) + (128 << POINT) + half));
            }
            for line in bright.chunks_exact_mut(wide) {
                for (light, beside) in line.iter_mut().zip(&beside) {
                    *light = whole(i32::from(*light) * self.bright[0] + beside);
                }
            }
        }
    }
}

/// Gives a picture (its light, then its colours in pairs) the meaning it is
/// sent with.
pub(super) fn settle(nv12: &mut [u8], size: (u32, u32), from: Colours) {
    if from == Colours::SENT {
        return;
    }
    debug_assert_eq!(nv12.len(), bytes(size));
    let (wide, high) = (size.0 as usize, size.1 as usize);
    let mix = Mix::new(from);
    let (bright, colour) = nv12.split_at_mut(wide * high);
    let threads = (wide * high).div_ceil(EACH).min(crate::threads()).max(1);
    let lines = (high / 2).div_ceil(threads);
    let parts = bright
        .chunks_mut(2 * lines * wide)
        .zip(colour.chunks_mut(lines * wide));
    std::thread::scope(|scope| {
        for (bright, colour) in parts {
            let mut work = move || mix.lines(wide, bright, colour);
            if threads == 1 {
                work();
            } else {
                scope.spawn(work);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The numbers of a colour by the formulas of the standards.
    fn numbers([red, green, blue]: [f64; 3], of: Colours) -> [f64; 3] {
        let (by_red, by_blue) = of.matrix.shares();
        let light = by_red * red + (1. - by_red - by_blue) * green + by_blue * blue;
        let blue = (blue - light) / (2. * (1. - by_blue));
        let red = (red - light) / (2. * (1. - by_red));
        if of.full {
            [light * 255., blue * 255. + 128., red * 255. + 128.]
        } else {
            [light * 219. + 16., blue * 224. + 128., red * 224. + 128.]
        }
    }

    #[test]
    fn a_colour_stays_what_it_is() {
        let size = (64, 32);
        for matrix in [Matrix::Bt601, Matrix::Bt709, Matrix::Bt2020] {
            for full in [false, true] {
                let from = Colours { matrix, full };
                for at in 0..125_u32 {
                    let colour = [at % 5, at / 5 % 5, at / 25].map(|part| f64::from(part) / 4.);
                    let was = numbers(colour, from).map(|value| value.clamp(0., 255.));
                    let [light, blue, red] = was.map(|value| value.round() as u8);
                    let mut nv12 = vec![light; 64 * 32];
                    nv12.extend([blue, red].repeat(32 * 16));
                    settle(&mut nv12, size, from);
                    let goal = numbers(colour, Colours::SENT);
                    let found = [nv12[0], nv12[64 * 32], nv12[64 * 32 + 1]];
                    for (found, goal) in found.into_iter().zip(goal) {
                        // Each of three old numbers was rounded before.
                        let off = (f64::from(found) - goal).abs();
                        assert!(off < 1.6, "{from:?} {colour:?}: {found} {goal}");
                    }
                    // And everywhere the same.
                    assert!(nv12[..64 * 32].iter().all(|light| *light == nv12[0]));
                    let pairs = nv12[64 * 32..].as_chunks::<2>().0;
                    assert!(pairs.iter().all(|pair| pair[..] == nv12[64 * 32..][..2]));
                }
            }
        }
    }

    #[test]
    fn what_is_right_already_is_left_alone() {
        let size = (1280, 720);
        let picture: Vec<u8> = (0..bytes(size)).map(|at| (at * 7 % 251) as u8).collect();
        let mut same = picture.clone();
        settle(&mut same, size, Colours::SENT);
        assert!(same == picture);
        // Another range changes all of it, on every thread.
        let full = Colours {
            full: true,
            ..Colours::SENT
        };
        settle(&mut same, size, full);
        assert_eq!(same[0], 16);
        let (light, _) = same.split_at(1280 * 720);
        assert!(light.iter().all(|light| (16..=235).contains(light)));
    }
}
