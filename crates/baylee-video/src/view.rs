//! A decoded picture as a window shows it: eight bits, no larger than needed.
//!
//! What a decoder leaves is far more than most windows have pixels for, and
//! all of it would go to another process and then to the graphics memory. So
//! it is made smaller here, in one step from the decoder's own memory. Each
//! thread takes some lines of the result: first lines of the source are laid
//! over one another, then the samples in them, so that few numbers are in use
//! at a time and all of them lie side by side. Ten bits become eight with a
//! fine pattern instead of steps.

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
    /// Ten bits in sixteen, and how far they are from the upper end.
    Ten(&'a [u16], u32),
}

/// Ten bits at the upper end of the sixteen.
pub(crate) const UPPER: u32 = 0;
/// Ten bits at the lower end.
pub(crate) const LOWER: u32 = 6;

/// What makes one of eight bits of such a sample.
const fn share(up: u32) -> f32 {
    (1 << up) as f32 / 256.
}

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

/// Lines that are made shorter at the same time.
const LANES: usize = 8;
/// A sample of each of them.
type Column = [f32; LANES];
/// Columns that are added up at a time.
const COLUMNS: usize = 32;
/// Samples that are rounded at a time: so many that the compiler takes the
/// processor's registers for them and not for what comes after them.
const WIDE: usize = 64;
const THREADS: usize = 8;

