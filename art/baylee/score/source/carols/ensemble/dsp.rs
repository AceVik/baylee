//! Signal tools without a dependency: FFT, pitch, filters, loudness, a sinc reader.
use std::f64::consts::{PI, TAU};

/// Radix-2 FFT in place; `inverse` is not scaled.
pub fn fft(re: &mut [f64], im: &mut [f64], inverse: bool) {
    let n = re.len();
    assert!(n.is_power_of_two());
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let ang = if inverse { TAU } else { -TAU } / len as f64;
        let (wr, wi) = (ang.cos(), ang.sin());
        for start in (0..n).step_by(len) {
            let (mut cr, mut ci) = (1.0, 0.0);
            for k in start..start + len / 2 {
                let (ur, ui) = (re[k], im[k]);
                let h = k + len / 2;
                let (vr, vi) = (re[h] * cr - im[h] * ci, re[h] * ci + im[h] * cr);
                re[k] = ur + vr;
                im[k] = ui + vi;
                re[h] = ur - vr;
                im[h] = ui - vi;
                (cr, ci) = (cr * wr - ci * wi, cr * wi + ci * wr);
            }
        }
        len <<= 1;
    }
}

/// YIN's normalised difference over lags `0..max` for a window of `win` samples.
pub fn yin(x: &[f32], win: usize, max: usize) -> Vec<f64> {
    let need = win + max;
    let size = (need + win).next_power_of_two();
    let (mut ar, mut ai) = (vec![0.0; size], vec![0.0; size]);
    let (mut br, mut bi) = (vec![0.0; size], vec![0.0; size]);
    for i in 0..win {
        ar[i] = x[i] as f64;
    }
    for i in 0..need {
        br[i] = x[i] as f64;
    }
    fft(&mut ar, &mut ai, false);
    fft(&mut br, &mut bi, false);
    for i in 0..size {
        let (r, m) = (ar[i] * br[i] + ai[i] * bi[i], ar[i] * bi[i] - ai[i] * br[i]);
        ar[i] = r;
        ai[i] = m;
    }
    fft(&mut ar, &mut ai, true);
    let mut power = vec![0.0; need + 1];
    for i in 0..need {
        power[i + 1] = power[i] + (x[i] as f64).powi(2);
    }
    let mut out = vec![1.0; max];
    let mut sum = 0.0;
    for lag in 1..max {
        let d = (power[win] + power[lag + win] - power[lag] - 2.0 * ar[lag] / size as f64).max(0.0);
        sum += d;
        out[lag] = if sum > 0.0 { d * lag as f64 / sum } else { 1.0 };
    }
    out
}

pub fn midi_hz(midi: f64) -> f64 {
    440.0 * 2f64.powf((midi - 69.0) / 12.0)
}

pub fn hz_midi(hz: f64) -> f64 {
    69.0 + 12.0 * (hz / 440.0).log2()
}

pub fn db(x: f64) -> f64 {
    20.0 * x.max(1e-9).log10()
}

pub fn gain(db: f64) -> f64 {
    10f64.powf(db / 20.0)
}

/// The fundamental near `near` (MIDI), from one window; None when nothing there repeats.
pub fn pitch_near(x: &[f32], rate: f64, near: f64, reach: f64) -> Option<f64> {
    let long = rate / midi_hz(near - reach);
    let short = rate / midi_hz(near + reach);
    let max = long.ceil() as usize + 3;
    let win = (max * 3).max(2048);
    if x.len() < win + max {
        return None;
    }
    let d = yin(x, win, max);
    let (lo, hi) = (short.floor() as usize, (long.ceil() as usize).min(max - 2));
    let best = (lo.max(2)..=hi).min_by(|a, b| d[*a].total_cmp(&d[*b]))?;
    if d[best] > 0.35 || best <= lo || best >= hi {
        return None;
    }
    let (a, b, c) = (d[best - 1], d[best], d[best + 1]);
    let shift = if a + c - 2.0 * b > 1e-12 { 0.5 * (a - c) / (a + c - 2.0 * b) } else { 0.0 };
    Some(hz_midi(rate / (best as f64 + shift)))
}

/// A second-order filter (RBJ's cookbook forms), one channel.
#[derive(Clone, Copy, Default)]
pub struct Biquad {
    b: [f64; 3],
    a: [f64; 2],
    z: [f64; 2],
}

impl Biquad {
    fn norm(b: [f64; 3], a: [f64; 3]) -> Self {
        Biquad { b: b.map(|v| v / a[0]), a: [a[1] / a[0], a[2] / a[0]], z: [0.0; 2] }
    }
    pub fn high_pass(rate: f64, hz: f64, q: f64) -> Self {
        let w = TAU * hz / rate;
        let (c, al) = (w.cos(), w.sin() / (2.0 * q));
        Self::norm([(1.0 + c) / 2.0, -1.0 - c, (1.0 + c) / 2.0], [1.0 + al, -2.0 * c, 1.0 - al])
    }
    pub fn low_pass(rate: f64, hz: f64, q: f64) -> Self {
        let w = TAU * hz.min(rate * 0.49) / rate;
        let (c, al) = (w.cos(), w.sin() / (2.0 * q));
        Self::norm([(1.0 - c) / 2.0, 1.0 - c, (1.0 - c) / 2.0], [1.0 + al, -2.0 * c, 1.0 - al])
    }
    pub fn peak(rate: f64, hz: f64, q: f64, db: f64) -> Self {
        let w = TAU * hz / rate;
        let (c, al, a) = (w.cos(), w.sin() / (2.0 * q), 10f64.powf(db / 40.0));
        Self::norm([1.0 + al * a, -2.0 * c, 1.0 - al * a], [1.0 + al / a, -2.0 * c, 1.0 - al / a])
    }
    pub fn high_shelf(rate: f64, hz: f64, db: f64) -> Self {
        let a = 10f64.powf(db / 40.0);
        let w = TAU * hz / rate;
        let (c, s) = (w.cos(), w.sin());
        let r = 2.0 * a.sqrt() * (s / 2.0 * 2f64.sqrt());
        Self::norm(
            [a * ((a + 1.0) + (a - 1.0) * c + r), -2.0 * a * ((a - 1.0) + (a + 1.0) * c), a * ((a + 1.0) + (a - 1.0) * c - r)],
            [(a + 1.0) - (a - 1.0) * c + r, 2.0 * ((a - 1.0) - (a + 1.0) * c), (a + 1.0) - (a - 1.0) * c - r],
        )
    }
    pub fn run(&mut self, x: f64) -> f64 {
        let y = self.b[0] * x + self.z[0];
        self.z[0] = self.b[1] * x - self.a[0] * y + self.z[1];
        self.z[1] = self.b[2] * x - self.a[1] * y;
        y
    }
}

