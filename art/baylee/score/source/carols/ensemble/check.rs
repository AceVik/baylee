//! What can be judged without ears: the written notes (chords, voice leading, ranges, the tune
//! itself) and the sound (who is in front, clicks, colour, balance).
use crate::dsp::*;
use crate::player::{Played, RATE};
use crate::score::*;
use std::collections::BTreeMap;

const NAMES: [&str; 12] = ["c", "c#", "d", "eb", "e", "f", "f#", "g", "g#", "a", "bb", "b"];

pub fn name(p: i32) -> String {
    format!("{}{}", NAMES[p.rem_euclid(12) as usize], p.div_euclid(12) - 1)
}

fn place(score: &Score, at: f64) -> String {
    let s = score.sections.iter().rev().find(|s| s.at <= at + 1e-6).unwrap();
    let u = at - s.at - s.pickup;
    format!("{} bar {} unit {}", s.name, (u / score.bar).floor() as i32 + 1, u.rem_euclid(score.bar))
}

fn range(instrument: &str) -> (i32, i32) {
    match instrument {
        "guitar" => (40, 83),
        "violin" | "violins" => (55, 96),
        "violas" => (48, 84),
        "celli" => (36, 77),
        "bass" | "bass.pizz" => (28, 60),
        "flute" | "flute.exp" | "flute.nv" => (60, 96),
        "oboe" => (58, 89),
        "clarinet" => (50, 89),
        "harp" => (33, 98),
        "glock" => (79, 108),
        _ => (0, 127),
    }
}

/// The note a part sounds at `at`, and whether it begins there.
fn sounding(line: &Line, at: f64) -> Option<(i32, bool)> {
    let i = line.notes.partition_point(|n| n.at <= at + 1e-6);
    line.notes[..i].iter().rev().find(|n| !n.grace).filter(|n| n.at + n.len > at + 1e-6).map(|n| (n.pitch, (n.at - at).abs() < 1e-6))
}

