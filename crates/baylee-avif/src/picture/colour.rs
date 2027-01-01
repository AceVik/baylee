//! Between straight sRGB bytes and the planes AV1 codes: ten bits, full range,
//! BT.601 weights, colour samples in the middle of the pixels they stand for.
//! Reading also knows what other programs write: eight and twelve bits,
//! studio range, and the weights of BT.709 and BT.2020.
//!
//! Everything is whole-number arithmetic over whole rows, which the compiler
//! turns into vector code: twelve million pixels take about as long as a
//! frame on screen.

use super::BAD;
#[cfg(feature = "encode")]
use super::file::Chroma;
use crate::Error;
use rav1d_safe::{ColorRange, Frame, MatrixCoefficients, PixelLayout, Planes};

/// The fraction bits of a weight.
const FINE: u32 = 20;

/// Three planes of ten-bit samples, or one.
#[derive(Clone, Debug)]
#[cfg(feature = "encode")]
pub(super) struct Yuv {
    pub(super) width: usize,
    pub(super) height: usize,
    pub(super) chroma: Chroma,
    pub(super) planes: [Vec<u16>; 3],
}

#[cfg(feature = "encode")]
impl Yuv {
    /// The sides of a colour plane.
    pub(super) fn small(&self) -> (usize, usize) {
        match self.chroma {
            Chroma::None => (0, 0),
            Chroma::Half => (self.width.div_ceil(2), self.height.div_ceil(2)),
            Chroma::Full => (self.width, self.height),
        }
    }

    /// From straight RGBA rows. Opacity is not looked at.
    pub(super) fn colour(rgba: &[u8], width: usize, height: usize, full: bool) -> Self {
        let fixed = |x: f64| (x * f64::from(1 << FINE)).round() as i32;
        let scale = 1023. / 255.;
        let (kr, kb) = (0.299, 0.114);
        let luma = [kr, 1. - kr - kb, kb].map(|k| fixed(k * scale));
        // Weights of blue and red against brightness; each row adds up to 0.
        let blue = [-kr, kr + kb - 1., 1. - kb].map(|k| fixed(k * scale / (2. * (1. - kb))));
        let red = [1. - kr, kr + kb - 1., -kb].map(|k| fixed(k * scale / (2. * (1. - kr))));
        let weigh = |k: &[i32; 3], p: [i32; 3], shift: u32, zero: i32| {
            let sum = k[0] * p[0] + k[1] * p[1] + k[2] * p[2] + (1 << (shift - 1));
            ((sum >> shift) + zero).clamp(0, 1023) as u16
        };
        let chroma = if full { Chroma::Full } else { Chroma::Half };
        let mut out = Self {
            width,
            height,
            chroma,
            planes: [vec![0; width * height], Vec::new(), Vec::new()],
        };
        let (cw, ch) = out.small();
        for plane in &mut out.planes[1..] {
            plane.resize(cw * ch, 0);
        }
        let [y, u, v] = &mut out.planes;
        let (pixels, _) = rgba.as_chunks::<4>();
        let wide = |p: &[u8; 4]| [i32::from(p[0]), i32::from(p[1]), i32::from(p[2])];
        for (to, from) in y.iter_mut().zip(pixels) {
            *to = weigh(&luma, wide(from), FINE, 0);
        }
        if full {
            for ((u, v), from) in u.iter_mut().zip(v.iter_mut()).zip(pixels) {
                *u = weigh(&blue, wide(from), FINE, 512);
                *v = weigh(&red, wide(from), FINE, 512);
            }
            return out;
        }
        let rows = u.chunks_exact_mut(cw).zip(v.chunks_exact_mut(cw));
        for (row, (u, v)) in rows.enumerate() {
            let above = &pixels[2 * row * width..][..width];
            let below = &pixels[(2 * row + 1).min(height - 1) * width..][..width];
            for (at, (u, v)) in u.iter_mut().zip(v).enumerate() {
                let (left, right) = (2 * at, (2 * at + 1).min(width - 1));
                let four = [above[left], above[right], below[left], below[right]];
                let mut sum = [0; 3];
                for pixel in &four {
                    for (sum, c) in sum.iter_mut().zip(wide(pixel)) {
                        *sum += c;
                    }
                }
                *u = weigh(&blue, sum, FINE + 2, 512);
                *v = weigh(&red, sum, FINE + 2, 512);
            }
        }
        out
    }

