//! A decoded picture as a window shows it: eight bits, no larger than needed.
//!
//! What a decoder leaves is far more than most windows have pixels for, and
//! all of it would go to another process and then to the graphics memory. So
//! it is made smaller here, in one step from the decoder's own memory. Each
//! thread takes some lines of the result: first lines of the source are laid
//! over one another, then the samples in them, so that few numbers are in use
//! at a time and all of them lie side by side. Ten bits become eight with a
//! fine pattern instead of steps.
#![forbid(unsafe_code)]

/// One plane where a decoder left it.
#[derive(Clone, Copy)]
pub(crate) struct Plane<'a> {
    pub samples: Samples<'a>,
    /// Samples from one line to the next.
    pub pitch: usize,
}

/// Its samples.
#[derive(Clone, Copy)]
pub(crate) enum Samples<'a> {
    Eight(&'a [u8]),
    /// Ten bits in sixteen, and what makes one of eight of them.
    Ten(&'a [u16], f32),
}

/// Ten bits at the upper end of the sixteen.
pub(crate) const UPPER: f32 = 1. / 256.;
/// Ten bits at the lower end.
pub(crate) const LOWER: f32 = 1. / 4.;

/// A picture where a decoder left it: brightness, then blue and red
/// difference in turn or in a plane each. Both sides of `size` are even.
#[derive(Clone, Copy)]
pub(crate) struct Surface<'a> {
    pub size: (usize, usize),
    pub bright: Plane<'a>,
    pub colour: Colour<'a>,
}