pub fn notes(score: &Score, tune_dir: &std::path::Path) -> usize {
    let mut faults = 0;
    let mut say = |s: String| {
        println!("  ! {s}");
        faults += 1;
    };
    // Ranges.
    for p in &score.parts {
        let (lo, hi) = range(&p.instrument);
        for n in &score.lines[&p.name].notes {
            if n.len > 0.0 && !matches!(p.instrument.as_str(), "sleigh" | "tamb" | "triangle") && (n.pitch < lo || n.pitch > hi) {
                say(format!("{} plays {} at {}: outside its range", p.name, name(n.pitch), place(score, n.at)));
            }
        }
    }
    // Notes against the chord.
    let mut strange = BTreeMap::<String, usize>::new();
    for p in score.parts.iter().filter(|p| !matches!(p.instrument.as_str(), "sleigh" | "tamb" | "triangle")) {
        let l = &score.lines[&p.name].notes;
        for (i, n) in l.iter().enumerate() {
            if n.grace {
                continue;
            }
            let chords: Vec<_> = score.sections.iter().flat_map(|s| &s.chords).filter(|c| c.0 < n.at + n.len - 1e-6 && c.0 + c.1 > n.at + 1e-6).collect();
            if chords.first().is_none_or(|c| chord(&c.2).contains(&n.pitch.rem_euclid(12))) {
                continue;
            }
            *strange.entry(p.name.clone()).or_default() += 1;
            let step = |m: Option<&Note>| m.is_some_and(|m| (m.pitch - n.pitch).abs() <= 2);
            let before = l[..i].iter().rev().find(|m| m.at < n.at - 1e-6 && !m.grace);
            let after = l[i + 1..].iter().find(|m| m.at > n.at + 1e-6 && !m.grace);
            // Passing and neighbour notes go by step on both sides; a leading note into the next chord or a
            // held suspension at least leaves by step.
            let light = (n.at - score.sections.iter().rev().find(|s| s.at <= n.at + 1e-6).map_or(0.0, |s| s.at + s.pickup)).rem_euclid(score.beat) > 1e-6;
            let ok = step(before) && step(after) || step(after) && (light || before.is_some_and(|m| m.pitch == n.pitch));
            if !ok {
                say(format!("{} {} at {} is not in {} and does not move by step", p.name, name(n.pitch), place(score, n.at), chords[0].2));
            }
        }
    }
    // Voices against each other.
    let voices: Vec<&Part> = score.parts.iter().filter(|p| p.opt("voice", 0.0) > 0.0).collect();
    let mut times: Vec<f64> = voices.iter().flat_map(|p| score.lines[&p.name].notes.iter().map(|n| n.at)).collect();
    times.sort_by(f64::total_cmp);
    times.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    for (i, a) in voices.iter().enumerate() {
        for b in &voices[i + 1..] {
            if a.opt("voice", 0.0) == b.opt("voice", 0.0) {
                continue;
            }
            let mut last: Option<(i32, i32)> = None;
            let mut along: Vec<String> = Vec::new();
            for t in &times {
                let (Some((x, nx)), Some((y, ny))) = (sounding(&score.lines[&a.name], *t), sounding(&score.lines[&b.name], *t)) else {
                    last = None;
                    continue;
                };
                if let Some((px, py)) = last {
                    let (was, is) = ((px - py).rem_euclid(12), (x - y).rem_euclid(12));
                    if nx && ny && x != px && y != py && was == is && (is == 0 || is == 7) && !(x == y && px == py) && (x - px).signum() == (y - py).signum() {
                        along.push(format!("{} into {}: {}-{} / {}-{}", if is == 7 { "fifths" } else { "octaves" }, place(score, *t), name(px), name(x), name(py), name(y)));
                    }
                    let first = |p: &Part| p.opt("voice", 0.0);
                    if (first(a) < first(b)) == (x < y) && x != y && nx && !(px < py) == (first(a) < first(b)) && a.opt("gain", 0.0) > -90.0 && first(a) > 1.5 {
                        say(format!("{} and {} cross at {}: {} / {}", a.name, b.name, place(score, *t), name(x), name(y)));
                    }
                }
                last = Some((x, y));
            }
            if !along.is_empty() {
                say(format!("{} and {} go in parallel {} times: {}", a.name, b.name, along.len(), along[..along.len().min(4)].join("; ")));
            }
        }
    }
    // The lead against the tune that was checked before.
    let text = std::fs::read_to_string(tune_dir.join(&score.tune)).expect("tune file");
    let mut tune: Vec<(f64, i32)> = Vec::new();
    let (mut at, mut on) = (0.0, false);
    for line in text.lines() {
        let body = if let Some(b) = line.strip_prefix("melody:") {
            on = true;
            b
        } else if on && line.starts_with(' ') {
            line
        } else {
            on = false;
            continue;
        };
        for tok in body.split_whitespace() {
            let (n, d) = tok.split_once(':').unwrap();
            if let Some(p) = pitch(n) {
                tune.push((at, p));
            }
            at += d.parse::<f64>().unwrap();
        }
    }
    for s in score.sections.iter().filter(|s| !s.lead.is_empty()) {
        let leads: Vec<&Line> = s.lead.split('+').map(|n| score.lines.get(n).unwrap_or_else(|| panic!("no lead {n}"))).collect();
        // The interval between score and tune is whatever most notes agree on.
        let tune: Vec<(f64, i32)> = tune.iter().filter(|n| n.0 >= s.from && n.0 < s.from + s.len).map(|n| (n.0 - s.from, n.1)).collect();
        let mut votes = BTreeMap::<i32, usize>::new();
        for (t, p) in &tune {
            for l in &leads {
                if let Some((x, true)) = sounding(l, s.at + t) {
                    *votes.entry((x - p).rem_euclid(12)).or_default() += 1;
                }
            }
        }
        let Some((by, _)) = votes.iter().max_by_key(|v| *v.1) else { continue };
        let missed: Vec<String> = tune
            .iter()
            .filter(|(t, _)| *t < s.len)
            .filter(|(t, p)| !leads.iter().any(|l| l.notes.iter().any(|n| !n.grace && (n.at - s.at - t).abs() < 1e-6 && (n.pitch - p).rem_euclid(12) == *by)))
            .map(|(t, p)| format!("{} ({})", place(score, s.at + t), name(p + by)))
            .collect();
        println!("  tune in {} ({}): {} of {} notes in their place, shifted by {by}{}", s.name, s.lead, tune.len() - missed.len(), tune.len(), if missed.is_empty() { String::new() } else { format!("; not: {}", missed.join(", ")) });
    }
    println!("  notes outside the chord (all resolved unless named above): {strange:?}");
    faults
}