    /// Opacity as a picture of brightness alone.
    pub(super) fn opacity(rgba: &[u8], width: usize, height: usize) -> Self {
        let level = |p: &[u8; 4]| ((u32::from(p[3]) * 1023 + 127) / 255) as u16;
        Self {
            width,
            height,
            chroma: Chroma::None,
            planes: [
                rgba.as_chunks::<4>().0.iter().map(level).collect(),
                Vec::new(),
                Vec::new(),
            ],
        }
    }
}

/// How a frame's samples become red, green and blue.
struct Mix {
    luma: i32,
    /// What is taken off brightness first.
    dark: i32,
    /// Red from red, green from blue, green from red, blue from blue.
    colour: [i32; 4],
    /// Where colour is none, in sixteenths.
    grey: i32,
}

impl Mix {
    fn of(frame: &Frame) -> Result<Self, Error> {
        let info = frame.color_info();
        let (kr, kb) = match info.matrix_coefficients {
            MatrixCoefficients::BT709 => (0.2126, 0.0722),
            MatrixCoefficients::BT2020NCL => (0.2627, 0.0593),
            MatrixCoefficients::BT601
            | MatrixCoefficients::BT470BG
            | MatrixCoefficients::Unspecified => (0.299, 0.114),
            _ => return Err(BAD),
        };
        let depth = frame.bit_depth();
        if !matches!(depth, 8 | 10 | 12) {
            return Err(BAD);
        }
        let step = f64::from(1 << (depth - 8));
        let (dark, luma, colour) = match info.color_range {
            ColorRange::Full => {
                let all = f64::from((1 << depth) - 1);
                (0., 255. / all, 255. / all)
            }
            ColorRange::Limited => (16. * step, 255. / (219. * step), 255. / (224. * step)),
        };
        let fixed = |x: f64| (x * f64::from(1 << FINE)).round() as i32;
        let kg = 1. - kr - kb;
        Ok(Self {
            luma: fixed(luma),
            dark: dark as i32,
            colour: [
                2. * (1. - kr),
                -2. * (1. - kb) * kb / kg,
                -2. * (1. - kr) * kr / kg,
                2. * (1. - kb),
            ]
            .map(|k| fixed(k * colour / 16.)),
            grey: 16 << (depth - 1),
        })
    }

    /// One row, its colour samples in sixteenths and one for each pixel.
    fn row<S: Copy + Into<i32>>(&self, y: &[S], u: &[i32], v: &[i32], out: &mut [u8]) {
        let (pixels, _) = out.as_chunks_mut::<4>();
        let half = 1 << (FINE - 1);
        let [rv, gu, gv, bu] = self.colour;
        for (((out, y), u), v) in pixels.iter_mut().zip(y).zip(u).zip(v) {
            let y = ((*y).into() - self.dark) * self.luma + half;
            let (u, v) = (*u - self.grey, *v - self.grey);
            let byte = |x: i32| (x >> FINE).clamp(0, 255) as u8;
            *out = [
                byte(y + v * rv),
                byte(y + u * gu + v * gv),
                byte(y + u * bu),
                255,
            ];
        }
    }
}

/// A colour row's samples in sixteenths, one for each pixel: three quarters
/// of the nearest and a quarter of the next, both ways.
fn spread<S: Copy + Into<i32>>(near: &[S], next: &[S], wide: bool, out: &mut [i32]) {
    let blend = |at: usize| 3 * near[at].into() + next[at].into();
    if wide {
        for (at, out) in out.iter_mut().enumerate() {
            *out = 4 * blend(at);
        }
        return;
    }
    let last = near.len() - 1;
    let mut before = blend(0);
    let mut here = before;
    for (at, pair) in out.chunks_mut(2).enumerate() {
        let after = blend((at + 1).min(last));
        pair[0] = 3 * here + before;
        if let Some(right) = pair.get_mut(1) {
            *right = 3 * here + after;
        }
        before = here;
        here = after;
    }
}

