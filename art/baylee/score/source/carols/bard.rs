//! The bard: plays a tune from its notes as a fingerstyle arrangement for one classical guitar.
//!
//!   bard <tune file> <out.wav> <out.notes> [full]
//!
//! A tune file gives the melody and the chords under it. The arrangement is made here: the
//! melody on the two top strings, a bass on the low strings and broken chords between, all
//! found note by note so that a left hand can hold it: open strings where the chord has them,
//! fretted notes only within reach of where the melody holds the hand, one note a string. Verses differ: the first is sparse (bass on the bar, broken chords only where the
//! melody rests), the second is full (alternating bass, running broken chords), a short tune
//! gets a quiet third like the first. The sound is a plucked-string model of our own (a delay
//! line with a loop filter per note, a small body and a room), until a sample bank is given.
use std::f32::consts::TAU;

const RATE: f32 = 48000.0;
/// Open strings, low to high: E2 A2 D3 G3 B3 E4.
const OPEN: [i32; 6] = [40, 45, 50, 55, 59, 64];

struct Rng(u64);
impl Rng {
    fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
    fn noise(&mut self) -> f32 {
        self.unit() * 2.0 - 1.0
    }
}

struct Tune {
    title: String,
    units_per_minute: f32,
    bar: u32,
    beat: u32,
    pulse: u32,
    pickup: u32,
    /// (MIDI note or rest, units)
    melody: Vec<(Option<i32>, u32)>,
    chords: Vec<(String, u32)>,
}

fn pitch(name: &str) -> Option<i32> {
    let b = name.as_bytes();
    if b[0] == b'r' {
        return None;
    }
    let mut pc = match b[0] {
        b'c' => 0,
        b'd' => 2,
        b'e' => 4,
        b'f' => 5,
        b'g' => 7,
        b'a' => 9,
        _ => 11,
    };
    let mut i = 1;
    if b[i] == b'#' {
        pc += 1;
        i += 1;
    } else if b[i] == b'b' {
        pc -= 1;
        i += 1;
    }
    Some(pc + 12 * ((b[i] - b'0') as i32 + 1))
}

fn read(path: &str) -> Tune {
    let text = std::fs::read_to_string(path).expect("tune file");
    let field = |key: &str| -> String {
        let mut out = String::new();
        let mut on = false;
        for line in text.lines() {
            if let Some(rest) = line.strip_prefix(&format!("{key}:")) {
                on = true;
                out.push_str(rest.trim());
            } else if on && line.starts_with(' ') {
                out.push(' ');
                out.push_str(line.trim());
            } else {
                on = false;
            }
        }
        out
    };
    let num = |key: &str| -> f32 { field(key).parse().unwrap_or_else(|_| panic!("{key} missing in {path}")) };
    let shift = field("transpose").parse::<i32>().unwrap_or(0);
    let melody = field("melody")
        .split_whitespace()
        .map(|tok| {
            let (name, dur) = tok.split_once(':').unwrap();
            (pitch(name).map(|p| p + shift), dur.parse().unwrap())
        })
        .collect::<Vec<_>>();
    let chords = field("chords")
        .split_whitespace()
        .map(|tok| {
            let (name, dur) = tok.split_once(':').unwrap();
            chord(name);
            (name.to_string(), dur.parse().unwrap())
        })
        .collect::<Vec<(String, u32)>>();
    let (m, c): (u32, u32) = (melody.iter().map(|n| n.1).sum(), chords.iter().map(|n| n.1).sum());
    assert_eq!(m, c, "melody and chords of {path} differ in length");
    Tune {
        title: field("title"),
        units_per_minute: num("units_per_minute"),
        bar: num("bar") as u32,
        beat: num("beat") as u32,
        pulse: num("pulse") as u32,
        pickup: num("pickup") as u32,
        melody,
        chords,
    }
}

