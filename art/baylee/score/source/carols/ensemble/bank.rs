//! The recorded instruments: which files belong to one, what each file holds (true pitch, where
//! it speaks, how loud it is), read from the two CC0 collections outside the repository.
use crate::dsp::*;
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct Take {
    pub file: String,
    pub rate: f64,
    pub data: Vec<[f32; 2]>,
    /// What it really sounds, MIDI with cents.
    pub midi: f64,
    /// Velocity layer: 0 the softest.
    pub layer: usize,
    /// First sample of the sound, after the silence before it.
    pub start: usize,
    /// Samples from `start` until it has fully spoken.
    pub speak: usize,
    /// Last sample above the floor.
    pub end: usize,
    /// K-weighted level of its body, dB.
    pub level: f64,
    /// K-weighted power, one value every hundredth of a second.
    pub power: Vec<f32>,
    /// Level of what is recorded before the sound or at its end, dB.
    pub floor: f64,
}

pub struct Source {
    pub name: &'static str,
    pub dir: &'static str,
    /// File name must hold this.
    pub with: &'static str,
    /// Words in the file name for the layers, softest first.
    pub layers: &'static [&'static str],
    /// Octaves to add to the names to get true pitch (checked by ear of the program: `survey`).
    pub octave: i32,
    pub plucked: bool,
}