/// Straight RGBA of a whole frame, all of it opaque.
pub(super) fn rgba(frame: &Frame, size: (u32, u32), out: &mut Vec<u8>) -> Result<(), Error> {
    if (frame.width(), frame.height()) != size {
        return Err(BAD);
    }
    let (width, height) = (size.0 as usize, size.1 as usize);
    out.clear();
    out.resize(width * height * 4, 0);
    let mix = Mix::of(frame)?;
    // Colour samples across and down.
    let (wide, high) = match frame.pixel_layout() {
        PixelLayout::I444 | PixelLayout::I400 => (true, true),
        PixelLayout::I422 => (false, true),
        PixelLayout::I420 => (false, false),
    };
    let none = (vec![mix.grey; width], vec![mix.grey; width]);
    let (mut u, mut v) = none;
    macro_rules! paint {
        ($planes:expr) => {{
            let planes = $planes;
            let luma = planes.y();
            let colour = planes.u().zip(planes.v());
            for (at, out) in out.chunks_exact_mut(width * 4).enumerate() {
                if let Some((cu, cv)) = &colour {
                    let near = if high { at } else { at / 2 };
                    let next = match (high, at % 2) {
                        (true, _) => near,
                        (false, 0) => near.saturating_sub(1),
                        (false, _) => (near + 1).min(cu.height() - 1),
                    };
                    spread(cu.row(near), cu.row(next), wide, &mut u);
                    spread(cv.row(near), cv.row(next), wide, &mut v);
                }
                mix.row(luma.row(at), &u, &v, out);
            }
        }};
    }
    match frame.planes() {
        Planes::Depth8(planes) => paint!(planes),
        Planes::Depth16(planes) => paint!(planes),
    }
    Ok(())
}

/// Puts a decoded picture of brightness into the opacity of `out`.
pub(super) fn mask(frame: &Frame, size: (u32, u32), out: &mut [u8]) -> Result<(), Error> {
    if (frame.width(), frame.height()) != size {
        return Err(BAD);
    }
    let mix = Mix::of(frame)?;
    macro_rules! cut {
        ($planes:expr) => {{
            let luma = $planes.y();
            for (at, out) in out.chunks_exact_mut(size.0 as usize * 4).enumerate() {
                for (out, y) in out.as_chunks_mut::<4>().0.iter_mut().zip(luma.row(at)) {
                    let y = (i32::from(*y) - mix.dark) * mix.luma + (1 << (FINE - 1));
                    out[3] = (y >> FINE).clamp(0, 255) as u8;
                }
            }
        }};
    }
    match frame.planes() {
        Planes::Depth8(planes) => cut!(planes),
        Planes::Depth16(planes) => cut!(planes),
    }
    Ok(())
}

/// Whether a frame shows what was coded, give or take what coding loses: no
/// block of 32 samples may be off by more than an eighth of the range.
#[cfg(feature = "encode")]
pub(super) fn same(frame: &Frame, yuv: &Yuv) -> bool {
    let Planes::Depth16(planes) = frame.planes() else {
        return false;
    };
    let near = |seen: &rav1d_safe::PlaneView16<'_>, meant: &[u16], size: (usize, usize)| {
        if (seen.width(), seen.height()) != size {
            return false;
        }
        let mut off = vec![0u64; size.0.div_ceil(32)];
        for (at, meant) in meant.chunks_exact(size.0).enumerate() {
            let blocks = seen.row(at).chunks(32).zip(meant.chunks(32));
            for (off, (seen, meant)) in off.iter_mut().zip(blocks) {
                let squares = seen.iter().zip(meant).map(|(a, b)| {
                    let d = u32::from(a.abs_diff(*b));
                    d * d
                });
                *off += u64::from(squares.sum::<u32>());
            }
            if at % 32 == 31 || at + 1 == size.1 {
                let rows = at % 32 + 1;
                for (block, off) in off.iter_mut().enumerate() {
                    let wide = (size.0 - block * 32).min(32);
                    if *off > (wide * rows) as u64 * 128 * 128 {
                        return false;
                    }
                    *off = 0;
                }
            }
        }
        true
    };
    let [y, u, v] = &yuv.planes;
    near(&planes.y(), y, (yuv.width, yuv.height))
        && match (planes.u(), planes.v()) {
            (Some(seen), Some(other)) => {
                near(&seen, u, yuv.small()) && near(&other, v, yuv.small())
            }
            _ => yuv.chroma == Chroma::None,
        }
}

/// Takes most of the dither out of a picture that had to make do with 256
/// colours. Measured on six films turned into GIFs: what is left is mostly
/// closer to the film than the GIF was, and codes to half the bytes.
///
/// A guided filter (He, Sun and Tang, 2010) with each colour as its own
/// guide: where a pixel's neighbours differ by little it takes their mean,
/// where they differ by much it stays as it is.
#[cfg(feature = "encode")]
pub fn undither(rgba: &mut [u8], width: usize, height: usize) {
    /// What counts as little: the square of five steps.
    const LITTLE: f32 = 25.;
    let count = width * height;
    if width < 3 || height < 3 || rgba.len() != count * 4 {
        return;
    }
    bleed(rgba, width, height);
    let mut plane = vec![0f32; count];
    let mut squares = vec![0f32; count];
    let mut spare = vec![0f32; count];
    for channel in 0..3 {
        for (to, from) in plane.iter_mut().zip(rgba.as_chunks::<4>().0) {
            *to = f32::from(from[channel]);
        }
        for (to, from) in squares.iter_mut().zip(&plane) {
            *to = from * from;
        }
        mean(&mut plane, &mut spare, width);
        mean(&mut squares, &mut spare, width);
        // How much of itself a pixel keeps, and what it is given instead.
        for (keep, mean) in squares.iter_mut().zip(&mut plane) {
            let spread = (*keep - *mean * *mean).max(0.);
            *keep = spread / (spread + LITTLE);
            *mean *= 1. - *keep;
        }
        mean(&mut plane, &mut spare, width);
        mean(&mut squares, &mut spare, width);
        let pixels = rgba.as_chunks_mut::<4>().0.iter_mut();
        for ((pixel, keep), given) in pixels.zip(&squares).zip(&plane) {
            let value = keep * f32::from(pixel[channel]) + given;
            pixel[channel] = (value + 0.5).clamp(0., 255.) as u8;
        }
    }
}