#[derive(Clone)]
struct Note {
    /// Start and length in units from the piece's start.
    at: f32,
    len: f32,
    midi: i32,
    string: usize,
    fret: i32,
    voice: &'static str,
    vel: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Verse {
    Sparse,
    Full,
    Quiet,
}

/// One verse of the arrangement, starting at `t0` units.
fn verse(tune: &Tune, kind: Verse, t0: u32, last: bool) -> Vec<Note> {
    let total: u32 = tune.melody.iter().map(|n| n.1).sum();
    let level = match kind {
        Verse::Sparse => 0.88,
        Verse::Full => 1.0,
        Verse::Quiet => 0.68,
    };
    let mut out = Vec::new();
    // The melody, on the two top strings.
    let mut starts = vec![None::<i32>; total as usize];
    let mut sounding = vec![None::<i32>; total as usize];
    let mut t = 0u32;
    let mut final_at = 0u32;
    for (p, d) in &tune.melody {
        if let Some(p) = p {
            let (string, fret) = place(*p);
            assert!((0..=10).contains(&fret), "melody note {p} lies off the neck's lower ten frets");
            let phase = (t + tune.bar - tune.pickup % tune.bar) % tune.bar;
            let accent = if phase == 0 { 0.08 } else if phase % tune.beat == 0 { 0.03 } else { 0.0 };
            out.push(Note { at: (t0 + t) as f32, len: *d as f32, midi: *p, string, fret, voice: "melody", vel: (0.74 + accent) * level });
            starts[t as usize] = Some(*p);
            for u in t..t + d {
                sounding[u as usize] = Some(*p);
            }
            final_at = t;
        }
        t += d;
    }
    // The chords, unit by unit.
    let mut chord_at = Vec::with_capacity(total as usize);
    let mut chord_end = Vec::with_capacity(total as usize);
    let mut c0 = 0u32;
    for (i, (_, d)) in tune.chords.iter().enumerate() {
        for _ in 0..*d {
            chord_at.push(i);
            chord_end.push(c0 + d);
        }
        c0 += d;
    }
    let mut turn = 0usize;
    let mut beats = 0u32;
    // The bass now sounding: (string, fret).
    let mut bass = (9usize, 0i32);
    for t in (0..total).step_by(tune.pulse as usize) {
        if t < tune.pickup {
            continue;
        }
        let phase = (t - tune.pickup) % tune.bar;
        let (is_bar, is_beat) = (phase == 0, phase % tune.beat == 0);
        if is_bar {
            beats = 0;
        } else if is_beat {
            beats += 1;
        }
        let ci = chord_at[t as usize];
        let chord_start = t == 0 || chord_at[t as usize - 1] != ci;
        let tones = chord(&tune.chords[ci].0);
        // The melody note over this moment: its pitch, string and fret.
        let (mp, ms, mf) = match sounding[t as usize] {
            Some(p) => {
                let (s, f) = place(p);
                (p, s, f)
            }
            None => (127, 6, 0),
        };
        let ring = ((chord_end[t as usize] - t) as f32).min(tune.bar as f32 * 1.5);
        let ending = last && t >= final_at;
        if ending && t > final_at {
            continue;
        }
        // A bass note of the chord on the three low strings: an open string if there is one,
        // else a fretted note the hand can reach from where the melody holds it.
        let find_bass = |wanted: &[i32]| -> Option<(usize, i32)> {
            for pc in wanted {
                let mut best: Option<(usize, i32)> = None;
                for s in 0..3usize.min(ms) {
                    for f in 0..=4 {
                        let p = OPEN[s] + f;
                        let reach = f == 0 || mf == 0 || (f - mf).abs() <= 3;
                        if p.rem_euclid(12) == *pc && p <= mp - 5 && reach {
                            let better = match best {
                                None => true,
                                Some((bs, bf)) => (f > 0, p) < (bf > 0, OPEN[bs] + bf),
                            };
                            if better {
                                best = Some((s, f));
                            }
                        }
                    }
                }
                if best.is_some() {
                    return best;
                }
            }
            None
        };
        // A chord note on an inner string, under the melody: open, or within the hand.
        let find_inner = |s: usize, bass: (usize, i32)| -> Option<i32> {
            if s >= ms || s <= bass.0 || bass.0 > 5 {
                return None;
            }
            let held: Vec<i32> = [mf, bass.1].into_iter().filter(|f| *f > 0).collect();
            (0..=10).find(|f| {
                let p = OPEN[s] + f;
                let reach = *f == 0 || if held.is_empty() { *f <= 3 } else { held.iter().all(|h| (f - h).abs() <= 3) };
                tones.contains(&p.rem_euclid(12)) && p < mp - 1 && reach
            })
        };
        let mut play = |string: usize, fret: i32, voice: &'static str, vel: f32, delay: f32| {
            out.push(Note { at: (t0 + t) as f32 + delay, len: ring, midi: OPEN[string] + fret, string, fret, voice, vel: vel * level });
        };
        if ending {
            // The last chord, rolled softly from the bass up to under the melody.
            if let Some(b) = find_bass(&[tones[0]]) {
                play(b.0, b.1, "bass", 0.44, 0.0);
                let mut k = 0.22;
                for s in b.0 + 1..ms.min(6) {
                    if let Some(f) = find_inner(s, b) {
                        play(s, f, "chord", 0.38, k);
                        k += 0.22;
                    }
                }
            }
            continue;
        }
        if is_bar || chord_start {
            if let Some(b) = find_bass(&[tones[0], tones[2], tones[1]]) {
                bass = b;
                play(b.0, b.1, "bass", 0.60, 0.0);
            }
        } else if kind == Verse::Full && is_beat {
            let wanted = if beats % 2 == 1 { [tones[2], tones[0], tones[1]] } else { [tones[0], tones[2], tones[1]] };
            if let Some(b) = find_bass(&wanted) {
                bass = b;
                play(b.0, b.1, "bass", 0.50, 0.0);
            }
        } else if kind == Verse::Full || starts[t as usize].is_none() {
            // A broken chord: the inner strings in turn, never the melody's string or above.
            let order: [usize; 4] = if kind == Verse::Full { [3, 4, 2, 4] } else { [3, 2, 4, 3] };
            for step in 0..4 {
                let s = order[(turn + step) % 4];
                if let Some(f) = find_inner(s, bass) {
                    play(s, f, "chord", if kind == Verse::Full { 0.40 } else { 0.34 }, 0.0);
                    turn += step + 1;
                    break;
                }
            }
        }
    }
    out
}