const fn source(name: &'static str, dir: &'static str, with: &'static str, layers: &'static [&'static str], octave: i32, plucked: bool) -> Source {
    Source { name, dir, with, layers, octave, plucked }
}

/// In place of an octave: strokes without a pitch.
const STROKE: i32 = 99;

pub const SOURCES: &[Source] = &[
    source("guitar", "guitar/samples", "", &[""], 0, true),
    source("violin", "vsco2/Strings/Solo Violin/Arco Vib", "", &["_p", "_f"], 0, false),
    source("violin.spic", "vsco2/Strings/Solo Violin/spic", "", &["_v1", "_v2", "_v3"], 1, true),
    source("violins", "vsco2/Strings/Violin Section/susVib", "", &["_v1", "_v2"], 1, false),
    source("violins.pizz", "vsco2/Strings/Violin Section/Pizz", "", &["_v1", "_v2"], 1, true),
    source("violas", "vsco2/Strings/Viola Section/susvib", "", &["_v1", "_v2"], 1, false),
    source("violas.pizz", "vsco2/Strings/Viola Section/pizz", "", &["_v1", "_v2"], 1, true),
    source("celli", "vsco2/Strings/Cello Section/susvib", "", &["_v1", "_v3"], 1, false),
    source("celli.pizz", "vsco2/Strings/Cello Section/pizzT", "", &["_v1", "_v2"], 1, true),
    source("bass", "vsco2/Strings/Solo Contrabass/SusVib", "", &["_v1", "_v3"], 1, false),
    source("bass.pizz", "vsco2/Strings/Solo Contrabass/Pizz", "", &["_v1", "_v2", "_v3"], 1, true),
    source("flute", "vsco2/Woodwinds/Flute/susvib", "", &["_v1"], 1, false),
    source("flute.exp", "vsco2/Woodwinds/Flute/expvib", "", &["_v1"], 1, false),
    source("flute.nv", "vsco2/Woodwinds/Flute/susNV", "", &["_v1", "_v2", "_v3"], 1, false),
    source("oboe", "vsco2/Woodwinds/Oboe/Vib", "", &["_v1", "_v3"], 1, false),
    source("clarinet", "vsco2/Woodwinds/Clarinet/susLong", "", &["_v1", "_v2", "_v3"], 1, false),
    source("harp", "vsco2/Strings/Harp", "", &[""], 0, true),
    source("glock", "vsco2/Percussion/Glock", "", &[""], 1, true),
    source("sleigh", "vsco2/Miscellania Raw/Misc 2", "sleighbell1_hit", &["hit_", "loud"], STROKE, true),
    source("tamb", "vsco2/Percussion", "Tamb1-Hit", &["_v1", "_v2"], STROKE, true),
    source("triangle", "vsco2/Percussion", "Triangle3-Hit_", &["_v1", "_v2"], STROKE, true),
];

pub fn decode(path: &Path) -> (f64, Vec<[f32; 2]>) {
    let probe = Command::new("ffprobe")
        .args(["-v", "error", "-show_entries", "stream=sample_rate", "-of", "csv=p=0"])
        .arg(path)
        .output()
        .expect("ffprobe");
    let rate: f64 = String::from_utf8_lossy(&probe.stdout).trim().trim_end_matches(',').parse().unwrap_or_else(|_| panic!("no rate: {path:?}"));
    let out = Command::new("ffmpeg").args(["-v", "error", "-i"]).arg(path).args(["-f", "f32le", "-ac", "2", "-"]).output().expect("ffmpeg");
    let data = out.stdout.chunks_exact(8).map(|b| [f32::from_le_bytes([b[0], b[1], b[2], b[3]]), f32::from_le_bytes([b[4], b[5], b[6], b[7]])]).collect();
    (rate, data)
}

/// The note in a file name: a word that is a letter, perhaps a sharp, and an octave.
pub fn name_midi(stem: &str) -> Option<i32> {
    stem.split(['_', '-', ' ']).rev().find_map(|w| {
        let b = w.as_bytes();
        if b.len() < 2 || b.len() > 3 || !b[b.len() - 1].is_ascii_digit() {
            return None;
        }
        let pc = match b[0] {
            b'C' => 0,
            b'D' => 2,
            b'E' => 4,
            b'F' => 5,
            b'G' => 7,
            b'A' => 9,
            b'B' => 11,
            _ => return None,
        };
        if b.len() == 3 && b[1] != b'#' {
            return None;
        }
        Some(pc + (b.len() == 3) as i32 + 12 * ((b[b.len() - 1] - b'0') as i32 + 1))
    })
}

/// RMS in short windows, dB, one value every `hop` samples.
pub fn contour(x: &[[f32; 2]], hop: usize) -> Vec<f64> {
    x.chunks(hop).map(|c| db((c.iter().map(|s| (s[0] as f64).powi(2) + (s[1] as f64).powi(2)).sum::<f64>() / (2 * c.len()) as f64).sqrt())).collect()
}

pub fn read_take(path: &Path, src: &Source) -> Option<(Take, i32)> {
    let stem = path.file_stem()?.to_str()?.to_string();
    let stroke = src.octave == STROKE;
    let named = if stroke { 60 } else { name_midi(&stem)? + 12 * src.octave };
    let layer = src.layers.iter().rposition(|l| stem.contains(l))?;
    let (rate, data) = decode(path);
    let hop = (rate * 0.005) as usize;
    let c = contour(&data, hop);
    let top = c.iter().cloned().fold(-200.0, f64::max);
    let mut sorted = c.clone();
    sorted.sort_by(f64::total_cmp);
    let floor = sorted[sorted.len() / 50];
    let gate = (top - 38.0).max(floor + 6.0);
    let first = c.iter().position(|v| *v > gate)?;
    let last = c.iter().rposition(|v| *v > (top - 45.0).max(floor + 4.0))?;
    // The body: what sounds between a quarter second after the start and the end.
    let body: Vec<f64> = {
        let a = first + (0.25 / 0.005) as usize;
        let b = (last.saturating_sub((0.4 / 0.005) as usize)).max(a + 10).min(c.len());
        let mut v = c[a.min(c.len() - 1)..b].to_vec();
        v.sort_by(f64::total_cmp);
        v
    };
    let median = body.get(body.len() / 2).copied().unwrap_or(top);
    let speak = if src.plucked {
        c[first..].iter().position(|v| *v > top - 3.0)?
    } else {
        // Smoothed, so that one loud bow noise does not count as spoken.
        (first..c.len().saturating_sub(6)).position(|i| c[i..i + 6].iter().sum::<f64>() / 6.0 > median - 3.0).unwrap_or(0)
    };
    let start = (first * hop).saturating_sub((rate * 0.004) as usize);
    let mono: Vec<f32> = data.iter().map(|s| 0.5 * (s[0] + s[1])).collect();
    let mut seen = Vec::new();
    let from = start + ((if src.plucked { 0.06 } else { 0.35 }) * rate) as usize;
    let to = ((last * hop) as f64 - 0.2 * rate).max(from as f64 + 1.0) as usize;
    let step = ((to - from) / 24).max((rate * 0.02) as usize);
    let mut i = from;
    while i < to && !stroke {
        if let Some(p) = pitch_near(&mono[i.min(mono.len())..], rate, named as f64, 1.5) {
            seen.push(p);
        }
        i += step;
    }
    seen.sort_by(f64::total_cmp);
    let midi = if seen.is_empty() { named as f64 } else { seen[seen.len() / 4..seen.len() - seen.len() / 4].iter().sum::<f64>() / (seen.len() - 2 * (seen.len() / 4)) as f64 };
    let part = if src.plucked { &data[start..(start + (0.6 * rate) as usize).min(data.len())] } else { &data[(start + speak * hop).min(last * hop)..(last * hop).max(1)] };
    let k = k_blocks(part, rate, (part.len() as f64 / rate * 0.95).min(0.3), 0.05);
    let level = if k.is_empty() { median } else if src.plucked { 10.0 * k[0].log10() } else { 10.0 * (k.iter().sum::<f64>() / k.len() as f64).log10() };
    let power = k_blocks(&data, rate, 0.01, 0.01).into_iter().map(|p| p as f32).collect();
    Some((
        Take { power, file: stem, rate, midi, layer, start, speak: speak * hop, end: ((last + 1) * hop).min(data.len()), level, floor, data },
        named,
    ))
}

pub fn files(root: &Path, src: &Source) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(root.join(src.dir))
        .unwrap_or_else(|e| panic!("{}: {e}", src.dir))
        .filter_map(|e| Some(e.ok()?.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "wav" || e == "flac") && p.file_stem().and_then(|s| s.to_str()).is_some_and(|s| s.contains(src.with)))
        .collect();
    v.sort();
    v
}

