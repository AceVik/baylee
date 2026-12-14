//! What the test files of this crate share: the seeded generator, the
//! trainer's fixture and a writer of random `BMN2` nets.
#![allow(dead_code, reason = "Each test file uses a part of it")]

use baylee_mana_net::net2::{F_FIELDS, M_FIELDS};
use baylee_mana_net::shape2::{CLASS_FEATURES, CONTEXT, DEMAND_FEATURES};

/// The trainer's v2 fixture: its net, its rows, its scores and its picks
/// (`tests/parity2.rs` reads them the same way).
pub const NET: &[u8] = include_bytes!("../data/v2/net.bmn");
pub const ROWS: &[u8] = include_bytes!("../data/v2/rows.bin");
const SCORES: &[u8] = include_bytes!("../data/v2/scores.bin");
const PICKS: &[u8] = include_bytes!("../data/v2/picks.bin");

/// Little-endian `i32`s.
pub fn i32s(bytes: &[u8]) -> Vec<i32> {
    bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|&b| i32::from_le_bytes(b))
        .collect()
}

/// The trainer's scores, M then F for each of the 32 slots of a row.
pub fn scores() -> Vec<i32> {
    i32s(SCORES)
}

/// The trainer's pick of each row, as a slot.
pub fn picks() -> Vec<i32> {
    i32s(PICKS)
}

/// xorshift64, as `options_fast.rs`'s tests have it. Every test names its
/// seed in its failure messages.
#[derive(Clone)]
pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// Uniform in `0..n` (n > 0).
    pub fn below(&mut self, n: u64) -> u64 {
        (self.next() >> 11) % n
    }

    /// Uniform in `lo..=hi`.
    pub fn within(&mut self, lo: usize, hi: usize) -> usize {
        lo + self.below((hi - lo + 1) as u64) as usize
    }

    pub fn byte(&mut self) -> u8 {
        self.next().to_le_bytes()[3]
    }

    pub fn i8(&mut self) -> i8 {
        i8::from_le_bytes([self.byte()])
    }

    pub fn i32(&mut self) -> i32 {
        (self.next() >> 17) as u32 as i32
    }

    pub fn chance(&mut self, percent: u64) -> bool {
        self.below(100) < percent
    }
}

/// One layer of a `BMN2` file: its shape, a shift in the format's range
/// (1..=15), every weight any `i8` and every bias any `i32`.
fn layer(out: &mut Vec<u8>, rng: &mut Rng, rows: usize, cols: usize) {
    for value in [rows, cols, rng.within(1, 15)] {
        out.extend_from_slice(&(value as u32).to_le_bytes());
    }
    for _ in 0..rows * cols {
        out.push(rng.byte());
    }
    for _ in 0..rows {
        // Biases of either sign, now and then at the ends of the range.
        let bias = match rng.below(10) {
            0 => i32::MAX,
            1 => i32::MIN,
            _ => rng.i32() >> rng.below(24),
        };
        out.extend_from_slice(&bias.to_le_bytes());
    }
}

/// A random `BMN2` file of `width` and `rounds`, as `net2::Net::from_bytes`
/// reads it: the head, then every layer in the file's order.
pub fn random_net(rng: &mut Rng, width: usize, rounds: usize, reads_planner: bool) -> Vec<u8> {
    let d = width;
    let mut out = b"BMN2".to_vec();
    for value in [1, d, rounds, usize::from(reads_planner)] {
        out.extend_from_slice(&(value as u32).to_le_bytes());
    }
    layer(&mut out, rng, d, CLASS_FEATURES);
    layer(&mut out, rng, d, DEMAND_FEATURES);
    layer(&mut out, rng, d, CONTEXT);
    for _ in 0..rounds {
        layer(&mut out, rng, d, 3 * d);
        layer(&mut out, rng, d, 3 * d);
    }
    layer(&mut out, rng, d, 4 * d + 3);
    layer(&mut out, rng, d, d + F_FIELDS);
    layer(&mut out, rng, 1, d);
    layer(&mut out, rng, 2, 3 * d);
    layer(&mut out, rng, M_FIELDS, 2 * d);
    out
}