/// The two filters of ITU-R BS.1770's K weighting.
pub fn k_weight(rate: f64) -> [Biquad; 2] {
    [Biquad::high_shelf(rate, 1681.97, 4.0), Biquad::high_pass(rate, 38.13, 0.5003)]
}

/// Integrated loudness (LUFS) with the two gates of BS.1770.
pub fn loudness(x: &[[f32; 2]], rate: f64) -> f64 {
    let blocks = k_blocks(x, rate, 0.4, 0.1);
    let to_l = |p: f64| -0.691 + 10.0 * p.max(1e-12).log10();
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len().max(1) as f64;
    let loud: Vec<f64> = blocks.into_iter().filter(|p| to_l(*p) > -70.0).collect();
    let rel = to_l(mean(&loud)) - 10.0;
    let kept: Vec<f64> = loud.into_iter().filter(|p| to_l(*p) > rel).collect();
    to_l(mean(&kept))
}

/// K-weighted power (both channels summed) in blocks of `len` seconds every `hop` seconds.
pub fn k_blocks(x: &[[f32; 2]], rate: f64, len: f64, hop: f64) -> Vec<f64> {
    let mut f = [k_weight(rate), k_weight(rate)];
    let mut cum = Vec::with_capacity(x.len() + 1);
    cum.push(0.0);
    let mut sum = 0.0;
    for s in x {
        for c in 0..2 {
            let mut v = s[c] as f64;
            for q in f[c].iter_mut() {
                v = q.run(v);
            }
            sum += v * v;
        }
        cum.push(sum);
    }
    let (n, h) = ((len * rate) as usize, (hop * rate) as usize);
    let mut out = Vec::new();
    let mut i = 0;
    while i + n <= x.len() {
        out.push((cum[i + n] - cum[i]) / n as f64);
        i += h;
    }
    out
}

/// Windowed-sinc reader: reads a take at a fractional place without aliasing.
pub struct Sinc {
    table: Vec<f32>,
    half: usize,
}

const PHASES: usize = 512;

impl Sinc {
    /// `cut` is the pass band as a part of the take's Nyquist (1 or less when reading faster).
    pub fn new(cut: f64) -> Self {
        let half = 24usize;
        let mut table = vec![0f32; (PHASES + 1) * half * 2];
        let beta = 9.0;
        for p in 0..=PHASES {
            let frac = p as f64 / PHASES as f64;
            let row = &mut table[p * half * 2..(p + 1) * half * 2];
            let mut sum = 0.0;
            for (i, t) in row.iter_mut().enumerate() {
                let x = i as f64 - (half as f64 - 1.0) - frac;
                let s = if x.abs() < 1e-9 { cut } else { (PI * x * cut).sin() / (PI * x) };
                let r = x / half as f64;
                let w = if r.abs() >= 1.0 { 0.0 } else { bessel0(beta * (1.0 - r * r).sqrt()) / bessel0(beta) };
                *t = (s * w) as f32;
                sum += s * w;
            }
            for t in row.iter_mut() {
                *t = (*t as f64 / sum) as f32;
            }
        }
        Sinc { table, half }
    }
    pub fn read(&self, x: &[[f32; 2]], at: f64) -> [f32; 2] {
        let base = at.floor();
        let frac = ((at - base) * PHASES as f64).round() as usize;
        let row = &self.table[frac * self.half * 2..(frac + 1) * self.half * 2];
        let first = base as isize - (self.half as isize - 1);
        let mut out = [0f32; 2];
        for (i, w) in row.iter().enumerate() {
            let k = first + i as isize;
            if k >= 0 && (k as usize) < x.len() {
                out[0] += x[k as usize][0] * w;
                out[1] += x[k as usize][1] * w;
            }
        }
        out
    }
}

fn bessel0(x: f64) -> f64 {
    let (mut sum, mut term, q) = (1.0, 1.0, x * x / 4.0);
    for k in 1..40 {
        term *= q / (k * k) as f64;
        sum += term;
        if term < sum * 1e-12 {
            break;
        }
    }
    sum
}

/// The same numbers on every run.
pub struct Rng(pub u64);

impl Rng {
    pub fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    /// Bell-shaped, spread 1, never beyond 2.4.
    pub fn bell(&mut self) -> f64 {
        ((0..6).map(|_| self.unit()).sum::<f64>() - 3.0) * 1.4142
    }
}