/// Who is in front: the lead against the rest and against each part, K-weighted, by section.
pub fn balance(score: &Score, clock: &Clock, stems: &[(String, Vec<[f32; 2]>)]) {
    let hop = 0.1;
    let power: Vec<(String, Vec<f64>)> = stems.iter().map(|(n, x)| (n.clone(), k_blocks(x, RATE, 0.4, hop))).collect();
    for s in &score.sections {
        let (a, b) = ((clock.time(s.at) / hop) as usize, (clock.time(s.at + s.len) / hop) as usize);
        let leads: Vec<&str> = s.lead.split('+').collect();
        let sum = |i: usize, lead: bool| -> f64 { power.iter().filter(|p| leads.contains(&p.0.as_str()) == lead).map(|p| p.1.get(i).copied().unwrap_or(0.0)).sum() };
        let mut over: Vec<f64> = (a..b).filter(|i| sum(*i, true) > 1e-7).map(|i| 10.0 * (sum(i, true) / sum(i, false).max(1e-9)).log10()).collect();
        over.sort_by(f64::total_cmp);
        let mean = |p: &Vec<f64>| 10.0 * (p[a.min(p.len())..b.min(p.len())].iter().sum::<f64>() / (b - a).max(1) as f64).max(1e-9).log10() - 0.691;
        let each: Vec<String> = power.iter().filter(|p| mean(&p.1) > -70.0).map(|p| format!("{} {:.0}", p.0, mean(&p.1))).collect();
        let q = |f: f64| over.get((over.len() as f64 * f) as usize).copied().unwrap_or(f64::NAN);
        println!("  {:10} {:5.1}-{:5.1} s  lead {} over all the rest: median {:+.1} dB, lowest tenth {:+.1} | {}", s.name, clock.time(s.at), clock.time(s.at + s.len), s.lead, q(0.5), q(0.1), each.join(", "));
    }
}

/// Jumps in the wave: a millisecond above 6 kHz far louder than what is around it. A plucked note
/// begins with one; anywhere else, more than 0.1 s after a note's start, it is a fault.
pub fn clicks(name: &str, x: &[[f32; 2]], starts: &[f64]) {
    let mut f = [Biquad::high_pass(RATE, 6000.0, 0.7), Biquad::high_pass(RATE, 6000.0, 0.7)];
    let hop = (RATE * 0.001) as usize;
    let e: Vec<f64> = x
        .chunks(hop)
        .map(|c| {
            let p: f64 = c
                .iter()
                .map(|s| {
                    let v = f[0].run(0.5 * (s[0] + s[1]) as f64);
                    f[1].run(v).powi(2)
                })
                .sum();
            10.0 * (p / hop as f64).max(1e-14).log10()
        })
        .collect();
    let mut found = Vec::new();
    for i in 30..e.len().saturating_sub(30) {
        if e[i] < -68.0 {
            continue;
        }
        let mut around: Vec<f64> = e[i - 25..i - 2].iter().chain(&e[i + 3..i + 26]).copied().collect();
        around.sort_by(f64::total_cmp);
        if e[i] > around[around.len() * 9 / 10] + 14.0 {
            found.push(i as f64 * 0.001);
        }
    }
    if !found.is_empty() {
        let stray: Vec<f64> = found.iter().copied().filter(|t| !starts.iter().any(|s| (-0.01..0.1).contains(&(t - s)))).collect();
        println!("  {name}: {} sharp places, {} away from a note's beginning {:?}", found.len(), stray.len(), &stray[..stray.len().min(6)]);
    }
}

