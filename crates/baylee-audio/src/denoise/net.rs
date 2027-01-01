//! `DeepFilterNet3`, one frame at a time.
//!
//! The network sees a frame as 32 loudness bands and the 96 lowest bins of the
//! spectrum. An encoder turns both into one embedding of 512 values, and two
//! decoders read it: one gives a gain per band, the other a filter of five
//! taps per low bin, which also repairs the phase. Everything is causal; the
//! two frames it looks ahead come from applying its answer to an older frame
//! (`super::Denoiser`).
//!
//! Planes lie channel last, one [`Wide`] per frequency, so every convolution
//! is a few matrix-vector products over 64 rows.

use super::kernel::{
    WIDE, Wide, columns, dots, grouped, halves, pointwise, scaled_add, separable, sigmoid, skip,
    tanh,
};
use super::small::{COLUMNS, Panel, Vector, Way};
use super::weights::Reader;

pub const BANDS: usize = 32;
/// Bins the deep filter covers: up to 4.8 kHz.
pub const LOW: usize = 96;
/// Taps of the deep filter, in frames.
pub const TAPS: usize = 5;
const HIDDEN: usize = 256;
const PANELS: usize = HIDDEN / WIDE;
const EMBEDDED: usize = 512;
/// What the decoder answers per low bin: a real and an imaginary part per tap.
const ANSWERS: usize = 2 * TAPS;

/// A depthwise convolution of three taps and the pointwise one behind it.
struct Separable {
    taps: [Wide; 3],
    matrix: Box<[Wide; WIDE]>,
    bias: Wide,
}

impl Separable {
    fn read(from: &mut Reader) -> Self {
        Self {
            taps: from.taps(),
            matrix: from.matrix(),
            bias: from.wide(),
        }
    }

    /// Over `x` with a zero on either side, every `STRIDE`th position.
    #[inline(always)]
    fn run<const FMA: bool, const STRIDE: usize>(&self, out: &mut [Wide], x: &[Wide]) {
        for (at, out) in out.iter_mut().enumerate() {
            let middle = at * STRIDE;
            let before = middle.checked_sub(1).and_then(|at| x.get(at));
            let around = [before, x.get(middle), x.get(middle + 1)]
                .map(|wide| wide.unwrap_or(const { &Wide::ZERO }));
            separable::<FMA>(out, around, &self.taps, &self.matrix, &self.bias);
        }
    }

    /// The transposed convolution: twice as many positions. An even one gets
    /// the middle tap of its own input, an odd one the outer taps of its two
    /// neighbours.
    #[inline(always)]
    fn widen<const FMA: bool>(&self, out: &mut [Wide], x: &[Wide]) {
        for (at, out) in out.iter_mut().enumerate() {
            let mut depth = [0.0; WIDE];
            if at % 2 == 0 {
                scaled_add::<FMA>(&mut depth, &x[at / 2], &self.taps[1]);
            } else {
                scaled_add::<FMA>(&mut depth, &x[at / 2], &self.taps[2]);
                if let Some(next) = x.get(at / 2 + 1) {
                    scaled_add::<FMA>(&mut depth, next, &self.taps[0]);
                }
            }
            pointwise::<FMA>(out, &depth, &self.matrix, &self.bias);
        }
    }
}

/// A gated recurrent unit of 256 values, the reset gate behind the matrix.
struct Gru {
    /// Each 64 rows of the input's and the state's matrix, for the update
    /// gate, the reset gate and the candidate.
    input: [[Panel; PANELS]; 3],
    state: [[Panel; PANELS]; 3],
    /// Update, reset, candidate of the input, candidate of the state.
    bias: [[Wide; PANELS]; 4],
}

impl Gru {
    fn read(from: &mut Reader) -> Self {
        let mut panels = || std::array::from_fn(|_| std::array::from_fn(|_| Panel::read(from)));
        Self {
            input: panels(),
            state: panels(),
            bias: std::array::from_fn(|_| from.taps()),
        }
    }

