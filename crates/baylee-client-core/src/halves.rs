//! The smaller copies of a picture, each a half of the one before, that a
//! renderer reads it by where it is drawn smaller than it is painted.

/// Halves a picture of four bytes a texel, row by row.
///
/// Colours are halved in the light they stand for and not in the numbers a
/// screen stores them as, or fine bright lines would fade as they shrink.
pub struct Halves {
    /// For a picture whose numbers are colours.
    tone: Option<Tone>,
    /// The size that is being halved: where it begins and what it measures.
    start: usize,
    width: usize,
    height: usize,
    /// The next row of its half.
    row: usize,
    sizes: u32,
}

impl Halves {
    /// For a picture of `width` × `height` texels, whose numbers are colours
    /// if `colour`.
    #[must_use]
    pub fn of(width: u32, height: u32, colour: bool) -> Self {
        Self {
            tone: colour.then(Tone::new),
            start: 0,
            width: width as usize,
            height: height as usize,
            row: 0,
            sizes: 1,
        }
    }

    /// Writes one row more behind `data`, which holds the picture and all of
    /// its halves so far. `false` once it holds them all, down to one texel.
    pub fn row(&mut self, data: &mut Vec<u8>) -> bool {
        if self.width.max(self.height) <= 1 {
            return false;
        }
        let (wide, high) = ((self.width / 2).max(1), (self.height / 2).max(1));
        if self.row == 0 {
            data.reserve(wide * high * 4);
        }
        for x in 0..wide {
            let four = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(dx, dy)| {
                let x = (2 * x + dx).min(self.width - 1);
                let y = (2 * self.row + dy).min(self.height - 1);
                let at = self.start + (y * self.width + x) * 4;
                [data[at], data[at + 1], data[at + 2], data[at + 3]]
            });
            data.extend(
                self.tone
                    .as_ref()
                    .map_or_else(|| mean(four), |tone| tone.mean(four)),
            );
        }
        self.row += 1;
        if self.row == high {
            self.start += self.width * self.height * 4;
            (self.width, self.height, self.row) = (wide, high, 0);
            self.sizes += 1;
        }
        true
    }

    /// How many sizes there are by now, the picture itself among them.
    #[must_use]
    pub const fn sizes(&self) -> u32 {
        self.sizes
    }
}

/// Four texels of numbers as one.
fn mean(four: [[u8; 4]; 4]) -> [u8; 4] {
    std::array::from_fn(|n| {
        let sum: u16 = four.iter().map(|texel| u16::from(texel[n])).sum();
        ((sum + 2) / 4) as u8
    })
}

/// Between the numbers a colour is stored in and the light they stand for.
struct Tone {
    /// The light of each number.
    light: [f32; 256],
    /// The number of each light, in steps fine enough for the darkest ones.
    number: Vec<u8>,
}

impl Tone {
    const STEPS: usize = 8192;

    fn new() -> Self {
        let light = std::array::from_fn(|n| {
            let c = n as f32 / 255.0;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        });
        let number = (0..=Self::STEPS)
            .map(|step| {
                let light = step as f32 / Self::STEPS as f32;
                let c = if light <= 0.003_130_8 {
                    light * 12.92
                } else {
                    1.055 * light.powf(1.0 / 2.4) - 0.055
                };
                (c * 255.0).round() as u8
            })
            .collect();
        Self { light, number }
    }

    /// Four texels as one. A clear one lends no colour, or every edge would
    /// grow a dark line.
    fn mean(&self, four: [[u8; 4]; 4]) -> [u8; 4] {
        let cover: f32 = four.iter().map(|texel| f32::from(texel[3])).sum();
        let of = |n: usize, texel: &[u8; 4]| self.light[usize::from(texel[n])];
        let mut mean = [0; 4];
        for (n, mean) in mean.iter_mut().enumerate().take(3) {
            let light = if cover > 0.0 {
                let covered = four.iter().map(|texel| of(n, texel) * f32::from(texel[3]));
                covered.sum::<f32>() / cover
            } else {
                four.iter().map(|texel| of(n, texel)).sum::<f32>() * 0.25
            };
            *mean = self.number[(light * Self::STEPS as f32 + 0.5) as usize];
        }
        mean[3] = (cover * 0.25).round() as u8;
        mean
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn halved(width: u32, height: u32, colour: bool, texels: &[[u8; 4]]) -> (Vec<u8>, u32) {
        let mut data = texels.as_flattened().to_vec();
        let mut halves = Halves::of(width, height, colour);
        while halves.row(&mut data) {}
        (data, halves.sizes())
    }

    /// A white and a black texel are one of half the light, which a screen
    /// stores as 188 and not as 128; numbers are halved as the numbers they
    /// are; and what is clear lends no colour.
    #[test]
    fn a_half_is_the_mean_of_its_light() {
        let (white, black) = ([255; 4], [0, 0, 0, 255]);
        let half = |colour, texels: [[u8; 4]; 2]| {
            let (data, sizes) = halved(2, 1, colour, &texels);
            assert_eq!(sizes, 2);
            data[8..].to_vec()
        };
        assert_eq!(half(true, [white, black]), [188, 188, 188, 255]);
        assert_eq!(half(false, [white, black]), [128, 128, 128, 255]);
        assert_eq!(half(true, [white, [0; 4]]), [255, 255, 255, 128]);
    }

    /// One colour is that colour in every size, however crooked the
    /// picture's sides, and every size is there.
    #[test]
    fn an_even_colour_stays_itself_down_to_one_texel() {
        for level in [0, 1, 7, 90, 200, 255] {
            let texel = [level, 255 - level, level / 2, 255];
            let (data, sizes) = halved(13, 6, true, &[texel; 78]);
            // 13 × 6, 6 × 3, 3 × 1, 1 × 1.
            assert_eq!(sizes, 4);
            assert_eq!(data.len(), (78 + 18 + 3 + 1) * 4);
            assert!(
                data.as_chunks::<4>().0.iter().all(|there| *there == texel),
                "{level}"
            );
        }
    }
}