#[derive(Clone, Copy)]
pub(crate) enum Colour<'a> {
    Pairs(Plane<'a>),
    Apart([Plane<'a>; 2]),
}

/// Lanes that are added up beside each other.
const LANES: usize = 8;
const THREADS: usize = 8;

impl Plane<'_> {
    /// Line `at` from its first sample on.
    fn line(&self, at: usize, out: &mut [f32]) {
        let from = at * self.pitch;
        match self.samples {
            Samples::Eight(all) => {
                for (out, sample) in out.iter_mut().zip(&all[from..]) {
                    *out = f32::from(*sample);
                }
            }
            Samples::Ten(all, share) => {
                for (out, sample) in out.iter_mut().zip(&all[from..]) {
                    *out = f32::from(*sample) * share;
                }
            }
        }
    }

    /// Line `at` of pairs: all the first ones, then all the second ones.
    fn pairs(&self, at: usize, out: &mut [f32]) {
        let from = at * self.pitch;
        let (first, second) = out.split_at_mut(out.len() / 2);
        let out = first.iter_mut().zip(second);
        match self.samples {
            Samples::Eight(all) => {
                for ((a, b), pair) in out.zip(all[from..].as_chunks::<2>().0) {
                    (*a, *b) = (f32::from(pair[0]), f32::from(pair[1]));
                }
            }
            Samples::Ten(all, share) => {
                for ((a, b), pair) in out.zip(all[from..].as_chunks::<2>().0) {
                    (*a, *b) = (f32::from(pair[0]) * share, f32::from(pair[1]) * share);
                }
            }
        }
    }
}

/// What goes into each sample of a shorter line.
struct Axis {
    /// The first sample that does.
    from: Vec<usize>,
    /// How many do.
    taps: usize,
    /// How much of each.
    shares: Vec<f32>,
}

impl Axis {
    /// None where nothing changes. `beside`: how far the results lie from
    /// where they would in the middle of their share.
    fn new(from: usize, to: usize, beside: f64) -> Option<Self> {
        if from == to {
            return None;
        }
        let step = from as f64 / to as f64;
        // Never less than a pixel, for a result that is larger.
        let wide = step.max(1.);
        let taps = ((4. * wide).ceil() as usize + 1)
            .next_multiple_of(LANES)
            .min(from);
        let last = (from - taps) as f64;
        let mut axis = Self {
            from: Vec::with_capacity(to),
            taps,
            shares: Vec::with_capacity(to * taps),
        };
        for at in 0..to {
            let middle = (at as f64 + 0.5) * step - 0.5 + beside;
            let first = (middle - 2. * wide).ceil();
            let start = first.clamp(0., last);
            let all = axis.shares.len();
            axis.from.push(start as usize);
            axis.shares.resize(all + taps, 0.);
            let shares = &mut axis.shares[all..];
            let mut sum = 0.;
            let mut each = first;
            while each <= middle + 2. * wide {
                let share = cubic((each - middle).abs() / wide);
                // Beyond an edge its last sample goes on.
                let place = each.clamp(0., (from - 1) as f64) - start;
                shares[(place as usize).min(taps - 1)] += share as f32;
                sum += share;
                each += 1.;
            }
            for share in shares {
                *share /= sum as f32;
            }
        }
        Some(axis)
    }

    /// What goes into sample `at`.
    fn shares(&self, at: usize) -> &[f32] {
        &self.shares[at * self.taps..][..self.taps]
    }

    /// Lays the samples of a line together.
    fn gather(&self, line: &[f32], out: &mut [f32]) {
        for ((out, &from), shares) in out
            .iter_mut()
            .zip(&self.from)
            .zip(self.shares.chunks_exact(self.taps))
        {
            let (lines, rest) = line[from..from + self.taps].as_chunks::<LANES>();
            let (parts, last) = shares.as_chunks::<LANES>();
            let mut sums = [0.; LANES];
            for (line, part) in lines.iter().zip(parts) {
                for at in 0..LANES {
                    sums[at] += line[at] * part[at];
                }
            }
            let tail: f32 = rest.iter().zip(last).map(|(a, b)| a * b).sum();
            *out = sums.iter().sum::<f32>() + tail;
        }
    }
}

/// Catmull and Rom's curve: sharp, with next to no ringing.
fn cubic(x: f64) -> f64 {
    if x < 1. {
        (1.5 * x - 2.5) * x * x + 1.
    } else if x < 2. {
        ((-0.5 * x + 2.5) * x - 4.) * x + 2.
    } else {
        0.
    }
}

/// The lines of a plane that are in use, each read once.
struct Lines {
    wide: usize,
    /// The line each place holds.
    held: Vec<usize>,
    samples: Vec<f32>,
}

impl Lines {
    fn new(wide: usize, taps: usize) -> Self {
        Self {
            wide,
            held: vec![usize::MAX; taps],
            samples: vec![0.; wide * taps],
        }
    }

    /// Lays the lines for line `at` of the result together.
    fn gather(
        &mut self,
        axis: Option<&Axis>,
        at: usize,
        read: impl Fn(usize, &mut [f32]),
        out: &mut [f32],
    ) {
        let Some(axis) = axis else {
            return read(at, out);
        };
        out.fill(0.);
        for (line, &share) in (axis.from[at]..).zip(axis.shares(at)) {
            if share == 0. {
                continue;
            }
            let place = line % self.held.len();
            let samples = &mut self.samples[place * self.wide..][..self.wide];
            if self.held[place] != line {
                self.held[place] = line;
                read(line, samples);
            }
            for (out, sample) in out.iter_mut().zip(samples) {
                *out += *sample * share;
            }
        }
    }
}

/// Where a pattern of eight by eight rounds up, the order as spread as can be.
const PATTERN: [[f32; 8]; 8] = {
    let mut out = [[0.; 8]; 8];
    let mut at = 0;
    while at < 64 {
        let (x, y) = (at % 8, at / 8);
        let (mut value, mut bit) = (0, 0);
        while bit < 3 {
            let (a, b) = ((x >> bit) & 1, (y >> bit) & 1);
            value = value * 4 + ((a ^ b) * 2 + b);
            bit += 1;
        }
        out[y][x] = (value as f32 + 0.5) / 64.;
        at += 1;
    }
    out
};

/// A line in eight bits.
fn settle(line: &[f32], at: usize, out: &mut [u8]) {
    let pattern = &PATTERN[at % 8];
    let one = |sample: f32, over: f32| (sample + over).clamp(0., 255.) as i32 as u8;
    let (lines, rest) = line.as_chunks::<8>();
    let (outs, last) = out.as_chunks_mut::<8>();
    for (line, out) in lines.iter().zip(outs) {
        for at in 0..8 {
            out[at] = one(line[at], pattern[at]);
        }
    }
    for ((out, sample), over) in last.iter_mut().zip(rest).zip(pattern) {
        *out = one(*sample, *over);
    }
}

/// How large a picture of `size` is that fits into `room`: never larger than
/// it was, and even.
pub fn within(size: (u32, u32), room: (u32, u32)) -> (u32, u32) {
    let share = (f64::from(room.0) / f64::from(size.0))
        .min(f64::from(room.1) / f64::from(size.1))
        .min(1.);
    let side =
        |side: u32| ((f64::from(side) * share / 2.).round() as u32 * 2).clamp(2, side.max(2) & !1);
    (side(size.0), side(size.1))
}

/// What [`show`] made as straight RGBA, for small pictures that are drawn
/// without a shader.
pub fn rgba(nv12: &[u8], size: (u32, u32)) -> Vec<u8> {
    let (wide, high) = (size.0 as usize, size.1 as usize);
    let (bright, colour) = nv12.split_at(wide * high);
    let mut out = Vec::with_capacity(wide * high * 4);
    for (y, line) in bright.chunks_exact(wide).enumerate() {
        let pairs = colour[y / 2 * wide..][..wide].as_chunks::<2>().0;
        for (x, light) in line.iter().enumerate() {
            // Every second pixel stands between two of them.
            let (a, b) = (pairs[x / 2], pairs[x.div_ceil(2).min(pairs.len() - 1)]);
            let of = |at: usize| f32::midpoint(a[at].into(), b[at].into()) - 128.;
            let (light, blue, red) = ((f32::from(*light) - 16.) * 1.164_38, of(0), of(1));
            let whole = |value: f32| value.round().clamp(0., 255.) as u8;
            out.extend([
                whole(light + 1.792_74 * red),
                whole(light - 0.213_25 * blue - 0.532_91 * red),
                whole(light + 2.112_40 * blue),
                255,
            ]);
        }
    }
    out
}

/// The bytes a picture of this size has.
pub fn bytes(size: (u32, u32)) -> usize {
    size.0 as usize * size.1 as usize * 3 / 2
}

/// Writes the picture in `to`, which is even: brightness, then pairs of blue
/// and red difference. `out` is as long as [`bytes`] says.
pub(crate) fn show(surface: &Surface<'_>, to: (u32, u32), out: &mut [u8]) {
    let (wide, high) = (to.0 as usize, to.1 as usize);
    let (from_wide, from_high) = surface.size;
    // A sample of colour lies on the left one of its two columns and between
    // its two lines.
    let beside = (1. - from_wide as f64 / wide as f64) / 4.;
    let job = Job {
        surface,
        bright: [
            Axis::new(from_wide, wide, 0.),
            Axis::new(from_high, high, 0.),
        ],
        colour: [
            Axis::new(from_wide / 2, wide / 2, beside),
            Axis::new(from_high / 2, high / 2, 0.),
        ],
        wide,
    };
    let (bright, colour) = out.split_at_mut(wide * high);
    let pixels = (from_wide * from_high).max(wide * high);
    let most = crate::threads();
    let threads = (pixels >> 18).clamp(1, THREADS.min(most));
    let lines = (high / 2).div_ceil(threads);
    std::thread::scope(|scope| {
        let parts = bright
            .chunks_mut(2 * lines * wide)
            .zip(colour.chunks_mut(lines * wide));
        for (at, (bright, colour)) in parts.enumerate() {
            let job = &job;
            let mut work = move || {
                job.bright(2 * lines * at, bright);
                job.colour(lines * at, colour);
            };
            if threads == 1 {
                work();
            } else {
                scope.spawn(work);
            }
        }
    });
}

struct Job<'a> {
    surface: &'a Surface<'a>,
    bright: [Option<Axis>; 2],
    colour: [Option<Axis>; 2],
    wide: usize,
}

