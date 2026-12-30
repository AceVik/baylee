//! The ring of a coin, worked out from how a round plate of metal sounds.
//! No recording and no model is behind it. This file is never linked into the
//! game. Run from this directory as described in README.md.
use std::f64::consts::TAU;
use std::fs;

const RATE: f64 = 44_100.0;

/// A free round plate rings in these, against its lowest, each as loud as
/// the second number says. They are no harmonics, which is what tells metal
/// from a string.
const MODES: [(f64, f64); 6] = [
    (1.0, 1.0),
    (1.73, 0.74),
    (2.33, 0.52),
    (3.91, 0.30),
    (4.11, 0.24),
    (6.30, 0.10),
];

/// `seconds` of a coin whose lowest mode is `pitch`, dying away in `ring`
/// seconds: long in the air, short with the felt under it.
fn coin(pitch: f64, ring: f64, seconds: f64) -> Vec<f64> {
    let mut pcm = vec![0.0; (seconds * RATE) as usize];
    for (number, (ratio, loud)) in MODES.into_iter().enumerate() {
        // Struck metal is never quite round: each mode is two that beat
        // against each other, and the high ones die first.
        for (apart, phase) in [(0.9985, 0.0), (1.0016, 1.9)] {
            let step = TAU * pitch * ratio * apart / RATE;
            let life = ring / ratio.powf(0.85) * RATE;
            for (at, out) in pcm.iter_mut().enumerate() {
                let at = at as f64;
                *out += loud * (step * at + phase + number as f64).sin() * (-at / life).exp();
            }
        }
    }
    let attack = 0.0007 * RATE;
    let end = pcm.len() as f64;
    for (at, out) in pcm.iter_mut().enumerate() {
        let at = at as f64;
        *out *= (at / attack).min(1.0) * ((end - at) / (0.02 * RATE)).min(1.0);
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
    fs::write("source/coin_ring.wav", wav(&coin(2310.0, 0.19, 0.62)))?;
    fs::write("source/coin_tap.wav", wav(&coin(2480.0, 0.034, 0.16)))
}
