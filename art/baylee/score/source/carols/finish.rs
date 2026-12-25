//! Makes a shipped piece from a take: trims the silence at head and tail to what a cross-fade
//! wants, matches the loudness to today's lobby piece, encodes Ogg-Opus, and measures the result.
//!
//!   finish <take> <out.opus> [kbit/s, else 96] [constrained]
//!
//! It ends with an error when the encoded piece peaks above -1.5 dBFS (true peak): the loudness is
//! fixed, so such a piece needs a gentler mix.
use std::process::Command;

/// Today's `lobby.opus`, measured the same way.
const TARGET_LUFS: f32 = -19.0;

struct Levels {
    length: f32,
    lufs: f32,
    peak: f32,
    head: f32,
    tail: f32,
}

fn levels(path: &str) -> Levels {
    let out = Command::new("ffmpeg")
        .args(["-hide_banner", "-nostats", "-i", path, "-af", "ebur128=peak=true,silencedetect=n=-50dB:d=0.2", "-f", "null", "-"])
        .output()
        .expect("ffmpeg");
    let log = String::from_utf8_lossy(&out.stderr).to_string();
    let summary = log.rfind("Summary:").expect("no loudness summary");
    let pick = |key: &str| -> f32 {
        let at = summary + log[summary..].find(key).unwrap() + key.len();
        log[at..].split_whitespace().next().unwrap().parse().unwrap()
    };
    let length = {
        let at = log.find("Duration: ").unwrap() + 10;
        let hms: Vec<f32> = log[at..at + 11].split(':').map(|v| v.parse().unwrap()).collect();
        hms[0] * 3600.0 + hms[1] * 60.0 + hms[2]
    };
    let (mut head, mut tail) = (0.0, 0.0);
    let mut open: Option<f32> = None;
    for line in log.lines() {
        if let Some(at) = line.find("silence_start: ") {
            open = line[at + 15..].trim().parse().ok();
        } else if let Some(at) = line.find("silence_end: ") {
            let end: f32 = line[at + 13..].split_whitespace().next().unwrap().parse().unwrap();
            if open.is_some_and(|s| s < 0.05) {
                head = end;
            }
            if end > length - 0.05 {
                tail = length - open.unwrap_or(length);
            }
            open = None;
        }
    }
    if let Some(s) = open {
        tail = length - s;
    }
    Levels { length, lufs: pick("I:"), peak: pick("Peak:"), head, tail }
}

/// The output gain in the Opus header, in dB (Q7.8 after "OpusHead", version, channels, pre-skip, rate).
fn header_gain(path: &str) -> f32 {
    let bytes = std::fs::read(path).unwrap();
    let at = bytes.windows(8).position(|w| w == b"OpusHead").expect("no OpusHead");
    i16::from_le_bytes([bytes[at + 16], bytes[at + 17]]) as f32 / 256.0
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (take, out) = (&args[1], &args[2]);
    let rate = format!("{}k", args.iter().skip(3).find_map(|a| a.parse::<u32>().ok()).unwrap_or(96));
    // The word "constrained" holds the bit rate near the one asked for.
    let vbr = if args.iter().skip(3).any(|a| a == "constrained") { "constrained" } else { "on" };
    let src = levels(take);
    // A breath before the first note, half a second of ring after the last.
    let from = (src.head - 0.15).max(0.0);
    let to = src.length - (src.tail - 0.5).max(0.0);
    let mut keep = to - from;
    let mut gain = TARGET_LUFS - src.lufs;
    let mut done = None;
    for _ in 0..5 {
        let filter = format!("volume={gain:.2}dB,afade=t=in:d=0.03,afade=t=out:st={:.2}:d=0.45", keep - 0.45);
        let ok = Command::new("ffmpeg")
            .args(["-v", "error", "-y", "-ss", &format!("{from:.3}"), "-t", &format!("{keep:.3}"), "-i", take, "-af", &filter])
            .args(["-c:a", "libopus", "-b:a", &rate, "-vbr", vbr, "-ar", "48000", "-ac", "2", "-frame_duration", "20", "-mapping_family", "0", "-map_metadata", "-1", out])
            .status()
            .expect("ffmpeg")
            .success();
        assert!(ok, "encode failed");
        let got = levels(out);
        let off = TARGET_LUFS - got.lufs;
        // Quieter, the last ring sinks under the floor sooner: the tail is cut to it.
        let long = got.tail - 0.7;
        done = Some(got);
        if off.abs() < 0.1 && long < 0.2 {
            break;
        }
        gain += off;
        keep -= long.max(0.0);
    }
    let got = done.unwrap();
    let size = std::fs::metadata(out).unwrap().len();
    println!(
        "{out}: {:.1} s | {:.1} LUFS | true peak {:.1} dBFS | gain applied {gain:+.1} dB | silence head {:.2} s, tail {:.2} s | {:.0} kbit/s | header gain {:.1} dB",
        got.length,
        got.lufs,
        got.peak,
        got.head,
        got.tail,
        size as f32 * 8.0 / got.length / 1000.0,
        header_gain(out)
    );
    if got.peak > -1.5 {
        eprintln!("{out}: true peak {:.1} dBFS is above -1.5", got.peak);
        std::process::exit(1);
    }
}