    #[inline(always)]
    fn run<const FMA: bool>(&self, way: Way, state: &mut [f32; HIDDEN], x: &[f32; HIDDEN]) {
        const { assert!(HIDDEN == COLUMNS) };
        let old = *state;
        let (x, h) = (Vector::new(x), Vector::new(&old));
        let [update, reset, fresh, carried] = &self.bias;
        let (now, _) = state.as_chunks_mut::<WIDE>();
        for (at, (now, old)) in now.iter_mut().zip(old.as_chunks::<WIDE>().0).enumerate() {
            let [xz, xr, xh] = self.input.each_ref().map(|gate| &gate[at]);
            let [hz, hr, hh] = self.state.each_ref().map(|gate| &gate[at]);
            let z = hz.times(way, xz.times(way, update[at].0, &x), &h);
            let r = hr.times(way, xr.times(way, reset[at].0, &x), &h);
            let fresh = xh.times(way, fresh[at].0, &x);
            let carried = hh.times(way, carried[at].0, &h);
            for lane in 0..WIDE {
                let z = sigmoid::<FMA>(z[lane]);
                let new = tanh::<FMA>(sigmoid::<FMA>(r[lane]) * carried[lane] + fresh[lane]);
                now[lane] = (1.0 - z) * new + z * old[lane];
            }
        }
    }
}

type Groups<const IN: usize, const OUT: usize> = Box<[[[f32; OUT]; IN]]>;

/// The trained numbers, shared by every running [`Net`].
pub struct Weights {
    bands_in: [Wide; 9],
    bands_in_bias: Wide,
    bands: [Separable; 3],
    low_in: [Wide; 9],
    low_in_matrix: Box<[Wide; WIDE]>,
    low_in_bias: Wide,
    low: Separable,
    low_embed: Groups<96, 16>,
    embed_in: Groups<32, 16>,
    embed: Gru,
    embed_out: Groups<16, 32>,
    speech: [f32; EMBEDDED],
    speech_bias: f32,
    gain_in: Groups<32, 16>,
    gain: [Gru; 2],
    gain_out: Groups<16, 32>,
    /// Skip connection and convolution of each of the decoder's stages.
    stages: [(Wide, Wide, Separable); 3],
    last_skip: (Wide, Wide),
    last: [Wide; 3],
    last_bias: f32,
    filter_in: Groups<64, 32>,
    filter: [Gru; 2],
    filter_skip: Groups<32, 16>,
    /// Per answer its five frames of 32 channels.
    past: [[[f32; 32]; TAPS]; ANSWERS],
    past_matrix: [[f32; ANSWERS]; ANSWERS],
    past_bias: [f32; ANSWERS],
    filter_out: Groups<16, 60>,
}

impl Weights {
    /// Reads the packed file, in its order.
    pub fn read() -> Self {
        let from = &mut Reader::new();
        let weights = Self {
            bands_in: from.taps(),
            bands_in_bias: from.wide(),
            bands: std::array::from_fn(|_| Separable::read(from)),
            low_in: from.taps(),
            low_in_matrix: from.matrix(),
            low_in_bias: from.wide(),
            low: Separable::read(from),
            low_embed: from.groups(32),
            embed_in: from.groups(16),
            embed: Gru::read(from),
            embed_out: from.groups(16),
            speech: from.row(),
            speech_bias: from.one(),
            gain_in: from.groups(16),
            gain: std::array::from_fn(|_| Gru::read(from)),
            gain_out: from.groups(16),
            stages: std::array::from_fn(|_| (from.wide(), from.wide(), Separable::read(from))),
            last_skip: (from.wide(), from.wide()),
            last: from.taps(),
            last_bias: from.one(),
            filter_in: from.groups(8),
            filter: std::array::from_fn(|_| Gru::read(from)),
            filter_skip: from.groups(16),
            past: std::array::from_fn(|_| std::array::from_fn(|_| from.row())),
            past_matrix: std::array::from_fn(|_| from.row()),
            past_bias: from.row(),
            filter_out: from.groups(16),
        };
        debug_assert_eq!(from.left(), 0);
        weights
    }
}

/// What the network hears of one frame.
#[derive(Clone, Copy)]
pub struct Heard {
    pub bands: [f32; BANDS],
    /// The low bins' real parts, then their imaginary ones.
    pub low: [[f32; LOW]; 2],
}