/// Where a melody note lies: on the highest string that holds it.
fn place(p: i32) -> (usize, i32) {
    let s = if p >= OPEN[5] { 5 } else if p >= OPEN[4] { 4 } else { 3 };
    (s, p - OPEN[s])
}

/// The notes of a chord as pitch classes: root, third, fifth and, for a seventh chord, the seventh.
fn chord(name: &str) -> Vec<i32> {
    let b = name.as_bytes();
    let mut root = match b[0] {
        b'C' => 0,
        b'D' => 2,
        b'E' => 4,
        b'F' => 5,
        b'G' => 7,
        b'A' => 9,
        b'B' => 11,
        _ => panic!("no such chord"),
    };
    let mut rest = &name[1..];
    if let Some(r) = rest.strip_prefix('#') {
        root += 1;
        rest = r;
    }
    let minor = rest.starts_with('m');
    let mut tones = vec![root % 12, (root + if minor { 3 } else { 4 }) % 12, (root + 7) % 12];
    if rest.ends_with('7') {
        tones.push((root + 10) % 12);
    }
    tones
}

/// The left hand: it holds at most four fretted notes within four frets. A note that the hand
/// must leave to reach a new one stops there.
fn within_the_hand(notes: &mut Vec<Note>) {
    for i in 0..notes.len() {
        if notes[i].fret == 0 {
            continue;
        }
        let (at, fret) = (notes[i].at, notes[i].fret);
        let mut held: Vec<usize> = (0..i).filter(|j| notes[*j].fret > 0 && notes[*j].at + notes[*j].len > at).collect();
        for j in held.clone() {
            if (notes[j].fret - fret).abs() > 4 {
                notes[j].len = at - notes[j].at;
                held.retain(|k| *k != j);
            }
        }
        // More than three others held: the oldest accompaniment note is let go.
        while held.len() > 3 {
            let j = *held.iter().find(|j| notes[**j].voice != "melody").unwrap_or(&held[0]);
            notes[j].len = at - notes[j].at;
            held.retain(|k| *k != j);
        }
    }
    notes.retain(|n| n.len > 0.01);
}

/// A string sounds one note: each note ends where the next on its string begins.
fn one_note_a_string(notes: &mut Vec<Note>) {
    notes.sort_by(|a, b| a.at.partial_cmp(&b.at).unwrap());
    for i in 0..notes.len() {
        if let Some(next) = notes[i + 1..].iter().find(|n| n.string == notes[i].string) {
            notes[i].len = notes[i].len.min(next.at - notes[i].at);
        }
    }
}

