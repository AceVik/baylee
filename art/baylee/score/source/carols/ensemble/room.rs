//! The room all play in: where each sits (level, delay between the ears, first reflections from
//! the walls of a panelled tavern hall) and one common reverberation (sixteen crossed delays).
use crate::dsp::*;
use crate::player::RATE;

/// Width, length, height of the hall in metres, and where the listener sits.
const HALL: [f64; 3] = [9.0, 12.0, 4.2];
const EAR: [f64; 3] = [4.4, 3.2, 1.5];

/// Seconds until the ring has fallen by 60 dB in the middle.
pub const LONG: f64 = 1.7;

pub struct Room {
    /// Direct sound and first reflections.
    pub near: Vec<[f32; 2]>,
    /// What feeds the reverberation.
    send: Vec<[f32; 2]>,
}

impl Room {
    pub fn new(len: usize) -> Self {
        Room { near: vec![[0.0; 2]; len], send: vec![[0.0; 2]; len] }
    }

    /// Seats a part: `pan` -1 left to 1 right, `depth` 0 at the front to 1 at the back.
    pub fn seat(&mut self, dry: &[[f32; 2]], pan: f64, depth: f64, wet: f64) {
        let angle = (pan + 1.0) * std::f64::consts::FRAC_PI_4;
        let (gl, gr) = (angle.cos() * 1.4142, angle.sin() * 1.4142);
        let lag = (pan.abs() * 0.00034 * RATE).round() as usize;
        let (dl, dr) = if pan > 0.0 { (lag, 0) } else { (0, lag) };
        let far = 2.2 + 4.5 * depth;
        let turn = pan * 0.95;
        let src = [EAR[0] + far * turn.sin(), EAR[1] + far * turn.cos(), 1.2];
        // Images of the source in walls, floor and ceiling, up to two bounces.
        let mut taps: Vec<(usize, f64, usize)> = Vec::new();
        for ix in -2i32..=2 {
            for iy in -2i32..=2 {
                for iz in -1i32..=1 {
                    let bounces = (ix.abs() + iy.abs() + iz.abs()) as i32;
                    if bounces == 0 || bounces > 2 {
                        continue;
                    }
                    let mirror = |i: i32, s: f64, size: f64| if i % 2 == 0 { i as f64 * size + s } else { (i + 1) as f64 * size - s };
                    let p = [mirror(ix, src[0], HALL[0]), mirror(iy, src[1], HALL[1]), mirror(iz, src[2], HALL[2])];
                    let v = [p[0] - EAR[0], p[1] - EAR[1], p[2] - EAR[2]];
                    let d = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
                    let flat = v[0].atan2(v[1]);
                    for ear in 0..2 {
                        let aim = if ear == 0 { -0.9 } else { 0.9 };
                        let card = 0.5 + 0.5 * (flat - aim).cos();
                        let side = if ear == 0 { 1.0 } else { -1.0 } * flat.sin() * 0.00025;
                        let delay = ((d - far) / 343.0 + side).max(0.001);
                        taps.push(((delay * RATE) as usize, far / d * 0.62f64.powi(bounces) * card * 0.75, ear));
                    }
                }
            }
        }
        let n = dry.len().min(self.near.len());
        let mut dull = [Biquad::low_pass(RATE, 4200.0, 0.6); 2];
        let mut thin = [Biquad::high_pass(RATE, 140.0, 0.6); 2];
        let mut dark = [Biquad::high_shelf(RATE, 4500.0, -3.0 * depth); 2];
        let direct = 1.0 - 0.25 * depth;
        let send = gain(-3.0 + 5.0 * depth + wet);
        for k in 0..n {
            let l = if k >= dl { dry[k - dl][0] as f64 } else { 0.0 };
            let r = if k >= dr { dry[k - dr][1] as f64 } else { 0.0 };
            let (l, r) = (dark[0].run(l) * direct, dark[1].run(r) * direct);
            self.near[k][0] += (l * gl) as f32;
            self.near[k][1] += (r * gr) as f32;
            let m = dull.iter_mut().chain(thin.iter_mut()).fold(0.5 * (dry[k][0] + dry[k][1]) as f64, |v, f| f.run(v));
            if m != 0.0 {
                for (d, g, ear) in &taps {
                    if k + d < n {
                        self.near[k + d][*ear] += (m * g) as f32;
                    }
                }
            }
            self.send[k][0] += (dry[k][0] as f64 * gl * send) as f32;
            self.send[k][1] += (dry[k][1] as f64 * gr * send) as f32;
        }
    }

