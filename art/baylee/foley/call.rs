//! The sounds of a call, worked out from how a wooden bar sounds over its
//! tube: the ring, the tone one hears while it rings there, and a short step
//! up or down when the two are connected and when it is over. No recording
//! and no model is behind them. This file is never linked into the game. Run
//! from this directory as described in README.md.
use std::f64::consts::TAU;
use std::fs;

const RATE: f64 = 44_100.0;

// A chord of D with its sixth: no step in it sounds like an alarm.
const D3: f64 = 146.83;
const A3: f64 = 220.00;
const B3: f64 = 246.94;
const A4: f64 = 440.00;
const D5: f64 = 587.33;
const FS5: f64 = 739.99;
const A5: f64 = 880.00;
const B5: f64 = 987.77;
const D6: f64 = 1174.66;

/// A bar cut so that its second mode is the fourth of its first, as makers
/// tune them: how high, how loud, and how much sooner it is gone.
const MODES: [(f64, f64, f64); 3] = [(1.0, 1.0, 1.0), (4.0, 0.16, 0.30), (9.2, 0.035, 0.10)];

/// One stroke.
struct Note {
    /// When, in seconds.
    at: f64,
    pitch: f64,
    loud: f64,
    /// In how many seconds it dies away to a third.
    ring: f64,
    /// How softly it begins, in seconds: a felt mallet, or a breath.
    soft: f64,
}

const fn bar(at: f64, pitch: f64, loud: f64) -> Note {
    Note {
        at,
        pitch,
        loud,
        ring: 0.34,
        soft: 0.004,
    }
}

const fn breath(at: f64, pitch: f64, loud: f64, ring: f64) -> Note {
    Note {
        at,
        pitch,
        loud,
        ring,
        soft: 0.045,
    }
}

fn play(notes: &[Note], seconds: f64) -> Vec<f64> {
    let mut pcm = vec![0.0; (seconds * RATE) as usize];
    for note in notes {
        for (ratio, loud, life) in MODES {
            // What begins softly has no click of the mallet in it.
            let loud = if note.soft > 0.01 && ratio > 1.0 {
                loud * 0.25
            } else {
                loud
            };
            // Two of each, a hair apart, so that the tone moves.
            for apart in [0.9992, 1.0008] {
                let step = TAU * note.pitch * ratio * apart / RATE;
                let fall = note.ring * life * RATE;
                for (i, out) in pcm.iter_mut().skip((note.at * RATE) as usize).enumerate() {
                    let i = i as f64;
                    let rise = (i / (note.soft * RATE)).min(1.0);
                    *out += note.loud
                        * loud
                        * 0.5
                        * rise
                        * rise
                        * (3.0 - 2.0 * rise)
                        * (step * i).sin()
                        * (-i / fall).exp();
                }
            }
        }
    }
    let end = pcm.len() as f64;
    for (i, out) in pcm.iter_mut().enumerate() {
        *out *= ((end - i as f64) / (0.25 * RATE)).min(1.0);
    }
    let peak = pcm.iter().fold(0.0_f64, |peak, x| peak.max(x.abs()));
    pcm.iter().map(|x| x / peak * 0.9).collect()
}

/// One channel of 16 bits.
fn wav(pcm: &[f64]) -> Vec<u8> {
    let bytes = pcm.len() as u32 * 2;
    let mut out = b"RIFF".to_vec();
    out.extend((36 + bytes).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16_u32.to_le_bytes());
    out.extend(1_u16.to_le_bytes());
    out.extend(1_u16.to_le_bytes());
    out.extend((RATE as u32).to_le_bytes());
    out.extend((RATE as u32 * 2).to_le_bytes());
    out.extend(2_u16.to_le_bytes());
    out.extend(16_u16.to_le_bytes());
    out.extend(b"data");
    out.extend(bytes.to_le_bytes());
    for x in pcm {
        out.extend(((x * f64::from(i16::MAX)) as i16).to_le_bytes());
    }
    out
}

fn main() -> std::io::Result<()> {
    // Up the chord, over the top and back, with two low notes to stand on.
    let ring = [
        breath(0.00, D3, 0.42, 0.55),
        bar(0.00, D5, 0.80),
        bar(0.15, A5, 0.72),
        bar(0.30, D6, 0.66),
        breath(0.60, B3, 0.34, 0.55),
        bar(0.60, B5, 0.78),
        bar(0.75, A5, 0.66),
        bar(0.90, FS5, 0.72),
        bar(1.20, A5, 0.52),
    ];
    fs::write("source/call_ring.wav", wav(&play(&ring, 1.95)))?;
    // Lower and softer: one waits for the other side, nobody has to come.
    let back = [
        breath(0.00, A3, 0.50, 0.50),
        breath(0.00, A4, 0.80, 0.42),
        breath(0.36, D5, 0.70, 0.46),
    ];
    fs::write("source/call_back.wav", wav(&play(&back, 1.50)))?;
    let joined = [bar(0.00, D5, 0.80), bar(0.10, A5, 0.80)];
    fs::write("source/call_joined.wav", wav(&play(&joined, 0.70)))?;
    let over = [
        bar(0.00, A4, 0.80),
        breath(0.12, D3, 0.50, 0.30),
        bar(0.12, 293.66, 0.90),
    ];
    fs::write("source/call_over.wav", wav(&play(&over, 0.80)))
}