/// The widest reach of the left hand: frets between the lowest and highest fretted notes that
/// sound together. Also the most strings sounding at once.
fn reach(notes: &[Note]) -> (i32, usize) {
    let (mut span, mut most) = (0, 0);
    for n in notes {
        let together: Vec<&Note> = notes.iter().filter(|o| o.at <= n.at && o.at + o.len > n.at).collect();
        most = most.max(together.len());
        let fretted: Vec<i32> = together.iter().filter(|o| o.fret > 0).map(|o| o.fret).collect();
        if let (Some(lo), Some(hi)) = (fretted.iter().min(), fretted.iter().max()) {
            span = span.max(hi - lo);
        }
    }
    (span, most)
}

/// One plucked note: a delay line as long as the string's period, fed back through a filter
/// that takes the highs first, started with a burst shaped by where and how hard it is plucked.
fn pluck(freq: f32, seconds: f32, vel: f32, string: usize, rng: &mut Rng) -> Vec<f32> {
    let hold = (seconds * RATE) as usize;
    let n = hold + (0.06 * RATE) as usize;
    let period = RATE / freq - 0.5;
    let len = period.floor() as usize;
    let frac = period - len as f32;
    let (len, frac) = if frac < 0.1 { (len - 1, frac + 1.0) } else { (len, frac) };
    let tune = (1.0 - frac) / (1.0 + frac);
    // The burst: noise, darker for a soft touch and for the wound strings.
    let bright = (if string < 3 { 0.16 } else { 0.24 }) + 0.30 * vel;
    let mut line: Vec<f32> = Vec::with_capacity(len);
    let mut y = 0.0;
    for _ in 0..len {
        y += bright * (rng.noise() - y);
        line.push(y);
    }
    // Plucked a seventh of the way along the string: that harmonic is missing.
    let at = (len as f32 * 0.15) as usize + 1;
    let shaped: Vec<f32> = (0..len).map(|i| line[i] - 0.85 * line[(i + len - at) % len]).collect();
    let mean = shaped.iter().sum::<f32>() / len as f32;
    let peak = shaped.iter().fold(1e-6f32, |m, v| m.max((v - mean).abs()));
    let mut line: Vec<f32> = shaped.iter().map(|v| (v - mean) / peak * vel).collect();
    // How long it rings: the basses long, the trebles shorter, as nylon does.
    let t60 = [5.5, 5.0, 4.5, 3.4, 2.8, 2.4][string];
    let keep = 10f32.powf(-3.0 / (freq * t60));
    let mut out = Vec::with_capacity(n);
    let (mut prev, mut ap_x, mut ap_y) = (0.0f32, 0.0f32, 0.0f32);
    let mut i = 0;
    for k in 0..n {
        let x = line[i];
        let fade = if k > hold { 1.0 - (k - hold) as f32 / (n - hold) as f32 } else { 1.0 };
        out.push(x * fade);
        let low = keep * 0.5 * (x + prev);
        prev = x;
        let y = tune * low + ap_x - tune * ap_y;
        ap_x = low;
        ap_y = y;
        // A damped string loses its sound quickly.
        line[i] = if k > hold { y * 0.985 } else { y };
        i = (i + 1) % len;
    }
    // The finger's touch: a short soft tick.
    for k in 0..((0.004 * RATE) as usize).min(n) {
        out[k] += rng.noise() * 0.05 * vel * (1.0 - k as f32 / (0.004 * RATE));
    }
    out
}

/// A wooden flute, as far as arithmetic goes: a tone with two soft overtones, a slow vibrato that
/// comes in after the start, and a little breath.
fn flute(freq: f32, seconds: f32, vel: f32, rng: &mut Rng) -> Vec<f32> {
    let n = ((seconds + 0.09) * RATE) as usize;
    let (mut phase, mut breath) = (0.0f32, 0.0f32);
    (0..n)
        .map(|k| {
            let t = k as f32 / RATE;
            let vib = 1.0 + 0.004 * ((t - 0.18).max(0.0) * 3.0).min(1.0) * (TAU * 5.2 * t).sin();
            phase += TAU * freq * vib / RATE;
            breath += 0.25 * (rng.noise() - breath);
            let env = (t / 0.07).min(1.0) * ((seconds + 0.09 - t) / 0.09).clamp(0.0, 1.0);
            env * vel * (phase.sin() + 0.22 * (2.0 * phase).sin() + 0.06 * (3.0 * phase).sin() + 0.05 * breath)
        })
        .collect()
}