    /// The reverberation of all that was sent; `long` seconds to fall by 60 dB in the middle.
    pub fn ring(&self, long: f64) -> Vec<[f32; 2]> {
        const LINES: [usize; 16] = [1423, 1621, 1783, 1997, 2179, 2357, 2557, 2749, 2953, 3163, 3389, 3607, 3833, 4057, 4273, 4513];
        let n = self.send.len();
        let mut lines: Vec<Vec<f64>> = LINES.iter().map(|l| vec![0.0; l + 32]).collect();
        let mut heads = [0usize; 16];
        // Each line loses as much as its length takes of the time; highs die sooner, lows a little later.
        let mut loss: Vec<Biquad> = Vec::new();
        let mut mids = [0.0; 16];
        for (i, l) in LINES.iter().enumerate() {
            let t = *l as f64 / RATE;
            mids[i] = gain(-60.0 * t / long);
            loss.push(Biquad::high_shelf(RATE, 3000.0, -60.0 * t / (long * 0.48) + 60.0 * t / long));
        }
        let mut pre = [Biquad::high_pass(RATE, 130.0, 0.6), Biquad::high_pass(RATE, 130.0, 0.6)];
        let mut top = [Biquad::low_pass(RATE, 7500.0, 0.6), Biquad::low_pass(RATE, 7500.0, 0.6)];
        const SPREAD: [[usize; 4]; 2] = [[229, 337, 523, 811], [241, 353, 557, 773]];
        let mut spread: Vec<Vec<Vec<f64>>> = SPREAD.iter().map(|c| c.iter().map(|l| vec![0.0; *l]).collect()).collect();
        let wait = (0.016 * RATE) as usize;
        let mut out = vec![[0f32; 2]; n];
        for k in 0..n {
            let mut x = [0.0; 2];
            if k >= wait {
                for c in 0..2 {
                    let mut v = top[c].run(pre[c].run(self.send[k - wait][c] as f64));
                    for (s, l) in spread[c].iter_mut().zip(SPREAD[c]) {
                        let at = k % l;
                        let old = s[at];
                        let w = v - 0.62 * old;
                        s[at] = w;
                        v = old + 0.62 * w;
                    }
                    x[c] = v;
                }
            }
            let mut y = [0.0; 16];
            for i in 0..16 {
                let size = lines[i].len();
                // Four of the lines breathe, so that no ringing note of the room stands out.
                let wave = if i % 4 == 1 { 5.0 * (std::f64::consts::TAU * (0.31 + 0.07 * i as f64) * k as f64 / RATE).sin() + 6.0 } else { 0.0 };
                let whole = wave.floor();
                let frac = wave - whole;
                let read = |d: usize| lines[i][(heads[i] + size - d) % size];
                let v = read(LINES[i] + whole as usize) * (1.0 - frac) + if frac > 0.0 { read(LINES[i] + whole as usize + 1) * frac } else { 0.0 };
                y[i] = loss[i].run(v) * mids[i];
            }
            let mut o = [0.0; 2];
            for i in 0..16 {
                let sign = if (i / 2) % 2 == 0 { 1.0 } else { -1.0 };
                o[i % 2] += y[i] * sign;
            }
            out[k] = [(o[0] * 0.35) as f32, (o[1] * 0.35) as f32];
            // Hadamard, in place.
            let mut m = y;
            let mut h = 1;
            while h < 16 {
                for i in (0..16).step_by(h * 2) {
                    for j in i..i + h {
                        let (a, b) = (m[j], m[j + h]);
                        m[j] = a + b;
                        m[j + h] = a - b;
                    }
                }
                h *= 2;
            }
            for i in 0..16 {
                let into = x[i % 2] * if (i / 4) % 2 == 0 { 0.5 } else { -0.5 };
                let size = lines[i].len();
                heads[i] = (heads[i] + 1) % size;
                let h = heads[i];
                lines[i][h] = m[i] * 0.25 + into;
            }
        }
        out
    }
}