fn taps(axis: Option<&Axis>) -> usize {
    axis.map_or(1, |axis| axis.taps)
}

impl Job<'_> {
    /// Lines of brightness from `first` on.
    fn bright(&self, first: usize, out: &mut [u8]) {
        let plane = &self.surface.bright;
        let wide = self.surface.size.0;
        let [across, down] = [0, 1].map(|at| self.bright[at].as_ref());
        if let (None, None, Samples::Eight(all)) = (across, down, plane.samples) {
            for (line, out) in all[first * plane.pitch..]
                .chunks(plane.pitch)
                .zip(out.chunks_exact_mut(self.wide))
            {
                out.copy_from_slice(&line[..wide]);
            }
            return;
        }
        let mut lines = Lines::new(wide, taps(down));
        let (mut tall, mut line) = (vec![0.; wide], vec![0.; self.wide]);
        for (at, out) in (first..).zip(out.chunks_exact_mut(self.wide)) {
            lines.gather(down, at, |at, out| plane.line(at, out), &mut tall);
            let line = across.map_or(&tall, |axis| {
                axis.gather(&tall, &mut line);
                &line
            });
            settle(line, at, out);
        }
    }

    /// The same for colour.
    fn colour(&self, first: usize, out: &mut [u8]) {
        // Both differences of a line lie behind one another here.
        let (half, wide) = (self.surface.size.0 / 2, self.wide / 2);
        let [across, down] = [0, 1].map(|at| self.colour[at].as_ref());
        let read = |at: usize, out: &mut [f32]| match &self.surface.colour {
            Colour::Pairs(plane) => plane.pairs(at, out),
            Colour::Apart(planes) => {
                for (plane, out) in planes.iter().zip(out.chunks_exact_mut(half)) {
                    plane.line(at, out);
                }
            }
        };
        let mut lines = Lines::new(half * 2, taps(down));
        let (mut tall, mut line) = (vec![0.; half * 2], vec![0.; self.wide]);
        let mut settled = vec![0; self.wide];
        for (at, out) in (first..).zip(out.chunks_exact_mut(self.wide)) {
            lines.gather(down, at, read, &mut tall);
            let line = across.map_or(&tall, |axis| {
                for (from, to) in tall.chunks_exact(half).zip(line.chunks_exact_mut(wide)) {
                    axis.gather(from, to);
                }
                &line
            });
            let (blue, red) = settled.split_at_mut(wide);
            settle(&line[..wide], at, blue);
            settle(&line[wide..], at, red);
            for (pair, (blue, red)) in out
                .as_chunks_mut::<2>()
                .0
                .iter_mut()
                .zip(blue.iter().zip(red))
            {
                *pair = [*blue, *red];
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn surface<'a>(size: (usize, usize), bright: &'a [u16], colour: &'a [u16]) -> Surface<'a> {
        Surface {
            size,
            bright: Plane {
                samples: Samples::Ten(bright, UPPER),
                pitch: size.0,
            },
            colour: Colour::Pairs(Plane {
                samples: Samples::Ten(colour, UPPER),
                pitch: size.0,
            }),
        }
    }

    /// Brightness rises from left to right and colour from top to bottom.
    fn slope(size: (usize, usize)) -> (Vec<u16>, Vec<u16>) {
        let bright = (0..size.0 * size.1)
            .map(|at| ((at % size.0) * 800 / size.0 + 100) as u16 * 64)
            .collect();
        let colour = (0..size.0 * size.1 / 2)
            .map(|at| ((at / size.0) * 1600 / size.1 + 100) as u16 * 64)
            .collect();
        (bright, colour)
    }

    #[test]
    fn a_picture_keeps_its_slopes_at_every_size() {
        let size = (640, 360);
        let (bright, colour) = slope(size);
        let whole = surface(size, &bright, &colour);
        for to in [
            (640, 360),
            (480, 270 / 2 * 2),
            (320, 180),
            (214, 120),
            (64, 36),
        ] {
            let mut out = vec![0; bytes(to)];
            show(&whole, to, &mut out);
            let (wide, high) = (to.0 as usize, to.1 as usize);
            for y in [0, high / 3, high - 1] {
                for x in 0..wide {
                    let place = (x as f64 + 0.5) / wide as f64;
                    let is = f64::from(out[y * wide + x]);
                    let should = (place * 800. + 100.) / 4.;
                    assert!((is - should).abs() < 2., "{to:?} {x} {y}: {is} {should}");
                }
            }
            for y in 0..high / 2 {
                let place = (y as f64 + 0.5) / (high / 2) as f64;
                let is = f64::from(out[wide * (high + y) + wide / 2]);
                let should = (place * 800. + 100.) / 4.;
                assert!((is - should).abs() < 2., "{to:?} {y}: {is} {should}");
            }
        }
    }

    #[test]
    fn eight_bits_stay_as_they_are() {
        let size = (64, 32);
        let all: Vec<u8> = (0..64 * 48).map(|at| (at * 7 % 251) as u8).collect();
        let plane = |samples| Plane {
            samples: Samples::Eight(samples),
            pitch: 64,
        };
        let (bright, colour) = all.split_at(64 * 32);
        let pairs = Surface {
            size,
            bright: plane(bright),
            colour: Colour::Pairs(plane(colour)),
        };
        let mut out = vec![0; all.len()];
        show(&pairs, (64, 32), &mut out);
        assert_eq!(out, all);

        let (blue, red): (Vec<u8>, Vec<u8>) = colour
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| (pair[0], pair[1]))
            .unzip();
        let half = |samples| Plane {
            samples: Samples::Eight(samples),
            pitch: 32,
        };
        let apart = Surface {
            colour: Colour::Apart([half(&blue), half(&red)]),
            ..pairs
        };
        show(&apart, (64, 32), &mut out);
        assert_eq!(out, all);
    }

    #[test]
    fn ten_bits_are_told_apart_by_the_pattern() {
        let size = (64, 64);
        let (bright, colour) = (vec![(100 * 4 + 1) << 6; 64 * 64], vec![512 << 6; 64 * 32]);
        let mut out = vec![0; 64 * 96];
        show(&surface(size, &bright, &colour), (64, 64), &mut out);
        let sum: u32 = out[..64 * 64].iter().map(|s| u32::from(*s)).sum();
        // A hundred and a quarter, in the mean exactly.
        assert_eq!(sum, 64 * 64 * 100 + 64 * 16);
        assert!(out[64 * 64..].iter().all(|s| *s == 128));
    }

    #[test]
    fn a_picture_fits_into_its_room() {
        assert_eq!(within((3840, 2160), (2560, 1440)), (2560, 1440));
        assert_eq!(within((1080, 1920), (2560, 1440)), (810, 1440));
        assert_eq!(within((640, 360), (2560, 1440)), (640, 360));
        assert_eq!(within((3840, 32), (100, 100)), (100, 2));
    }
}