/// Each sample's mean with its eight neighbours; past an edge the edge again.
#[cfg(feature = "encode")]
fn mean(plane: &mut [f32], spare: &mut [f32], width: usize) {
    for (to, row) in spare.chunks_exact_mut(width).zip(plane.chunks_exact(width)) {
        for (to, three) in to[1..].iter_mut().zip(row.windows(3)) {
            *to = three[0] + three[1] + three[2];
        }
        to[0] = 2. * row[0] + row[1];
        to[width - 1] = row[width - 2] + 2. * row[width - 1];
    }
    let last = plane.len() / width - 1;
    for (at, row) in plane.chunks_exact_mut(width).enumerate() {
        let line = |at: usize| &spare[at * width..][..width];
        let (above, here, below) = (
            line(at.saturating_sub(1)),
            line(at),
            line((at + 1).min(last)),
        );
        for (((to, a), b), c) in row.iter_mut().zip(above).zip(here).zip(below) {
            *to = (a + b + c) * (1. / 9.);
        }
    }
}

/// Gives what cannot be seen the colour of what can be seen beside it, so an
/// edge is not coded against black and nothing hidden leaves the device.
///
/// Colour spreads through ever smaller copies of the picture: each one's pixel
/// is the mean of the visible ones it covers, and a gap takes the value of the
/// smallest copy that knows one.
#[cfg(feature = "encode")]
pub(super) fn bleed(rgba: &mut [u8], width: usize, height: usize) {
    let (pixels, _) = rgba.as_chunks::<4>();
    if pixels.iter().all(|p| p[3] != 0) {
        return;
    }
    let mut levels = vec![(
        width,
        height,
        pixels
            .iter()
            .map(|p| {
                let a = f32::from(p[3]);
                [
                    f32::from(p[0]) * a,
                    f32::from(p[1]) * a,
                    f32::from(p[2]) * a,
                    a,
                ]
            })
            .collect::<Vec<_>>(),
    )];
    while let Some((w, h, from)) = levels.last()
        && w.max(h) > &1
    {
        let (w, h) = (*w, *h);
        let (nw, nh) = (w.div_ceil(2), h.div_ceil(2));
        let mut to = vec![[0f32; 4]; nw * nh];
        for (y, row) in from.chunks_exact(w).enumerate() {
            let to = &mut to[y / 2 * nw..][..nw];
            for (x, from) in row.iter().enumerate() {
                for (to, from) in to[x / 2].iter_mut().zip(from) {
                    *to += from;
                }
            }
        }
        levels.push((nw, nh, to));
    }
    // From the smallest up, a gap takes what stands for it one level above.
    for at in (1..levels.len()).rev() {
        let (fine, coarse) = levels.split_at_mut(at);
        let (Some((w, _, fine)), Some((cw, _, coarse))) = (fine.last_mut(), coarse.first()) else {
            break;
        };
        for (y, row) in fine.chunks_exact_mut(*w).enumerate() {
            for (x, pixel) in row.iter_mut().enumerate() {
                if pixel[3] == 0. {
                    let from = coarse[y / 2 * cw + x / 2];
                    let weight = from[3].max(1e-20);
                    *pixel = from.map(|c| c / weight * 1e-6);
                }
            }
        }
    }
    let (pixels, _) = rgba.as_chunks_mut::<4>();
    for (pixel, seen) in pixels.iter_mut().zip(&levels[0].2) {
        if pixel[3] == 0 {
            let colour = |c: f32| (c / seen[3].max(1e-20)).round().clamp(0., 255.) as u8;
            *pixel = [colour(seen[0]), colour(seen[1]), colour(seen[2]), 0];
        }
    }
}