/// Level in octave bands (31 Hz to 16 kHz) relative to the whole, dB.
pub fn bands(x: &[[f32; 2]], rate: f64) -> [f64; 10] {
    let n = 8192;
    let mut out = [0.0; 10];
    let mut i = 0;
    while i + n <= x.len() {
        for c in 0..2 {
            let mut re: Vec<f64> = (0..n).map(|k| x[i + k][c] as f64 * (0.5 - 0.5 * (std::f64::consts::TAU * k as f64 / n as f64).cos())).collect();
            let mut im = vec![0.0; n];
            fft(&mut re, &mut im, false);
            for k in 1..n / 2 {
                let hz = k as f64 * rate / n as f64;
                let b = (hz / 31.25 * std::f64::consts::SQRT_2).log2().floor();
                if (0.0..10.0).contains(&b) {
                    out[b as usize] += re[k] * re[k] + im[k] * im[k];
                }
            }
        }
        i += n;
    }
    let all: f64 = out.iter().sum();
    out.map(|v| 10.0 * (v / all).max(1e-9).log10())
}

pub fn picture(name: &str, x: &[[f32; 2]], rate: f64) {
    let b = bands(x, rate);
    let (mut l, mut r, mut lr) = (0.0, 0.0, 0.0);
    for s in x {
        l += (s[0] as f64).powi(2);
        r += (s[1] as f64).powi(2);
        lr += s[0] as f64 * s[1] as f64;
    }
    let mut short: Vec<f64> = k_blocks(x, rate, 3.0, 1.0).iter().map(|p| 10.0 * p.max(1e-9).log10() - 0.691).filter(|v| *v > -45.0).collect();
    short.sort_by(f64::total_cmp);
    if short.len() < 3 {
        return println!("  {name}: too quiet or too short to judge");
    }
    let range = short[short.len() * 95 / 100] - short[short.len() / 10];
    println!(
        "  {name:22} octaves 31..16k: {} | left-right {:+.1} dB, likeness {:.2} | {:.1} LUFS, range {range:.1} LU",
        b.iter().map(|v| format!("{v:4.0}")).collect::<String>(),
        10.0 * (l / r).log10(),
        lr / (l * r).sqrt(),
        loudness(x, rate)
    );
}

pub fn shifts(name: &str, log: &[Played]) {
    let far = log.iter().filter(|p| p.shift.abs() > 2.6).count();
    let most = log.iter().map(|p| p.shift.abs()).fold(0.0, f64::max);
    let short = log.iter().filter(|p| p.stop - p.start < 0.04).count();
    if far > 0 || short > 0 {
        println!("  {name}: {} notes, {far} moved more than 2.6 semitones (most {most:.1}), {short} cut under 40 ms", log.len());
    }
}

/// Every note of a one-voiced part as it came out: its pitch against the written one, its
/// loudness against the written dynamic, and when it had spoken against when it was due.
pub fn sung(part: &Part, line: &Line, clock: &Clock, x: &[[f32; 2]]) {
    let mono: Vec<f32> = x.iter().map(|s| 0.5 * (s[0] + s[1])).collect();
    let (mut cents, mut level, mut late) = (Vec::new(), Vec::new(), Vec::new());
    let notes: Vec<&Note> = line.notes.iter().filter(|n| !n.grace).collect();
    for n in &notes {
        let (a, b) = (clock.time(n.at), clock.time(n.at + n.len));
        let tag = format!("{} at {:.1} s", name(n.pitch), a);
        let i = ((a + 0.35 * (b - a)) * RATE) as usize;
        if b - a > 0.14 {
            match pitch_near(&mono[i.min(mono.len())..], RATE, n.pitch as f64, 1.4) {
                Some(p) => cents.push(((p - n.pitch as f64) * 100.0, tag.clone())),
                None => cents.push((999.0, tag.clone())),
            }
        }
        let rms = |a: f64, b: f64| {
            let s = &mono[(a * RATE) as usize..((b * RATE) as usize).min(mono.len())];
            db((s.iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / s.len().max(1) as f64).sqrt())
        };
        let body = rms(a + 0.25 * (b - a), a + 0.75 * (b - a));
        level.push((body - line.level(n.at + n.len * 0.5) - n.accent, tag.clone()));
        if !n.slur_in && b - a > 0.2 {
            let quiet = (0..30).map(|k| a - 0.12 + 0.007 * k as f64).min_by(|x, y| rms(x.max(0.0), x.max(0.0) + 0.012).total_cmp(&rms(y.max(0.0), y.max(0.0) + 0.012)));
            let mut t = quiet.unwrap().max(0.0);
            while t < b && rms(t, t + 0.012) < body - 6.0 {
                t += 0.004;
            }
            late.push(((t - a) * 1000.0, tag));
        }
    }
    let sum = |mut v: Vec<(f64, String)>, unit: &str| -> String {
        if v.is_empty() {
            return "-".into();
        }
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mid = v[v.len() / 2].0;
        let (lo, hi) = (&v[0], &v[v.len() - 1]);
        format!("{mid:+.0} {unit} ({:+.0} {} .. {:+.0} {})", lo.0, lo.1, hi.0, hi.1)
    };
    let mid = {
        let mut v: Vec<f64> = level.iter().map(|l| l.0).collect();
        v.sort_by(f64::total_cmp);
        v.get(v.len() / 2).copied().unwrap_or(0.0)
    };
    let level = level.into_iter().map(|(v, t)| (v - mid, t)).collect();
    println!("  {:9} pitch {} | loudness {} | spoken {}", part.name, sum(cents, "c"), sum(level, "dB"), sum(late, "ms"));
}