/// A resonance of the body: a band around `hz`.
fn band(x: &[f32], hz: f32, q: f32) -> Vec<f32> {
    let w = TAU * hz / RATE;
    let alpha = w.sin() / (2.0 * q);
    let (b0, a1, a2, a0) = (alpha, -2.0 * w.cos(), 1.0 - alpha, 1.0 + alpha);
    let (mut x1, mut x2, mut y1, mut y2) = (0.0, 0.0, 0.0, 0.0);
    x.iter()
        .map(|v| {
            let y = (b0 * v - b0 * x2 - a1 * y1 - a2 * y2) / a0;
            x2 = x1;
            x1 = *v;
            y2 = y1;
            y1 = y;
            y
        })
        .collect()
}

/// The room: four echoes that feed themselves and lose their highs, then two that smear.
fn room(x: &[f32], spread: f32) -> Vec<f32> {
    let mut out = vec![0.0f32; x.len()];
    for ms in [29.7f32, 37.1, 41.1, 43.7] {
        let d = ((ms + spread) * RATE / 1000.0) as usize;
        let g = 10f32.powf(-3.0 * (d as f32 / RATE) / 1.3);
        let mut buf = vec![0.0f32; d];
        let (mut i, mut low) = (0, 0.0f32);
        for (k, v) in x.iter().enumerate() {
            let y = buf[i];
            low += 0.45 * (y - low);
            buf[i] = v + low * g;
            out[k] += y * 0.25;
            i = (i + 1) % d;
        }
    }
    for ms in [5.0f32, 1.7] {
        let d = ((ms + spread * 0.1) * RATE / 1000.0) as usize;
        let mut buf = vec![0.0f32; d];
        let mut i = 0;
        for v in out.iter_mut() {
            let b = buf[i];
            let y = -0.7 * *v + b;
            buf[i] = *v + 0.7 * y;
            *v = y;
            i = (i + 1) % d;
        }
    }
    out
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let tune = read(&args[1]);
    let total: u32 = tune.melody.iter().map(|n| n.1).sum();
    let unit = 60.0 / tune.units_per_minute;
    // Two different verses; a short tune ends with a quiet third.
    let mut kinds = vec![Verse::Sparse, Verse::Full];
    if 2.0 * total as f32 * unit < 85.0 {
        kinds.push(Verse::Quiet);
    }
    let mut notes = Vec::new();
    for (i, kind) in kinds.iter().enumerate() {
        notes.extend(verse(&tune, *kind, i as u32 * total, i + 1 == kinds.len()));
    }
    one_note_a_string(&mut notes);
    within_the_hand(&mut notes);
    let (span, most) = reach(&notes);
    let top_fret = notes.iter().map(|n| n.fret).max().unwrap();
    assert!(span <= 4 && most <= 6, "not playable: reach {span} frets, {most} strings");

    // Time: the last two bars slow down; every note is a little early or late, as a hand is,
    // and the thumb comes a breath before the finger.
    let end = (kinds.len() as u32 * total) as f32;
    let slow_from = end - 2.0 * tune.bar as f32;
    let seconds = |u: f32| -> f32 {
        if u <= slow_from {
            u * unit
        } else {
            let x = u - slow_from;
            slow_from * unit + unit * (x + 0.5 * x * x / (2.0 * (end - slow_from)))
        }
    };
    let mut rng = Rng(0x5eed_0001 + total as u64);
    let length = seconds(end) + 6.0;
    let mut dry = [vec![0.0f32; (length * RATE) as usize], vec![0.0f32; (length * RATE) as usize]];
    let mut list = format!(
        "# {}\n# arrangement for one classical guitar, made by tools/bard from the tune file\n# verses: {}; widest reach {} frets, highest fret {}, most strings at once {}\n# start_s  length_s  midi  string(6=low E)  fret  voice  strength\n",
        tune.title,
        kinds.len(),
        span,
        top_fret,
        most
    );
    for n in &notes {
        let swell = 1.0 + 0.07 * (n.at / (tune.bar as f32 * 4.0) * TAU).sin();
        let human = (rng.unit() + rng.unit() - 1.0) * 0.007 - if n.voice == "bass" { 0.012 } else { 0.0 };
        let start = (seconds(n.at) + 0.05 + human).max(0.0);
        let len = (seconds(n.at + n.len) - seconds(n.at)).max(0.08);
        let vel = (n.vel * swell * (0.94 + 0.12 * rng.unit())).min(1.0);
        let freq = 440.0 * 2f32.powf((n.midi - 69) as f32 / 12.0);
        let ring = len.min([5.5, 5.0, 4.5, 3.4, 2.8, 2.4][n.string] * 1.2);
        let sound = pluck(freq, ring, vel, n.string, &mut rng);
        let pan = (n.string as f32 - 2.5) * 0.07;
        let at = (start * RATE) as usize;
        for (k, v) in sound.iter().enumerate() {
            if at + k < dry[0].len() {
                dry[0][at + k] += v * (0.5 - pan);
                dry[1][at + k] += v * (0.5 + pan);
            }
        }
        list.push_str(&format!("{start:8.3}  {len:6.3}  {:3}  {}  {}  {:6}  {vel:.2}\n", n.midi, 6 - n.string, n.fret, n.voice));
    }
    // The fuller setting: from the second verse on a flute sings the tune an octave above the
    // guitar, and a plucked bass goes an octave under each of the guitar's bass notes.
    let full = args.get(4).map(String::as_str) == Some("full");
    let mut others = [vec![0.0f32; dry[0].len()], vec![0.0f32; dry[0].len()]];
    if full {
        for n in notes.iter().filter(|n| n.at >= total as f32) {
            let start = seconds(n.at) + 0.05;
            let len = (seconds(n.at + n.len) - seconds(n.at)).max(0.1);
            let (sound, pan) = match n.voice {
                "melody" => (flute(880.0 * 2f32.powf((n.midi - 69) as f32 / 12.0), len * 0.96, 0.16 * n.vel, &mut rng), 0.12),
                "bass" => (pluck(220.0 * 2f32.powf((n.midi - 69) as f32 / 12.0), len.min(1.6), 0.75 * n.vel, 0, &mut rng), -0.05),
                _ => continue,
            };
            list.push_str(&format!("{start:8.3}  {len:6.3}  {:3}  -  -  {:6}  {:.2}\n", if n.voice == "melody" { n.midi + 12 } else { n.midi - 12 }, if n.voice == "melody" { "flute" } else { "double bass" }, n.vel));
            let at = (start * RATE) as usize;
            for (k, v) in sound.iter().enumerate() {
                if at + k < others[0].len() {
                    others[0][at + k] += v * (0.5 - pan);
                    others[1][at + k] += v * (0.5 + pan);
                }
            }
        }
    }
    if full {
        list = list.replacen("arrangement for one classical guitar", "arrangement for classical guitar, with a flute and a double bass from the second verse on (reach, frets and strings are the guitar's)", 1);
    }
    std::fs::write(&args[3], list).unwrap();

    // Body and room.
    let mut wet = Vec::new();
    for (c, ch) in dry.iter().enumerate() {
        let (air, top) = (band(ch, 105.0, 3.0), band(ch, 210.0, 2.5));
        let mut body: Vec<f32> = (0..ch.len()).map(|i| ch[i] + 1.1 * air[i] + 0.7 * top[i]).collect();
        let mut low = 0.0f32;
        for v in body.iter_mut() {
            low += 0.55 * (*v - low);
            *v = low;
        }
        let r = room(&body, c as f32 * 1.9);
        let o = &others[c];
        let ro = room(o, c as f32 * 1.9 + 0.7);
        wet.push((0..body.len()).map(|i| body[i] + 0.16 * r[i] + o[i] + 0.22 * ro[i]).collect::<Vec<f32>>());
    }
    let peak = wet.iter().flatten().fold(1e-6f32, |m, v| m.max(v.abs()));
    let k = 10f32.powf(-3.0 / 20.0) / peak;
    let n = wet[0].len();
    let mut bytes = Vec::with_capacity(44 + n * 4);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + n as u32 * 4).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&2u16.to_le_bytes());
    bytes.extend_from_slice(&48000u32.to_le_bytes());
    bytes.extend_from_slice(&192000u32.to_le_bytes());
    bytes.extend_from_slice(&4u16.to_le_bytes());
    bytes.extend_from_slice(&16u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&(n as u32 * 4).to_le_bytes());
    for i in 0..n {
        for ch in &wet {
            bytes.extend_from_slice(&((ch[i] * k * 32767.0) as i16).to_le_bytes());
        }
    }
    std::fs::write(&args[2], bytes).unwrap();
    println!("{}: {} verses, {} notes, {:.1} s; reach {span} frets, highest fret {top_fret}, at most {most} strings", tune.title, kinds.len(), notes.len(), length);
}
