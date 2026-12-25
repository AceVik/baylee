//! Offline edit list for the original game recordings. This file is never
//! linked into the game. Run from this directory as described in README.md.
use std::collections::BTreeMap;
use std::fs;
use std::process::Command;

const RATE: usize = 44_100;

fn frame(ms: usize) -> usize {
    ms * RATE / 1000
}

fn peak(pcm: &[f32]) -> f32 {
    pcm.iter().map(|x| x.abs()).fold(0., f32::max)
}

fn excerpt(source: &str, from: usize, to: usize, speed: f32) -> Vec<f32> {
    let path = include_str!("sources.tsv")
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .find_map(|(name, file)| (name == source).then_some(file))
        .expect("unknown take");
    let rate = (RATE as f32 * speed).round() as u32;
    // Let the charge build up to the fracture. Keep the impact in the low
    // mids and remove the glass whistle before retiming the attack.
    let tone = match source {
        "surge" if from > 0 => "areverse,afade=t=in:d=0.82:curve=qsin,highpass=f=40",
        "surge" | "shock" => "highpass=f=39,lowpass=f=980",
        "crack" => "highpass=f=74,lowpass=f=2000,lowpass=f=1600",
        "iris" if from > 0 => "areverse,highpass=f=96,lowpass=f=2350",
        "iris" => "highpass=f=96,lowpass=f=1950",
        // Soften the resin click and keep only the thud of each slower layer.
        "die-body" | "die-tip" if speed < 0.5 => "highpass=f=165,lowpass=f=1550,lowpass=f=1600",
        "die-body" | "die-tip" => "highpass=f=68,lowpass=f=3200",
        // Heard through a roof: the crack is gone and the thud is left.
        "burst-a" | "burst-b" | "burst-c" => "highpass=f=42,lowpass=f=1700",
        "rocket" => "highpass=f=180,lowpass=f=2600",
        _ => "highpass=f=60,lowpass=f=14000",
    };
    let filter = format!(
        "atrim=start_sample={}:end_sample={},asetpts=PTS-STARTPTS,{tone},asetrate={rate},aresample={RATE}",
        frame(from),
        frame(to)
    );
    let result = Command::new("ffmpeg")
        .args([
            "-v",
            "error",
            "-nostdin",
            "-i",
            &format!("source/{path}"),
            "-af",
            &filter,
        ])
        .args(["-ac", "1", "-f", "f32le", "-"])
        .output()
        .expect("ffmpeg must be on PATH");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let mut cut: Vec<_> = result
        .stdout
        .chunks_exact(4)
        .map(|p| f32::from_le_bytes(p.try_into().unwrap()))
        .collect();
    assert!(cut.len() > frame(18), "empty cut from {path}");
    let last = cut.len() - 1;
    // What rings on is let go slowly.
    let ends = match source {
        "tempt" => 900,
        "completed" => 800,
        "room" => 400,
        "burst-a" | "burst-b" | "burst-c" | "rocket" => 600,
        _ => 180,
    };
    let fade = (last / 3).min(frame(ends));
    for (i, s) in cut.iter_mut().enumerate() {
        let edge = (i as f32 / frame(2) as f32)
            .min((last - i) as f32 / fade as f32)
            .min(1.0);
        *s *= edge * edge * (3.0 - 2.0 * edge);
    }
    cut
}

fn edit(track: &mut Vec<f32>, fields: &[&str]) {
    let [source, from, to, start, speed, weight] = fields else {
        panic!("bad edit {fields:?}")
    };
    let start = frame(start.parse().unwrap());
    let cut = excerpt(
        source,
        from.parse().unwrap(),
        to.parse().unwrap(),
        speed.parse().unwrap(),
    );
    let gain = weight.parse::<f32>().unwrap() / peak(&cut);
    assert!(gain.is_finite(), "silent excerpt {fields:?}");
    track.resize(track.len().max(start + cut.len()), 0.);
    for (dest, s) in track[start..].iter_mut().zip(cut) {
        *dest += s * gain;
    }
}

fn export(name: &str, track: &[f32]) {
    // Both ears get the same direct signal. One low-level early reflection
    // per side gives some air, while keeping mono playback near the dry mix.
    let mut stereo = Vec::new();
    for i in 0..track.len() + frame(16) {
        let dry = track.get(i).copied().unwrap_or_default();
        for offset in [frame(8), frame(14)] {
            let wall = i
                .checked_sub(offset)
                .and_then(|n| track.get(n))
                .copied()
                .unwrap_or_default();
            stereo.push(dry + 0.075 * wall);
        }
    }
    let gain = 0.96 / peak(&stereo);
    let rms = (stereo.iter().map(|p| p * p).sum::<f32>() / stereo.len() as f32).sqrt() * gain;
    println!(
        "{name:15} {:4} ms   rms {rms:.4}",
        stereo.len() * 500 / RATE
    );
    let mut wav = Vec::with_capacity(stereo.len() * 2 + 44);
    let data = u32::try_from(stereo.len() * 2).unwrap();
    wav.extend(b"RIFF");
    wav.extend((36 + data).to_le_bytes());
    wav.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
    wav.extend((RATE as u32).to_le_bytes());
    wav.extend((4 * RATE as u32).to_le_bytes());
    wav.extend(b"\x04\0\x10\0data");
    wav.extend(data.to_le_bytes());
    for s in stereo {
        wav.extend(((s * gain * f32::from(i16::MAX)).round() as i16).to_le_bytes());
    }
    fs::write(format!("out/{name}.wav"), wav).unwrap();
}

fn main() {
    let requested = std::env::args().skip(1).collect::<Vec<_>>();
    fs::create_dir_all("out").unwrap();
    let mut tracks = BTreeMap::<&str, Vec<f32>>::new();
    for line in include_str!("edits.txt").lines() {
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        let mut fields = line.split_ascii_whitespace();
        let name = fields.next().unwrap();
        if !requested.is_empty() && !requested.iter().any(|target| target == name) {
            continue;
        }
        edit(tracks.entry(name).or_default(), &fields.collect::<Vec<_>>());
    }
    for (name, track) in &tracks {
        export(name, track);
    }
}