/// The room's decay in octaves, how dense its echoes are, and how even its colour is.
pub fn decay(ring: &[[f32; 2]]) {
    for hz in [125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0] {
        let mut f = [Biquad::high_pass(RATE, hz / 1.41, 0.7), Biquad::high_pass(RATE, hz / 1.41, 0.7), Biquad::low_pass(RATE, hz * 1.41, 0.7), Biquad::low_pass(RATE, hz * 1.41, 0.7)];
        let mut back: Vec<f64> = ring.iter().map(|s| f.iter_mut().fold(s[0] as f64, |v, q| q.run(v)).powi(2)).collect();
        for i in (0..back.len() - 1).rev() {
            back[i] += back[i + 1];
        }
        let at = |d: f64| back.iter().position(|v| 10.0 * (v / back[0]).log10() < d).unwrap_or(back.len()) as f64 / RATE;
        println!("  {hz:5} Hz: 60 dB in {:.2} s (from the fall between 5 and 35 dB)", (at(-35.0) - at(-5.0)) * 2.0);
    }
    // Echo density: the share of samples outside one standard deviation, 1.0 for dense noise.
    for ms in [30, 60, 100, 200, 400] {
        let a = 4800 + ms * 48;
        let w = &ring[a..a + 960];
        let sd = (w.iter().map(|s| (s[0] as f64).powi(2)).sum::<f64>() / 960.0).sqrt();
        let out = w.iter().filter(|s| (s[0] as f64).abs() > sd).count() as f64 / 960.0 / 0.3173;
        println!("  echo density after {ms} ms: {out:.2}");
    }
    // Peaks in the late colour, in steps of about 3 Hz: a metallic room has single lines far above the rest.
    let n = 16384;
    let mut re: Vec<f64> = (0..n).map(|k| ring[4800 + 14400 + k][0] as f64 * (0.5 - 0.5 * (std::f64::consts::TAU * k as f64 / n as f64).cos())).collect();
    let mut im = vec![0.0; n];
    fft(&mut re, &mut im, false);
    let p: Vec<f64> = (0..n / 2).map(|k| 10.0 * (re[k] * re[k] + im[k] * im[k]).max(1e-20).log10()).collect();
    let mut worst = (0.0, 0.0);
    for k in 60..2000 {
        let mean = 10.0 * (p[k - 40..k + 40].iter().map(|v| 10f64.powf(v / 10.0)).sum::<f64>() / 80.0).log10();
        if p[k] - mean > worst.0 {
            worst = (p[k] - mean, k as f64 * RATE / n as f64);
        }
    }
    println!("  highest line 0.3 s later: {:.1} dB over its surroundings at {:.0} Hz (noise itself reaches about 9)", worst.0, worst.1);
}
