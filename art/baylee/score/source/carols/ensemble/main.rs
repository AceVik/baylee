//! The ensemble: plays the carols from their written arrangements with recorded instruments.
//!
//!   ensemble survey <samples> [instrument ..]      what each recorded file holds
//!   ensemble octaves <samples>                     proves the octaves of the file names
//!   ensemble read <name.arr> ..                    checks the notes only
//!   ensemble picture <file> ..                     colour, balance and loudness of a piece
//!   ensemble room <out.wav>                        what the computed room answers to one click
//!   ensemble render <samples> <out dir> <ref.opus> <name.arr> ..   checks, plays, mixes, measures
//!
//! `<samples>` holds the two CC0 collections, `vsco2/` (VSCO 2 Community Edition) and `guitar/`
//! (FreePats Spanish classical guitar); neither is in this repository. Build:
//! `rustc --edition 2024 -O main.rs -o ensemble`; ffmpeg reads the samples.
mod bank;
mod check;
mod dsp;
mod player;
mod room;
mod score;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn write_wav(path: &Path, x: &[[f32; 2]]) {
    let bytes = x.len() * 8;
    let mut out = Vec::with_capacity(bytes + 44);
    out.extend(b"RIFF");
    out.extend((bytes as u32 + 36).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend(3u16.to_le_bytes());
    out.extend(2u16.to_le_bytes());
    out.extend(48000u32.to_le_bytes());
    out.extend((48000u32 * 8).to_le_bytes());
    out.extend(8u16.to_le_bytes());
    out.extend(32u16.to_le_bytes());
    out.extend(b"data");
    out.extend((bytes as u32).to_le_bytes());
    for s in x {
        out.extend(s[0].to_le_bytes());
        out.extend(s[1].to_le_bytes());
    }
    std::fs::write(path, out).expect("write wav");
}

fn render(args: &[String]) {
    let (root, out, reference) = (PathBuf::from(&args[0]), PathBuf::from(&args[1]), &args[2]);
    std::fs::create_dir_all(out.join("stems")).unwrap();
    let mut banks: BTreeMap<String, Vec<bank::Take>> = BTreeMap::new();
    let (ref_rate, ref_x) = bank::decode(Path::new(reference));
    for file in &args[3..] {
        let path = PathBuf::from(file);
        let name = path.file_stem().unwrap().to_str().unwrap().to_string();
        let score = score::read(&path);
        println!("== {}", score.title);
        let faults = check::notes(&score, path.parent().unwrap());
        let clock = score::Clock::new(&score);
        for p in &score.parts {
            banks.entry(p.instrument.clone()).or_insert_with(|| bank::load(&root, &p.instrument).into_iter().map(|t| t.0).collect());
        }
        let next = std::sync::atomic::AtomicUsize::new(0);
        let mut played: Vec<(usize, Vec<[f32; 2]>, Vec<player::Played>)> = std::thread::scope(|scope| {
            let hands: Vec<_> = (0..4)
                .map(|_| {
                    scope.spawn(|| {
                        let mut mine = Vec::new();
                        loop {
                            let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            let Some(p) = score.parts.get(i) else { return mine };
                            let seed = 0x9E37_79B9_7F4A_7C15u64.wrapping_mul(i as u64 + 3) ^ name.bytes().fold(7u64, |h, b| h.wrapping_mul(131).wrapping_add(b as u64));
                            let (x, log) = player::play(p, &score.lines[&p.name], &score, &clock, &banks[&p.instrument], seed);
                            mine.push((i, x, log));
                        }
                    })
                })
                .collect();
            hands.into_iter().flat_map(|h| h.join().unwrap()).collect()
        });
        played.sort_by_key(|p| p.0);
        let len = played[0].1.len();
        let mut hall = room::Room::new(len);
        for (i, x, log) in &played {
            let p = &score.parts[*i];
            hall.seat(x, p.opt("pan", 0.0), p.opt("depth", 0.3), p.opt("wet", 0.0));
            check::shifts(&p.name, log);
        }
        let ring = hall.ring(room::LONG);
        let mut mix: Vec<[f32; 2]> = hall.near.iter().zip(&ring).map(|(a, b)| [a[0] + b[0], a[1] + b[1]]).collect();
        let wet = 10.0 * (ring.iter().map(|s| (s[0] as f64).powi(2) + (s[1] as f64).powi(2)).sum::<f64>() / hall.near.iter().map(|s| (s[0] as f64).powi(2) + (s[1] as f64).powi(2)).sum::<f64>()).log10();
        // A gentle hand on the whole: no rumble, a little warmth, a little air.
        let mut shape = [[dsp::Biquad::high_pass(player::RATE, 34.0, 0.7), dsp::Biquad::peak(player::RATE, 2800.0, 0.8, -1.0), dsp::Biquad::high_shelf(player::RATE, 9000.0, 1.0)]; 2];
        for s in mix.iter_mut() {
            for c in 0..2 {
                s[c] = shape[c].iter_mut().fold(s[c] as f64, |v, f| f.run(v)) as f32;
            }
        }
        let leaned = room::master(&mut mix, -19.0, -2.6);
        let peak = room::true_peaks(&mix).into_iter().fold(0.0, f64::max);
        write_wav(&out.join(format!("{name}.wav")), &mix);
        println!("  {} parts, {:.1} s, {faults} faults in the notes; room {wet:.1} dB under the direct sound; peaks leaned on by at most {leaned:.1} dB, true peak {:.1} dBFS", score.parts.len(), clock.end(), dsp::db(peak));
        let starts: Vec<Vec<f64>> = played.iter().map(|p| p.2.iter().map(|n| n.start).collect()).collect();
        let stems: Vec<(String, Vec<[f32; 2]>)> = played.into_iter().map(|(i, x, _)| (score.parts[i].name.clone(), x)).collect();
        check::balance(&score, &clock, &stems);
        for ((p, x), starts) in stems.iter().zip(&starts) {
            if std::env::var("STEMS").is_ok() {
                check::picture(p, x, player::RATE);
            }
            check::clicks(p, x, starts);
            let part = score.parts.iter().find(|q| q.name == *p).unwrap();
            if player::hand(&part.instrument).kind == player::Kind::Held {
                check::sung(part, &score.lines[p], &clock, x);
            }
            if std::env::var("STEMS").is_ok() {
                write_wav(&out.join("stems").join(format!("{name}-{p}.wav")), x);
            }
        }
        check::picture(&name, &mix, player::RATE);
        check::picture("(reference)", &ref_x, ref_rate);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("survey") => bank::survey(Path::new(&args[1]), &args[2..]),
        Some("octaves") => bank::octaves(Path::new(&args[1])),
        Some("read") => {
            for f in &args[1..] {
                let path = PathBuf::from(f);
                let score = score::read(&path);
                println!("== {} ({:.1} s)", score.title, score::Clock::new(&score).end());
                println!("  {} faults", check::notes(&score, path.parent().unwrap()));
            }
        }
        // The room answering one stroke, to look at its decay.
        Some("room") => {
            let mut dry = vec![[0f32; 2]; 48000 * 4];
            dry[4800] = [1.0, 1.0];
            let mut hall = room::Room::new(dry.len());
            hall.seat(&dry, 0.0, 0.4, 0.0);
            let ring = hall.ring(room::LONG);
            write_wav(Path::new(&args[1]), &hall.near.iter().zip(&ring).map(|(a, b)| [a[0] + b[0], a[1] + b[1]]).collect::<Vec<_>>());
            check::decay(&ring);
        }
        Some("picture") => {
            for f in &args[1..] {
                let (rate, x) = bank::decode(Path::new(f));
                check::picture(Path::new(f).file_name().unwrap().to_str().unwrap(), &x, rate);
            }
        }
        Some("render") => render(&args[1..]),
        _ => eprintln!("ensemble survey | octaves | read | render, see the head of main.rs"),
    }
}