/// What it answers, for the frame two before.
pub struct Answer {
    /// How far the voice stands over the noise, in dB, from -15 to 35.
    pub speech: f32,
    pub gains: [f32; BANDS],
    /// Per low bin five complex taps, the oldest frame's first.
    pub filter: [[[f32; 2]; TAPS]; LOW],
}

/// The network's memory of one voice.
pub struct Net {
    /// The last three frames heard, the newest at `heard_at`.
    heard: [Heard; 3],
    heard_at: usize,
    embed: [f32; HIDDEN],
    gain: [[f32; HIDDEN]; 2],
    filter: [[f32; HIDDEN]; 2],
    /// The low bins' first plane of the last five frames.
    past: [Box<[Wide]>; TAPS],
    past_at: usize,
}

impl Net {
    pub fn new() -> Self {
        Self {
            heard: [Heard {
                bands: [0.0; BANDS],
                low: [[0.0; LOW]; 2],
            }; 3],
            heard_at: 0,
            embed: [0.0; HIDDEN],
            gain: [[0.0; HIDDEN]; 2],
            filter: [[0.0; HIDDEN]; 2],
            past: std::array::from_fn(|_| vec![Wide::ZERO; LOW].into()),
            past_at: 0,
        }
    }

    /// One frame through the network, with the best instructions this machine
    /// has.
    pub fn step(&mut self, weights: &Weights, heard: &Heard) -> Answer {
        #[cfg(any(target_arch = "x86_64", target_arch = "x86"))]
        {
            if is_x86_feature_detected!("avx512f") && is_x86_feature_detected!("fma") {
                // SAFETY: the machine was just asked for both features, and the
                // function is safe Rust otherwise.
                return unsafe { self.step_avx512(weights, heard) };
            }
            if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") {
                // SAFETY: as above.
                return unsafe { self.step_avx2(weights, heard) };
            }
            self.run::<false>(weights, heard)
        }
        #[cfg(not(any(target_arch = "x86_64", target_arch = "x86")))]
        self.run::<{ cfg!(target_arch = "aarch64") }>(weights, heard)
    }

    #[cfg(any(target_arch = "x86_64", target_arch = "x86"))]
    #[target_feature(enable = "avx512f,fma")]
    fn step_avx512(&mut self, weights: &Weights, heard: &Heard) -> Answer {
        self.run::<true>(weights, heard)
    }

    #[cfg(any(target_arch = "x86_64", target_arch = "x86"))]
    #[target_feature(enable = "avx2,fma")]
    fn step_avx2(&mut self, weights: &Weights, heard: &Heard) -> Answer {
        self.run::<true>(weights, heard)
    }

    #[inline(always)]
    fn run<const FMA: bool>(&mut self, w: &Weights, heard: &Heard) -> Answer {
        let way = Way::best();
        self.heard_at = (self.heard_at + 1) % 3;
        self.heard[self.heard_at] = *heard;
        self.past_at = (self.past_at + 1) % TAPS;

        // The encoder over the bands.
        let mut e0 = [Wide::ZERO; BANDS];
        for (at, out) in e0.iter_mut().enumerate() {
            out.0 = columns::<FMA>(
                w.bands_in_bias.0,
                &w.bands_in,
                &self.around(at, |heard| &heard.bands),
            );
            for value in &mut out.0 {
                *value = value.max(0.0);
            }
        }
        let (mut e1, mut e2, mut e3) = ([Wide::ZERO; 16], [Wide::ZERO; 8], [Wide::ZERO; 8]);
        w.bands[0].run::<FMA, 2>(&mut e1, &e0);
        w.bands[1].run::<FMA, 2>(&mut e2, &e1);
        w.bands[2].run::<FMA, 1>(&mut e3, &e2);

        // The encoder over the low bins: the first 32 channels hear the real
        // parts, the others the imaginary ones.
        let newest = self.past_at;
        for at in 0..LOW {
            let real = self.around(at, |heard| &heard.low[0]);
            let imaginary = self.around(at, |heard| &heard.low[1]);
            let depth = halves::<FMA>(&w.low_in, [&real, &imaginary]);
            pointwise::<FMA>(
                &mut self.past[newest][at],
                &depth,
                &w.low_in_matrix,
                &w.low_in_bias,
            );
        }
        let mut c1 = [Wide::ZERO; LOW / 2];
        w.low.run::<FMA, 2>(&mut c1, &self.past[newest]);

        // Both into one embedding.
        let mut flat = [0.0; LOW / 2 * WIDE];
        flatten(&mut flat, &c1);
        let mut sum = [0.0; EMBEDDED];
        grouped::<FMA, 96, 16, 4>(&mut sum, &flat, &w.low_embed);
        for (sum, value) in sum.iter_mut().zip(e3.iter().flat_map(|wide| &wide.0)) {
            *sum = sum.max(0.0) + value;
        }
        let mut small = [0.0; HIDDEN];
        grouped::<FMA, 32, 16, 4>(&mut small, &sum, &w.embed_in);
        relu(&mut small);
        w.embed.run::<FMA>(way, &mut self.embed, &small);
        let mut embedding = [0.0; EMBEDDED];
        grouped::<FMA, 16, 32, 2>(&mut embedding, &self.embed, &w.embed_out);
        relu(&mut embedding);
        let weights = w.speech.as_chunks().0.iter().map(|part| [part]);
        let [speech] = dots::<FMA, 1>(embedding.as_chunks().0.iter().zip(weights));

        Answer {
            speech: sigmoid::<FMA>(w.speech_bias + speech) * 50.0 - 15.0,
            gains: self.gains::<FMA>(way, w, &embedding, [&e0, &e1, &e2, &e3]),
            filter: self.filter::<FMA>(way, w, &embedding),
        }
    }

    /// The nine values around a position: three frames, the oldest first, of
    /// three neighbours.
    #[inline(always)]
    fn around<const N: usize>(&self, at: usize, plane: impl Fn(&Heard) -> &[f32; N]) -> [f32; 9] {
        std::array::from_fn(|tap| {
            let row = plane(&self.heard[(self.heard_at + 1 + tap / 3) % 3]);
            (at + tap % 3)
                .checked_sub(1)
                .and_then(|at| row.get(at))
                .copied()
                .unwrap_or(0.0)
        })
    }

    /// The first decoder: a gain per band.
    #[inline(always)]
    fn gains<const FMA: bool>(
        &mut self,
        way: Way,
        w: &Weights,
        embedding: &[f32; EMBEDDED],
        [e0, e1, e2, e3]: [&[Wide]; 4],
    ) -> [f32; BANDS] {
        let mut small = [0.0; HIDDEN];
        grouped::<FMA, 32, 16, 4>(&mut small, embedding, &w.gain_in);
        relu(&mut small);
        let [first, second] = &mut self.gain;
        w.gain[0].run::<FMA>(way, first, &small);
        w.gain[1].run::<FMA>(way, second, first);
        let mut wide = [0.0; EMBEDDED];
        grouped::<FMA, 16, 32, 2>(&mut wide, second, &w.gain_out);
        relu(&mut wide);

        let mut d3 = [Wide::ZERO; 8];
        for (d3, values) in d3.iter_mut().zip(wide.as_chunks::<WIDE>().0) {
            d3.0 = *values;
        }
        let [(s3, b3, t3), (s2, b2, t2), (s1, b1, t1)] = &w.stages;
        let add = |to: &mut [Wide], from: &[Wide], weight: &Wide, bias: &Wide| {
            for (to, from) in to.iter_mut().zip(from) {
                skip::<FMA>(to, from, weight, bias);
            }
        };
        add(&mut d3, e3, s3, b3);
        let mut d2 = [Wide::ZERO; 8];
        t3.run::<FMA, 1>(&mut d2, &d3);
        add(&mut d2, e2, s2, b2);
        let mut d1 = [Wide::ZERO; 16];
        t2.widen::<FMA>(&mut d1, &d2);
        add(&mut d1, e1, s1, b1);
        let mut d0 = [Wide::ZERO; BANDS];
        t1.widen::<FMA>(&mut d0, &d1);
        add(&mut d0, e0, &w.last_skip.0, &w.last_skip.1);
        std::array::from_fn(|at| {
            let around = (0..3).filter_map(|tap| {
                let wide = (at + tap).checked_sub(1).and_then(|at| d0.get(at))?;
                let weights = w.last[tap].0.as_chunks().0.iter().map(|part| [part]);
                Some(wide.0.as_chunks().0.iter().zip(weights))
            });
            let [gain] = dots::<FMA, 1>(around.flatten());
            sigmoid::<FMA>(w.last_bias + gain)
        })
    }

    /// The second decoder: five complex taps per low bin.
    #[inline(always)]
    fn filter<const FMA: bool>(
        &mut self,
        way: Way,
        w: &Weights,
        embedding: &[f32; EMBEDDED],
    ) -> [[[f32; 2]; TAPS]; LOW] {
        let mut small = [0.0; HIDDEN];
        grouped::<FMA, 64, 32, 2>(&mut small, embedding, &w.filter_in);
        relu(&mut small);
        let [first, second] = &mut self.filter;
        w.filter[0].run::<FMA>(way, first, &small);
        w.filter[1].run::<FMA>(way, second, first);
        let mut sum = [0.0; HIDDEN];
        grouped::<FMA, 32, 16, 4>(&mut sum, embedding, &w.filter_skip);
        for (sum, state) in sum.iter_mut().zip(second.iter()) {
            *sum += state;
        }
        let mut answers = [0.0; LOW * ANSWERS];
        grouped::<FMA, 16, 60, 1>(&mut answers, &sum, &w.filter_out);

        let mut filter = [[[0.0; 2]; TAPS]; LOW];
        for (at, (filter, answers)) in filter
            .iter_mut()
            .zip(answers.as_chunks::<ANSWERS>().0)
            .enumerate()
        {
            // What the first plane did over five frames goes past the memory,
            // the first 32 channels into the first five answers.
            let frames: [&[[f32; 32]]; TAPS] = std::array::from_fn(|tap| {
                self.past[(self.past_at + 1 + tap) % TAPS][at]
                    .0
                    .as_chunks()
                    .0
            });
            let mut heard = [0.0; ANSWERS];
            for (half, (heard, weights)) in heard
                .as_chunks_mut::<TAPS>()
                .0
                .iter_mut()
                .zip(w.past.as_chunks().0)
                .enumerate()
            {
                let frames = frames.map(|frame| &frame[half]);
                let [first, second, third, fourth, last]: &[[[f32; 32]; TAPS]; TAPS] = weights;
                let pair = |one: &'_ [[f32; 32]; TAPS], two: &'_ [[f32; 32]; TAPS]| {
                    let weights = one.iter().zip(two).map(|(one, two)| [one, two]);
                    dots::<FMA, 2>(frames.into_iter().zip(weights))
                };
                let ([first, second], [third, fourth]) = (pair(first, second), pair(third, fourth));
                let [last] = dots::<FMA, 1>(frames.into_iter().zip(last.iter().map(|part| [part])));
                *heard = [first, second, third, fourth, last];
            }
            let mut mixed = w.past_bias;
            for (column, heard) in w.past_matrix.iter().zip(heard) {
                for (mixed, weight) in mixed.iter_mut().zip(column) {
                    *mixed += weight * heard;
                }
            }
            for (tap, parts) in filter.iter_mut().enumerate() {
                for (part, value) in parts.iter_mut().enumerate() {
                    let answer = 2 * tap + part;
                    *value = tanh::<FMA>(answers[answer]) + mixed[answer].max(0.0);
                }
            }
        }
        filter
    }
}

#[inline(always)]
fn relu(values: &mut [f32]) {
    for value in values {
        *value = value.max(0.0);
    }
}

#[inline(always)]
fn flatten(flat: &mut [f32], wide: &[Wide]) {
    for (flat, wide) in flat.as_chunks_mut::<WIDE>().0.iter_mut().zip(wide) {
        *flat = wide.0;
    }
}
