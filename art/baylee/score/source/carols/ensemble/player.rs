//! Plays one part: picks a take for every note, joins slurs, lets strings ring and stop as a
//! hand would, and follows the written dynamics while a note sounds.
use crate::bank::Take;
use crate::dsp::*;
use crate::score::*;

pub const RATE: f64 = 48000.0;
/// Every take is brought to this K-weighted level before the dynamics.
const HOUSE: f64 = -23.0;

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    /// Bow or breath: the note lasts as long as it is written.
    Held,
    /// A stopped string: rings until the finger leaves.
    Guitar,
    /// Rings on; damped when the harmony leaves it.
    Harp,
    /// Dies by itself.
    Free,
}

pub struct Hand {
    pub kind: Kind,
    /// Rumble below this goes.
    pub low_cut: f64,
    /// Seconds a note takes to end, and two slurred notes to change over.
    pub release: f64,
    pub join: f64,
    /// Dynamics below this (dB) use the soft layers.
    pub soft: f64,
    /// How much of the take's own stereo picture is kept.
    pub width: f64,
    /// (Hz, Q, dB): the colour of the microphone set right.
    pub colour: &'static [(f64, f64, f64)],
    /// Shelf above 5 kHz, dB.
    pub air: f64,
}

pub fn hand(instrument: &str) -> Hand {
    let h = |kind, low_cut, release, join, soft, width, colour, air| Hand { kind, low_cut, release, join, soft, width, colour, air };
    match instrument {
        "guitar" => h(Kind::Guitar, 70.0, 0.09, 0.0, -99.0, 0.5, &[(230.0, 0.8, -1.5), (2400.0, 0.5, 6.0)], 3.0),
        "harp" => h(Kind::Harp, 45.0, 0.35, 0.0, -99.0, 0.8, &[], 0.0),
        "glock" => h(Kind::Free, 400.0, 0.3, 0.0, -99.0, 0.5, &[], -3.0),
        "sleigh" | "triangle" | "tamb" => h(Kind::Free, 300.0, 0.3, 0.0, -99.0, 0.7, &[], -2.0),
        "violin" => h(Kind::Held, 170.0, 0.13, 0.075, -99.0, 0.35, &[], -1.5),
        "violins" => h(Kind::Held, 160.0, 0.20, 0.11, -8.0, 0.7, &[], -2.0),
        "violas" => h(Kind::Held, 110.0, 0.20, 0.11, -8.0, 1.0, &[], -1.5),
        "celli" => h(Kind::Held, 58.0, 0.20, 0.10, -8.0, 0.8, &[], -1.5),
        "bass" => h(Kind::Held, 36.0, 0.18, 0.10, -8.0, 0.3, &[], -2.0),
        "flute" | "flute.exp" | "flute.nv" => h(Kind::Held, 220.0, 0.10, 0.055, -99.0, 0.35, &[], 0.0),
        "oboe" => h(Kind::Held, 200.0, 0.09, 0.055, -4.0, 0.35, &[], 0.0),
        "clarinet" => h(Kind::Held, 130.0, 0.10, 0.055, -5.0, 0.35, &[], 0.0),
        "violin.spic" => h(Kind::Free, 170.0, 0.15, 0.0, -5.0, 0.35, &[], -1.0),
        "bass.pizz" => h(Kind::Free, 36.0, 0.2, 0.0, -6.0, 0.5, &[(72.0, 0.7, -3.5), (900.0, 0.7, 2.0)], 0.0),
        other if other.ends_with(".pizz") => h(Kind::Free, 70.0, 0.2, 0.0, -6.0, 0.8, &[], 0.0),
        other => panic!("no hand for {other}"),
    }
}

/// One note as it will be played; also what the checker looks at.
pub struct Played {
    pub start: f64,
    pub stop: f64,
    pub shift: f64,

}

fn pick(bank: &[Take], pitch: f64, layer: usize, before: Option<(usize, i32)>, now: i32, hand_soft: f64, rng: &mut Rng) -> usize {
    let cost = |i: usize| -> f64 {
        let t = &bank[i];
        let far = (t.midi - pitch).abs();
        // Reading a take slower than it was is kinder than faster.
        let up = if pitch > t.midi { 0.2 } else { 0.0 };
        let again = match before {
            Some((b, p)) if b == i => if p == now { 2.6 } else { 0.4 },
            _ => 0.0,
        };
        far + up + again + if hand_soft < -90.0 { 5.0 } else { 1.2 } * (t.layer as f64 - layer as f64).abs()
    };
    let mut order: Vec<usize> = (0..bank.len()).collect();
    order.sort_by(|a, b| cost(*a).total_cmp(&cost(*b)));
    // Two takes of the same note: take turns by chance.
    if order.len() > 1 && cost(order[1]) - cost(order[0]) < 0.15 && rng.unit() < 0.5 { order[1] } else { order[0] }
}

