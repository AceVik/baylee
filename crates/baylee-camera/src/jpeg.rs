//! A JPEG straight into NV12, without a picture in red, green and blue
//! between them.
//!
//! The decoder gives a few lines of each plane at a time. Brightness goes to
//! its place at once; the colours wait in a few kilobytes that stay in the
//! processor's nearest memory until they are laid into one another.

use zune_core::{bytestream::ZCursor, options::DecoderOptions};
use zune_jpeg::{JpegDecoder, PlaneInfo, RawImcuRowStatus};

use crate::pixels::{bytes, middle, pairs, pairs_of_two};

/// A JPEG works in squares of so many pixels.
const BLOCK: usize = 8;
/// What a camera may send beyond its size to fill the last square.
const BEYOND: usize = 2 * BLOCK;

/// The memory it needs in between, used for one picture after the other.
#[derive(Default)]
pub(crate) struct Jpeg {
    planes: [Vec<u8>; 3],
}

impl Jpeg {
    /// Fills `out`, an NV12 picture of this size without gaps. Nothing if it
    /// is no whole JPEG of this size.
    pub(crate) fn nv12(&mut self, jpeg: &[u8], size: (usize, usize), out: &mut [u8]) -> Option<()> {
        let (wide, high) = size;
        if (wide | high) % 2 != 0 || wide == 0 || out.len() != bytes(size) {
            return None;
        }
        let options = DecoderOptions::default()
            .set_max_width(wide + BEYOND)
            .set_max_height(high + BEYOND);
        let mut decoder = JpegDecoder::new_with_options(ZCursor::new(jpeg), options);
        decoder.decode_headers().ok()?;
        let mut raw = decoder.raw_output();
        let (planes, count) = (raw.layout()?, raw.num_components()?);
        let bright = planes[0];
        if bright.width < wide || bright.height < high {
            return None;
        }
        let share = Share::of(&planes[..count])?;
        // Alone, brightness comes square by square whatever it says.
        let rows = match share {
            Share::None => BLOCK,
            Share::Of { .. } => bright.vertical_sampling_factor * BLOCK,
        };
        for (plane, info) in self.planes.iter_mut().zip(planes).take(count) {
            plane.resize(info.width * rows, 0);
        }
        let strides = [planes[0].width, planes[1].width, planes[2].width];
        let fits = (bright.width, bright.height) == size;
        let (light, colour) = out.split_at_mut(wide * high);
        let parts = light
            .chunks_mut(wide * rows)
            .zip(colour.chunks_mut(wide * rows / 2));
        for (light, colour) in parts {
            let [between, blue, red] = &mut self.planes;
            let first = if fits { &mut *light } else { &mut between[..] };
            let mut into = [first, blue, red];
            match raw.decode_next_imcu_row(&mut into[..count], &strides[..count]) {
                Ok(RawImcuRowStatus::RowReady { .. }) => {}
                _ => return None,
            }
            if !fits {
                let lines = between.chunks(strides[0]);
                for (line, out) in lines.zip(light.chunks_exact_mut(wide)) {
                    out.copy_from_slice(&line[..wide]);
                }
            }
            for (row, out) in colour.chunks_exact_mut(wide).enumerate() {
                share.lay([blue, red], strides[1], row, out);
            }
        }
        Some(())
    }
}

/// How many pixels one sample of colour stands for.
#[derive(Clone, Copy)]
enum Share {
    /// There are none: a picture in grey.
    None,
    Of {
        across: usize,
        down: usize,
    },
}

impl Share {
    fn of(planes: &[PlaneInfo]) -> Option<Self> {
        let factors = |plane: &PlaneInfo| {
            (
                plane.horizontal_sampling_factor,
                plane.vertical_sampling_factor,
            )
        };
        match planes {
            [_] => Some(Self::None),
            [bright, blue, red] => {
                let (most, colour) = (factors(bright), factors(blue));
                let whole = |of: usize, by: usize| by > 0 && of.is_multiple_of(by);
                (colour == factors(red) && whole(most.0, colour.0) && whole(most.1, colour.1)).then(
                    || Self::Of {
                        across: most.0 / colour.0,
                        down: most.1 / colour.1,
                    },
                )
            }
            _ => None,
        }
    }

    /// Makes one line of blue and red in turn from planes of both, where
    /// `row` counts the lines of the result.
    fn lay(self, [blue, red]: [&[u8]; 2], stride: usize, row: usize, out: &mut [u8]) {
        let Self::Of { across, down } = self else {
            out.fill(128);
            return;
        };
        // The two lines of pixels this one stands for.
        let (upper, lower) = (2 * row / down, (2 * row + 1) / down);
        let line = |at: usize| at * stride..(at + 1) * stride;
        let blue = [&blue[line(upper)], &blue[line(lower)]];
        let red = [&red[line(upper)], &red[line(lower)]];
        match (across, upper == lower) {
            (2, true) => pairs(blue[0], red[0], out),
            (2, false) => pairs_of_two(blue, red, out),
            _ => rare(across, blue, red, out),
        }
    }
}