/// Brings the mix to `lufs` and keeps the true peak below `ceiling` dBFS by leaning on the peaks
/// alone: 5 ms ahead, 80 ms back.
pub fn master(mix: &mut [[f32; 2]], lufs: f64, ceiling: f64) -> f64 {
    let top = gain(ceiling);
    let mut most: f64 = 0.0;
    for _ in 0..3 {
        let g = gain(lufs - loudness(mix, RATE)) as f32;
        for s in mix.iter_mut() {
            s[0] *= g;
            s[1] *= g;
        }
        let peak = true_peaks(mix);
        let ahead = (0.005 * RATE) as usize;
        let need: Vec<f64> = peak.iter().map(|p| (top / p.max(1e-9)).min(1.0)).collect();
        // The least gain asked for in the time ahead, then smoothed over the same span.
        let mut low = vec![1.0f64; need.len()];
        let mut q: std::collections::VecDeque<usize> = Default::default();
        for i in 0..need.len() + ahead {
            if i < need.len() {
                while q.back().is_some_and(|b| need[*b] >= need[i]) {
                    q.pop_back();
                }
                q.push_back(i);
            }
            if i >= ahead {
                while q.front().is_some_and(|f| *f + 2 * ahead < i) {
                    q.pop_front();
                }
                low[i - ahead] = q.front().map_or(1.0, |f| need[*f]);
            }
        }
        let back = (-1.0 / (0.08 * RATE)).exp();
        let (mut held, mut sum) = (1.0f64, ahead as f64);
        let mut ring = vec![1.0f64; ahead];
        for i in 0..mix.len() {
            held = if low[i] < held { low[i] } else { low[i] + (held - low[i]) * back };
            sum += held - ring[i % ahead];
            ring[i % ahead] = held;
            // The least gain was taken over the time to either side, so its mean over the last
            // span has come down in full when the peak arrives.
            let g = sum / ahead as f64;
            most = most.max(-db(g));
            let g = g as f32;
            mix[i][0] *= g;
            mix[i][1] *= g;
        }
    }
    most
}

/// The larger channel's peak at each sample, with three places between read by a short sinc.
pub fn true_peaks(mix: &[[f32; 2]]) -> Vec<f64> {
    let sinc: Vec<[f64; 16]> = (1..4)
        .map(|p| {
            let f = p as f64 / 4.0;
            std::array::from_fn(|i| {
                let x = i as f64 - 7.0 - f;
                let w = 0.5 + 0.5 * (std::f64::consts::PI * x / 8.5).cos();
                (std::f64::consts::PI * x).sin() / (std::f64::consts::PI * x) * w
            })
        })
        .collect();
    (0..mix.len())
        .map(|k| {
            let mut m = mix[k][0].abs().max(mix[k][1].abs()) as f64;
            if m > 0.2 && k >= 7 && k + 9 < mix.len() {
                for s in &sinc {
                    for c in 0..2 {
                        let v: f64 = s.iter().enumerate().map(|(i, w)| w * mix[k + i - 7][c] as f64).sum();
                        m = m.max(v.abs());
                    }
                }
            }
            m
        })
        .collect()
}