/// Reads an instrument, four files at a time.
pub fn load(root: &Path, name: &str) -> Vec<(Take, i32)> {
    let src = SOURCES.iter().find(|s| s.name == name).unwrap_or_else(|| panic!("no instrument {name}"));
    let list = files(root, src);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let mut all: Vec<(usize, (Take, i32))> = std::thread::scope(|scope| {
        let hands: Vec<_> = (0..4)
            .map(|_| {
                scope.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some(p) = list.get(i) else { return mine };
                        if let Some(t) = read_take(p, src) {
                            mine.push((i, t));
                        }
                    }
                })
            })
            .collect();
        hands.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    all.sort_by_key(|t| t.0);
    all.into_iter().map(|t| t.1).collect()
}

/// Prints what is in the bank, a line for each file.
pub fn survey(root: &Path, names: &[String]) {
    for src in SOURCES.iter().filter(|s| names.is_empty() || names.iter().any(|n| n == s.name)) {
        println!("== {}", src.name);
        for (t, named) in load(root, src.name) {
            println!(
                "{:34} {:>5} Hz  name {:3} true {:7.2} ({:+6.0} c)  layer {}  lead {:4.0} ms  speaks {:4.0} ms  long {:5.2} s  level {:6.1}  floor {:6.1}",
                t.file,
                t.rate,
                named,
                t.midi,
                (t.midi - named as f64) * 100.0,
                t.layer,
                t.start as f64 / t.rate * 1000.0,
                t.speak as f64 / t.rate * 1000.0,
                (t.end - t.start) as f64 / t.rate,
                t.level,
                t.floor
            );
        }
    }
}

/// Checks the octaves against the whole range, not only near the name: the lowest lag at which
/// the wave repeats, from 25 Hz to 5 kHz, in several windows of three files of each source.
pub fn octaves(root: &Path) {
    for src in SOURCES.iter().filter(|s| s.octave != STROKE) {
        let list = files(root, src);
        let mut line = String::new();
        for i in [list.len() / 5, list.len() / 2, list.len() * 4 / 5] {
            let Some((t, named)) = read_take(&list[i], src) else { continue };
            let mono: Vec<f32> = t.data.iter().map(|s| 0.5 * (s[0] + s[1])).collect();
            let max = (t.rate / 25.0) as usize;
            let mut votes: Vec<i32> = Vec::new();
            for w in 0..9 {
                let at = t.start + ((0.12 + 0.07 * w as f64) * t.rate) as usize;
                if at + max * 2 + 4096 > mono.len() {
                    break;
                }
                let d = yin(&mono[at..], 4096, max);
                let low = d[8..].iter().cloned().fold(1.0, f64::min);
                let Some(mut k) = (8..max).find(|k| d[*k] < low + 0.12 && d[*k] < 0.4) else { continue };
                while k + 1 < max && d[k + 1] < d[k] {
                    k += 1;
                }
                votes.push(hz_midi(t.rate / k as f64).round() as i32);
            }
            let agree = votes.iter().filter(|v| (**v - t.midi.round() as i32).abs() <= 1).count();
            line += &format!("  {}: {}/{} at {}", t.file, agree, votes.len(), named);
            if agree * 2 < votes.len() {
                line += &format!(" HEARD {votes:?}");
            }
        }
        println!("{:13}{line}", src.name);
    }
}

impl Take {
    /// How loud the stretch from `a` to `b` (samples of the take) is, dB.
    pub fn stretch(&self, a: f64, b: f64) -> f64 {
        let i = ((a / self.rate * 100.0) as usize).min(self.power.len().saturating_sub(2));
        let j = ((b / self.rate * 100.0) as usize).clamp(i + 1, self.power.len());
        10.0 * (self.power[i..j].iter().map(|p| *p as f64).sum::<f64>() / (j - i) as f64).max(1e-12).log10()
    }
}