/// The colours of a JPEG no usual camera makes: as many as pixels, or a
/// quarter. Right, not fast.
fn rare(across: usize, blue: [&[u8]; 2], red: [&[u8]; 2], out: &mut [u8]) {
    let at = |lines: [&[u8]; 2], x: usize| {
        let of = |line: &[u8]| {
            let (left, right) = (2 * x / across, (2 * x + 1) / across);
            let left = line[left];
            // An odd picture has no sample there.
            middle(left, line.get(right).copied().unwrap_or(left))
        };
        middle(of(lines[0]), of(lines[1]))
    };
    for (x, out) in out.as_chunks_mut::<2>().0.iter_mut().enumerate() {
        *out = [at(blue, x), at(red, x)];
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pixels::tests::noise;

    /// Made of numbers that change evenly from pixel to pixel:
    ///
    /// ```text
    /// ffmpeg -f lavfi -i "color=black:s=50x38,format=yuvj444p,\
    /// setparams=range=pc,geq=lum=40+2*X+Y:cb=90+X:cr=170-2*Y" -frames:v 1 \
    /// -pix_fmt yuvj422p -huffman default -q:v 1 -bitexact 422.jpg
    /// ```
    const FILES: [(&str, &[u8]); 3] = [
        ("4:2:0", include_bytes!("../tests/files/420.jpg")),
        ("4:2:2", include_bytes!("../tests/files/422.jpg")),
        ("4:4:4", include_bytes!("../tests/files/444.jpg")),
    ];
    const SIZE: (usize, usize) = (50, 38);

    fn decoded(jpeg: &[u8], size: (usize, usize)) -> Option<Vec<u8>> {
        let mut out = vec![0; bytes(size)];
        Jpeg::default().nv12(jpeg, size, &mut out).map(|()| out)
    }

    fn check(out: &[u8], (wide, high): (usize, usize), what: &str) {
        let (bright, colour) = out.split_at(wide * high);
        let near = |is: u8, should: usize, at: usize| {
            assert!(
                usize::from(is).abs_diff(should) <= 3,
                "{what}: {is}, not {should} at {at}"
            );
        };
        for (at, &light) in bright.iter().enumerate() {
            near(light, 40 + 2 * (at % wide) + at / wide, at);
        }
        for (at, &[blue, red]) in colour.as_chunks().0.iter().enumerate() {
            let (x, y) = (at % (wide / 2) * 2, at / (wide / 2) * 2);
            near(blue, 90 + x, at);
            near(red, 169 - 2 * y, at);
        }
    }

    /// A JPEG without the tables most webcams leave out.
    fn bare(jpeg: &[u8]) -> Vec<u8> {
        let (mut out, mut at) = (jpeg[..2].to_vec(), 2);
        loop {
            let (kind, len) = (jpeg[at + 1], &jpeg[at + 2..at + 4]);
            let end = at + 2 + usize::from(u16::from_be_bytes([len[0], len[1]]));
            if kind != 0xc4 {
                out.extend_from_slice(&jpeg[at..end]);
            }
            at = end;
            if kind == 0xda {
                out.extend_from_slice(&jpeg[at..]);
                return out;
            }
        }
    }

    #[test]
    fn every_kind_has_the_right_numbers_in_the_right_places() {
        for (what, jpeg) in FILES {
            check(&decoded(jpeg, SIZE).unwrap(), SIZE, what);
            // The decoder's last squares reach beyond what is asked for.
            check(&decoded(jpeg, (48, 36)).unwrap(), (48, 36), what);
            let bare = bare(jpeg);
            assert!(bare.len() + 400 < jpeg.len());
            check(&decoded(&bare, SIZE).unwrap(), SIZE, what);
        }
    }

    #[test]
    fn one_in_grey_has_no_colour() {
        let (wide, high) = SIZE;
        let light = |at: usize| (40 + 2 * (at % wide) + at / wide) as u8;
        let light: Vec<u8> = (0..wide * high).map(light).collect();
        let mut jpeg = vec![];
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 100)
            .encode(&light, 50, 38, image::ExtendedColorType::L8)
            .unwrap();
        let out = decoded(&jpeg, SIZE).unwrap();
        let (bright, colour) = out.split_at(wide * high);
        assert!(bright.iter().zip(&light).all(|(a, b)| a.abs_diff(*b) <= 2));
        assert!(colour.iter().all(|&none| none == 128));
    }

    #[test]
    fn what_is_no_whole_picture_of_this_size_is_refused() {
        let (_, jpeg) = FILES[1];
        for size in [(52, 38), (50, 40), (30, 20), (49, 38), (0, 0)] {
            assert!(decoded(jpeg, size).is_none(), "{size:?}");
        }
        assert!(decoded(&jpeg[..jpeg.len() * 3 / 4], SIZE).is_none());
        assert!(decoded(&jpeg[..40], SIZE).is_none());
        assert!(decoded(&[], SIZE).is_none());
        assert!(decoded(&noise(2000), SIZE).is_none());
        // Whatever a bad cable makes of it, it ends.
        for (at, flip) in noise(600).into_iter().enumerate() {
            let mut jpeg = jpeg.to_vec();
            let place = at * 7 % jpeg.len();
            jpeg[place] ^= flip;
            decoded(&jpeg, SIZE);
        }
    }

    #[test]
    fn colours_of_every_share_are_what_the_plain_way_makes_of_them() {
        let (wide, rows) = (32, 8);
        for (across, down) in [(1, 1), (1, 2), (2, 1), (2, 2), (4, 1), (4, 2)] {
            // As many samples as `rows` lines of pixels need, and no more.
            let stride = wide / across;
            let noise = noise(2 * stride * rows);
            let planes: [&[u8]; 2] = noise.split_at(stride * rows / down).into();
            let share = Share::Of { across, down };
            for row in 0..rows / 2 {
                let mut out = vec![0; wide];
                share.lay(planes, stride, row, &mut out);
                for (at, &out) in out.iter().enumerate() {
                    let sample = |x: usize, y: usize| {
                        let x = (at / 2 * 2 + x) / across;
                        f32::from(planes[at % 2][(2 * row + y) / down * stride + x])
                    };
                    let sum = sample(0, 0) + sample(1, 0) + sample(0, 1) + sample(1, 1);
                    // Rounded up twice at the most.
                    let over = f32::from(out) - sum / 4.;
                    assert!((0. ..=1.).contains(&over), "{across} {down} {at} {over}");
                }
            }
        }
    }
}