impl Plane<'_> {
    /// Line `at` from its first sample on.
    #[inline(always)]
    fn line(&self, at: usize, out: &mut [f32]) {
        let from = at * self.pitch;
        match self.samples {
            Samples::Eight(all) => {
                for (out, sample) in out.iter_mut().zip(&all[from..]) {
                    *out = f32::from(*sample);
                }
            }
            Samples::Ten(all, up) => {
                let share = share(up);
                for (out, sample) in out.iter_mut().zip(&all[from..]) {
                    *out = f32::from(*sample) * share;
                }
            }
        }
    }

    /// Lines of `wide` samples from `first` on, as large as they are. So many
    /// beside each other belong `TOGETHER`.
    #[inline(always)]
    fn same<const TOGETHER: usize>(&self, first: usize, wide: usize, out: &mut [u8]) {
        for (at, out) in (first..).zip(out.chunks_exact_mut(wide)) {
            let from = at * self.pitch;
            match self.samples {
                Samples::Eight(all) => out.copy_from_slice(&all[from..][..wide]),
                Samples::Ten(all, up) => {
                    let over: [u16; WIDE] =
                        std::array::from_fn(|x| (PATTERN[at % 8][x / TOGETHER % 8] * 256.) as u16);
                    let one =
                        |sample: u16, over: u16| ((sample << up).saturating_add(over) >> 8) as u8;
                    let (lines, rest) = all[from..][..wide].as_chunks::<WIDE>();
                    let (outs, last) = out.as_chunks_mut::<WIDE>();
                    for (out, samples) in outs.iter_mut().zip(lines) {
                        for at in 0..WIDE {
                            out[at] = one(samples[at], over[at]);
                        }
                    }
                    for ((out, sample), over) in last.iter_mut().zip(rest).zip(over) {
                        *out = one(*sample, over);
                    }
                }
            }
        }
    }

    /// Line `at` of pairs: all the first ones, then all the second ones.
    #[inline(always)]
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
            Samples::Ten(all, up) => {
                let share = share(up);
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
        let taps = ((4. * wide).ceil() as usize + 1).min(from);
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

    /// Lays the samples of some lines together, which lie column by column:
    /// each share is for all of them, and nothing is added up inside a column.
    #[inline(always)]
    fn gather(&self, columns: &[Column], out: &mut [Column]) {
        let shares = self.shares.chunks_exact(self.taps);
        for ((out, &from), shares) in out.iter_mut().zip(&self.from).zip(shares) {
            let mut sums = [0.; LANES];
            for (column, share) in columns[from..][..self.taps].iter().zip(shares) {
                for at in 0..LANES {
                    sums[at] += column[at] * share;
                }
            }
            *out = sums;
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
    /// Where the ones start that make up a line, and how much of each.
    used: Vec<(usize, f32)>,
}

impl Lines {
    fn new(wide: usize, taps: usize) -> Self {
        Self {
            wide,
            held: vec![usize::MAX; taps],
            samples: vec![0.; wide * taps],
            used: Vec::with_capacity(taps),
        }
    }

    /// Lays the lines for line `at` of the result together.
    #[inline(always)]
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
        self.used.clear();
        for (line, &share) in (axis.from[at]..).zip(axis.shares(at)) {
            if share == 0. {
                continue;
            }
            let place = line % self.held.len();
            if self.held[place] != line {
                self.held[place] = line;
                read(line, &mut self.samples[place * self.wide..][..self.wide]);
            }
            self.used.push((place * self.wide, share));
        }
        // Some columns at a time through all the lines, so that what is added
        // up stays in the processor.
        for (at, out) in out.chunks_mut(COLUMNS).enumerate() {
            let mut sums = [0.; COLUMNS];
            for &(line, share) in &self.used {
                let samples = &self.samples[line + at * COLUMNS..][..out.len()];
                if let Ok(samples) = <&[f32; COLUMNS]>::try_from(samples) {
                    for at in 0..COLUMNS {
                        sums[at] += samples[at] * share;
                    }
                } else {
                    for (sum, sample) in sums.iter_mut().zip(samples) {
                        *sum += *sample * share;
                    }
                }
            }
            out.copy_from_slice(&sums[..out.len()]);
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

/// What a picture is made of: samples of eight bits for a screen, or of ten in
/// the upper part of sixteen for an encoder.
trait Out: Copy + Default + Send {
    /// A line that was made larger or smaller, the one at `at`.
    fn settle(line: &[f32], at: usize, out: &mut [Self]);

    /// Lines from `first` on that only change their bits. `TOGETHER` samples
    /// stand for one place.
    fn same<const TOGETHER: usize>(plane: &Plane<'_>, first: usize, wide: usize, out: &mut [Self]);
}

impl Out for u8 {
    #[inline(always)]
    fn settle(line: &[f32], at: usize, out: &mut [Self]) {
        settle(line, at, out);
    }

    #[inline(always)]
    fn same<const TOGETHER: usize>(plane: &Plane<'_>, first: usize, wide: usize, out: &mut [Self]) {
        plane.same::<TOGETHER>(first, wide, out);
    }
}

impl Out for u16 {
    #[inline(always)]
    fn settle(line: &[f32], _: usize, out: &mut [Self]) {
        for (out, sample) in out.iter_mut().zip(line) {
            // Half a step of ten bits more, as everything below it goes.
            let sum = sample + 0.125;
            let sum = if sum > 0. { sum } else { 0. };
            let sum = if sum < 255.75 { sum } else { 255.75 };
            // As for eight bits: eight of them lie behind the point.
            *out = (sum + 32_768.).to_bits() as Self & 0xFFC0;
        }
    }

    #[inline(always)]
    fn same<const TOGETHER: usize>(plane: &Plane<'_>, first: usize, wide: usize, out: &mut [Self]) {
        for (at, out) in (first..).zip(out.chunks_exact_mut(wide)) {
            let from = at * plane.pitch;
            match plane.samples {
                Samples::Eight(all) => {
                    for (out, sample) in out.iter_mut().zip(&all[from..]) {
                        *out = Self::from(*sample) << 8;
                    }
                }
                Samples::Ten(all, up) => {
                    for (out, sample) in out.iter_mut().zip(&all[from..]) {
                        *out = sample << up & 0xFFC0;
                    }
                }
            }
        }
    }
}

/// A line in eight bits.
#[inline(always)]
fn settle(line: &[f32], at: usize, out: &mut [u8]) {
    let over: [f32; WIDE] = std::array::from_fn(|x| PATTERN[at % 8][x % 8]);
    let one = |sample: f32, over: f32| {
        let sum = sample + over;
        let sum = if sum > 0. { sum } else { 0. };
        let sum = if sum < 255. { sum } else { 255. };
        // A number of this size has eight bits behind the point and the whole
        // ones right before them. Eight of them at a time go this way.
        ((sum + 32_768.).to_bits() >> 8) as u8
    };
    let (lines, rest) = line.as_chunks::<WIDE>();
    let (outs, last) = out.as_chunks_mut::<WIDE>();
    for (line, out) in lines.iter().zip(outs) {
        for at in 0..WIDE {
            out[at] = one(line[at], over[at]);
        }
    }
    for ((out, sample), over) in last.iter_mut().zip(rest).zip(over) {
        *out = one(*sample, over);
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
pub const fn bytes(size: (u32, u32)) -> usize {
    size.0 as usize * size.1 as usize * 3 / 2
}

/// Writes the picture in `to`, which is even: brightness, then pairs of blue
/// and red difference. `out` is as long as [`bytes`] says.
pub(crate) fn show(surface: &Surface<'_>, to: (u32, u32), out: &mut [u8]) {
    made(surface, to, out);
}

/// The same for an encoder, as the samples of [`crate::Planes`] are.
#[cfg(any(target_os = "windows", test))]
pub(crate) fn deep(surface: &Surface<'_>, to: (u32, u32), out: &mut [u16]) {
    made(surface, to, out);
}

fn made<T: Out>(surface: &Surface<'_>, to: (u32, u32), out: &mut [T]) {
    let (wide, high) = (to.0 as usize, to.1 as usize);
    let (from_wide, from_high) = surface.size;
    let job = Job::new(surface, (wide, high));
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
            let mut work = move || job.part(lines * at, bright, colour);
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

/// Makes lines of `PARTS` times `to` samples of some that have as many times
/// `from`, and puts each where it goes. The first one is line `first`.
#[inline(always)]
fn scale<'a, const PARTS: usize, T: Out + 'a>(
    (first, [across, down]): (usize, [Option<&Axis>; 2]),
    (from, to): (usize, usize),
    read: impl Fn(usize, &mut [f32]),
    mut outs: impl ExactSizeIterator<Item = &'a mut [T]>,
    mut put: impl FnMut(&[f32], usize, &mut [T]),
) {
    let mut lines = Lines::new(PARTS * from, down.map_or(1, |axis| axis.taps));
    let mut tall = vec![0.; PARTS * from];
    let Some(across) = across else {
        for (at, out) in (first..).zip(outs) {
            lines.gather(down, at, &read, &mut tall);
            put(&tall, at, out);
        }
        return;
    };
    let mut line = vec![0.; PARTS * to];
    let mut columns = vec![Column::default(); PARTS * from];
    let mut shorter = vec![Column::default(); PARTS * to];
    for first in (first..).step_by(LANES).take(outs.len().div_ceil(LANES)) {
        let count = outs.len().min(LANES);
        for lane in 0..count {
            lines.gather(down, first + lane, &read, &mut tall);
            for (column, sample) in columns.iter_mut().zip(&tall) {
                column[lane] = *sample;
            }
        }
        for (from, to) in columns.chunks_exact(from).zip(shorter.chunks_exact_mut(to)) {
            across.gather(from, to);
        }
        for (lane, out) in (0..count).zip(&mut outs) {
            for (sample, column) in line.iter_mut().zip(&shorter) {
                *sample = column[lane];
            }
            put(&line, first + lane, out);
        }
    }
}

impl<'a> Job<'a> {
    fn new(surface: &'a Surface<'a>, (wide, high): (usize, usize)) -> Self {
        let (from_wide, from_high) = surface.size;
        // A sample of colour lies on the left one of its two columns and
        // between its two lines.
        let beside = (1. - from_wide as f64 / wide as f64) / 4.;
        Self {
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
        }
    }

    /// Lines of colour from `first` on, and the ones of brightness they belong
    /// to.
    fn part<T: Out>(&self, first: usize, bright: &mut [T], colour: &mut [T]) {
        #[cfg(target_arch = "x86_64")]
        if std::arch::is_x86_feature_detected!("avx2") {
            // SAFETY: the processor was just asked for the only thing it needs.
            #[allow(unsafe_code)]
            return unsafe { self.part_by_eight(first, bright, colour) };
        }
        self.part_by_any(first, bright, colour);
    }

    /// The same once more for processors that take eight samples at a time.
    /// They come to the same numbers.
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn part_by_eight<T: Out>(&self, first: usize, bright: &mut [T], colour: &mut [T]) {
        self.part_by_any(first, bright, colour);
    }

    #[inline(always)]
    fn part_by_any<T: Out>(&self, first: usize, bright: &mut [T], colour: &mut [T]) {
        self.bright(2 * first, bright);
        self.colour(first, colour);
    }

    /// Lines of brightness from `first` on.
    #[inline(always)]
    fn bright<T: Out>(&self, first: usize, out: &mut [T]) {
        let plane = &self.surface.bright;
        let wide = self.surface.size.0;
        let [across, down] = [0, 1].map(|at| self.bright[at].as_ref());
        if let (None, None) = (across, down) {
            return T::same::<1>(plane, first, wide, out);
        }
        let read = |at: usize, out: &mut [f32]| plane.line(at, out);
        let out = out.chunks_exact_mut(self.wide);
        scale::<1, T>(
            (first, [across, down]),
            (wide, self.wide),
            read,
            out,
            T::settle,
        );
    }

    /// The same for colour.
    #[inline(always)]
    fn colour<T: Out>(&self, first: usize, out: &mut [T]) {
        // Both differences of a line lie behind one another here.
        let (half, wide) = (self.surface.size.0 / 2, self.wide / 2);
        let [across, down] = [0, 1].map(|at| self.colour[at].as_ref());
        if let (None, None, Colour::Pairs(plane)) = (across, down, self.surface.colour) {
            return T::same::<2>(&plane, first, self.wide, out);
        }
        let read = |at: usize, out: &mut [f32]| match &self.surface.colour {
            Colour::Pairs(plane) => plane.pairs(at, out),
            Colour::Apart(planes) => {
                for (plane, out) in planes.iter().zip(out.chunks_exact_mut(half)) {
                    plane.line(at, out);
                }
            }
        };
        let mut settled = vec![T::default(); self.wide];
        let out = out.chunks_exact_mut(self.wide);
        let put = |line: &[f32], at, out: &mut [T]| {
            let (blue, red) = settled.split_at_mut(wide);
            T::settle(&line[..wide], at, blue);
            T::settle(&line[wide..], at, red);
            for (pair, (blue, red)) in out
                .as_chunks_mut::<2>()
                .0
                .iter_mut()
                .zip(blue.iter().zip(red))
            {
                *pair = [*blue, *red];
            }
        };
        scale::<2, T>((first, [across, down]), (half, wide), read, out, put);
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

    /// An encoder gets ten bits, which are the source's own where nothing
    /// changes its size.
    #[test]
    fn what_an_encoder_gets_keeps_ten_bits() {
        let size = (640, 360);
        let (bright, colour) = slope(size);
        let whole = surface(size, &bright, &colour);
        let mut out = vec![0; bytes((640, 360))];
        deep(&whole, (640, 360), &mut out);
        assert!(out[..bright.len()] == bright && out[bright.len()..] == colour);
        for to in [(480, 270), (214, 120), (1280, 720)] {
            let mut out = vec![0; bytes(to)];
            deep(&whole, to, &mut out);
            let (wide, high) = (to.0 as usize, to.1 as usize);
            for x in 4..wide - 4 {
                let should = ((x as f64 + 0.5) / wide as f64) * 800. + 100.;
                let is = out[high / 2 * wide + x];
                assert!(is % 64 == 0 && (f64::from(is / 64) - should).abs() < 2.);
            }
        }
        let eight = Plane {
            samples: Samples::Eight(&[17; 64 * 64]),
            pitch: 64,
        };
        let eight = Surface {
            size: (64, 64),
            bright: eight,
            colour: Colour::Pairs(eight),
        };
        for to in [(64, 64), (32, 32)] {
            let mut out = vec![0; bytes(to)];
            deep(&eight, to, &mut out);
            assert!(out.iter().all(|sample| *sample == 17 << 8), "{to:?}");
        }
    }

    #[test]
    fn what_is_quick_is_right() {
        let size = (320, 180);
        let some = |at: usize, seed: usize| (at * seed % 1021) as u16;
        let bright: Vec<u16> = (0..320 * 180).map(|at| some(at, 7919) << 6).collect();
        let colour: Vec<u16> = (0..320 * 90).map(|at| some(at, 6101) << 6).collect();
        let surface = surface(size, &bright, &colour);
        for to in [(320, 180), (212, 120), (118, 66), (38, 22)] {
            alike::<u8>(&surface, to);
            alike::<u16>(&surface, to);
        }
    }

    fn alike<T: Out + PartialEq>(surface: &Surface<'_>, to: (usize, usize)) {
        let job = Job::new(surface, to);
        let mut outs = [(); 2].map(|()| vec![T::default(); to.0 * to.1 * 3 / 2]);
        let [quick, plain] = outs.each_mut().map(|out| out.split_at_mut(to.0 * to.1));
        job.part(0, quick.0, quick.1);
        job.part_by_any(0, plain.0, plain.1);
        assert!(outs[0] == outs[1], "{to:?}");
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