pub fn play(part: &Part, line: &Line, score: &Score, clock: &Clock, bank: &[Take], seed: u64) -> (Vec<[f32; 2]>, Vec<Played>) {
    let hand = hand(&part.instrument);
    let mut rng = Rng(seed);
    let mut out = vec![[0f32; 2]; ((clock.end() + 6.0) * RATE) as usize];
    let mut log = Vec::new();
    let layers = bank.iter().map(|t| t.layer).max().unwrap_or(0) + 1;
    let gain_db = part.opt("gain", 0.0);
    let lag = part.opt("lag", 0.0) / 1000.0;
    let sinc: Vec<Sinc> = [0.97, 0.9, 0.82, 0.74].iter().map(|c| Sinc::new(*c)).collect();
    let mut wander = 0.0;
    let mut before: Option<(usize, i32)> = None;
    let mut last_start = -1.0;
    let mut starts = Vec::new();
    // First where every note begins, so that a slur's two sides agree.
    for n in &line.notes {
        let t = clock.time(n.at);
        if t > last_start + 1e-6 {
            wander = 0.7 * wander + 0.0042 * rng.bell();
        }
        last_start = t;
        starts.push((t + lag + wander + n.late).max(0.0));
    }
    for (i, n) in line.notes.iter().enumerate() {
        let start = starts[i];
        let next = line.notes[i + 1..].iter().position(|m| m.at > n.at + 1e-6).map(|k| i + 1 + k);
        let written = if n.grace { start + 0.09 } else { clock.time(n.at + n.len) + lag };
        let mut dynamic = line.level(n.at) + n.accent;
        let mut beat = 0.0;
        if hand.kind == Kind::Guitar || hand.kind == Kind::Harp {
            // Beats a little stronger than what lies between them, and no two strokes alike.
            let s = score.sections.iter().rev().find(|s| s.at <= n.at + 1e-6).unwrap();
            let on = (n.at - s.at - s.pickup).rem_euclid(score.beat) < 1e-6;
            beat = if on { 0.8 } else { -0.8 } + 0.7 * rng.bell();
            dynamic += beat;
        }
        let long = written - start;
        let layer = if matches!(part.instrument.as_str(), "sleigh" | "triangle" | "tamb") {
            n.pitch as usize
        } else if layers == 1 {
            0
        } else if layers == 2 {
            (dynamic >= hand.soft || long < 0.8) as usize
        } else if dynamic < hand.soft {
            0
        } else if dynamic < -1.0 {
            1
        } else {
            2
        };
        let (index, pitch) = if matches!(part.instrument.as_str(), "sleigh" | "triangle" | "tamb") {
            let own: Vec<usize> = (0..bank.len()).filter(|k| bank[*k].layer == layer.min(layers - 1)).collect();
            let mut k = (rng.unit() * own.len() as f64) as usize % own.len();
            if own.len() > 1 && before.is_some_and(|b| b.0 == own[k]) {
                k = (k + 1) % own.len();
            }
            (own[k], bank[own[k]].midi + 0.15 * rng.bell())
        } else {
            let p = n.pitch as f64 + 0.02 * rng.bell();
            (pick(bank, p, layer, before, n.pitch, hand.soft, &mut rng), p)
        };
        before = Some((index, n.pitch));
        let take = &bank[index];
        let step = take.rate / RATE * 2f64.powf((pitch - take.midi) / 12.0);
        let ref_level = if layers > 1 && take.layer + 1 < layers { -9.0 } else { -1.0 };
        let tilt = ((dynamic - ref_level) * 0.45).clamp(-7.0, 2.5);
        let speak = take.speak as f64 / take.rate;

        let mut stop = written;
        let mut release = hand.release;
        let (mut from, mut skip, mut fade_in) = (start, 0.0, 0.004);
        match hand.kind {
            Kind::Held => {
                if n.slur_in {
                    fade_in = hand.join;
                    from = start - hand.join * 0.5;
                    skip = speak.min(2.4) + 0.05 + 0.25 * rng.unit();
                } else {
                    // The note has to have spoken a breath after the beat: start early, and what
                    // is still missing is left out of the take's slow beginning.
                    let early = (speak * 0.55).min(0.085);
                    from = start - early;
                    skip = (speak - early - 0.05).max(0.0);
                    if skip > 0.0 {
                        fade_in = (0.05 + speak * 0.10).min(0.13);
                    }
                }
                if n.slur_out {
                    let s = starts[next.unwrap()];
                    stop = s - hand.join * 0.5;
                    release = hand.join;
                } else {
                    let gap = if n.short { 0.45 * long } else if n.breath { (0.18 * long).min(0.16) } else { (0.10 * long).min(0.05) };
                    stop -= gap;
                }
            }
            Kind::Guitar if n.string > 0 => {
                let again = line.notes[i + 1..].iter().zip(&starts[i + 1..]).find(|(m, _)| m.string == n.string && m.at > n.at + 1e-6).map(|(_, t)| *t);
                let moved = line.shapes.iter().find(|(at, s)| *at > n.at + 1e-6 && s[6 - n.string as usize] != Some(n.pitch)).map(|(at, _)| clock.time(*at) + lag);
                stop = again.unwrap_or(1e9).min(moved.unwrap_or(1e9)) - 0.012;
                if n.short {
                    stop = stop.min(start + 0.5 * long);
                }
            }
            Kind::Guitar => stop = if n.short { start + 0.5 * long } else { written + 0.03 },
            Kind::Harp => {
                let clash = score
                    .sections
                    .iter()
                    .flat_map(|s| &s.chords)
                    .find(|(at, _, name)| *at > n.at + 1e-6 && !chord(name).contains(&n.pitch.rem_euclid(12)))
                    .map(|c| clock.time(c.0));
                stop = clash.unwrap_or(1e9).max(start + 0.25);
            }
            Kind::Free => stop = 1e9,
        }
        let first = take.start as f64 + skip * take.rate;
        let whole = (take.end as f64 - first) / take.rate / (step * RATE / take.rate);
        let stop = stop.max(from + fade_in + 0.02).min(from + whole - release - 0.02);
        // A long take swells and sinks: what counts is the stretch this note uses.
        let own = if hand.kind == Kind::Held {
            let a = first + 0.05 * take.rate;
            take.stretch(a, a + (stop - from).max(0.2) * step * RATE)
        } else {
            take.level
        };
        let level = HOUSE + gain_db + n.accent + beat + 0.6 * rng.bell() - own + if hand.kind == Kind::Held { 0.0 } else { line.level(n.at) };
        let g0 = gain(level);
        let table = &sinc[if step <= 1.0 { 0 } else if step < 1.09 { 1 } else if step < 1.19 { 2 } else { 3 }];
        let mut shelf = [Biquad::high_shelf(RATE, 2600.0, tilt); 2];
        let a = (from * RATE).max(0.0) as usize;
        let b = (((stop + release) * RATE) as usize).min(out.len());
        let (mut g, mut dg) = (0.0, 0.0);
        let dur = (stop + release - from).max(0.05);
        for k in a..b {
            let t = k as f64 / RATE;
            if (k - a) % 64 == 0 {
                let at = |t: f64| -> f64 {
                    let mut v = g0;
                    if hand.kind == Kind::Held {
                        v *= gain(line.level(clock.unit(t)));
                        // A long note opens and closes a little.
                        if dur > 0.9 && !n.slur_out {
                            let x = ((t - from) / dur).clamp(0.0, 1.0);
                            v *= gain(1.6 * (std::f64::consts::PI * x.powf(0.8)).sin() - 1.8 * x * x);
                        }
                    }
                    v
                };
                if k == a {
                    g = at(t);
                }
                dg = (at(t + 64.0 / RATE) - g) / 64.0;
            }
            g += dg;
            let mut e = g;
            let since = t - from;
            if since < fade_in {
                e *= (since / fade_in * std::f64::consts::FRAC_PI_2).sin();
            }
            if t > stop {
                let x = ((t - stop) / release).min(1.0);
                e *= (x * std::f64::consts::FRAC_PI_2).cos().powf(if n.slur_out { 1.0 } else { 1.6 });
            }
            let s = table.read(&take.data, first + (k - a) as f64 * step);
            let (l, r) = (shelf[0].run(s[0] as f64), shelf[1].run(s[1] as f64));
            out[k][0] += (l * e) as f32;
            out[k][1] += (r * e) as f32;
        }
        log.push(Played { start, stop: stop.min(1e6), shift: pitch - take.midi });
    }
    // The part's own colour.
    let mut chain: Vec<[Biquad; 2]> = vec![[Biquad::high_pass(RATE, hand.low_cut, 0.707); 2]];
    for (hz, q, db) in hand.colour {
        chain.push([Biquad::peak(RATE, *hz, *q, *db); 2]);
    }
    let air = hand.air + part.opt("air", 0.0);
    if air != 0.0 {
        chain.push([Biquad::high_shelf(RATE, 5000.0, air); 2]);
    }
    for s in out.iter_mut() {
        for c in 0..2 {
            let mut v = s[c] as f64;
            for f in chain.iter_mut() {
                v = f[c].run(v);
            }
            s[c] = v as f32;
        }
        let (m, d) = (0.5 * (s[0] + s[1]), 0.5 * (s[0] - s[1]) * hand.width as f32);
        *s = [m + d, m - d];
    }
    (out, log)
}
