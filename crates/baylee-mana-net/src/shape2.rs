//! The fixed shape of one payment situation, version 2 (`mana4-shard-v2`).
//!
//! A row is [`ROW_BYTES`] unsigned bytes: the class tokens, the demand
//! tokens, the context, the candidates. Unlike a v1 row, a v2 row is one
//! row, not a pair: a candidate carries the **input** fields the net reads
//! (the static payability answer, computed from the seat's view alone) and the
//! **label** fields the judge reads (the engine walk's answer), in separate
//! bytes. No net reads a label byte.
//!
//! Candidate layout, [`CANDIDATE_BYTES`] bytes:
//!
//! | Bytes | Holds |
//! |---|---|
//! | 0..32 | permanents tapped, per class |
//! | 32, 33 | taps, priced taps |
//! | 34 | input flags: [`FLAG_PLANNER`], [`FLAG_PRESENT`] |
//! | 35..37 | static pay: bit `s` is demand slot `s` (slot 0 is the spell) |
//! | 37..41 | static pairs: bit [`PAIRS`] index, the first eight cards |
//! | 41..45 | static creatures kept, power kept, life delta + 128, permanents delta + 128 |
//! | 45 | label flags: [`FLAG_DOMINATED`], [`FLAG_FRONT`] |
//! | 46 | label group: equal walk vectors share it |
//! | 47..49 | walk pay |
//! | 49..53 | walk pairs |
//! | 53..57 | walk creatures, power, life + 128, permanents + 128 |
//!
//! A candidate is *dominated* when another candidate of the row is at least
//! as good in every component of the walk vector ([`walk_vector`]) and better
//! in one; [`dominated`] is the one function that sets the flag and checks it.

/// Class tokens of a row.
pub const CLASSES: usize = 32;
/// Features of a class token; the first is the class's member count.
pub const CLASS_FEATURES: usize = 24;
/// Demand tokens of a row (slot 0 the spell being paid).
pub const DEMANDS: usize = 16;
/// Features of a demand token; the first is its kind, zero for an empty slot.
pub const DEMAND_FEATURES: usize = 24;
/// Context features of a row.
pub const CONTEXT: usize = 24;
/// Candidate payments of a row.
pub const CANDIDATES: usize = 32;
/// Cards whose pairs are reported.
pub const PAIR_CARDS: usize = 8;
/// Pairs among [`PAIR_CARDS`] cards.
pub const PAIRS: usize = PAIR_CARDS * (PAIR_CARDS - 1) / 2;

/// Where a candidate's fields are.
pub mod at {
    use super::CLASSES;
    /// Permanents tapped per class: `0..CLASSES`.
    pub const USED: usize = 0;
    /// Taps in all.
    pub const TAPS: usize = CLASSES;
    /// Taps the planner reads as priced.
    pub const PRICED: usize = CLASSES + 1;
    /// Input flags.
    pub const FLAGS: usize = CLASSES + 2;
    /// Static pay bits, two bytes.
    pub const PAY: usize = CLASSES + 3;
    /// Static pair bits, four bytes.
    pub const PAIR: usize = CLASSES + 5;
    /// Static creatures kept.
    pub const CREATURES: usize = CLASSES + 9;
    /// Static power kept.
    pub const POWER: usize = CLASSES + 10;
    /// Static life delta + 128.
    pub const LIFE: usize = CLASSES + 11;
    /// Static permanents delta + 128.
    pub const PERMANENTS: usize = CLASSES + 12;
    /// Label flags.
    pub const LABEL_FLAGS: usize = CLASSES + 13;
    /// Label group.
    pub const GROUP: usize = CLASSES + 14;
    /// Walk pay bits, two bytes.
    pub const WALK_PAY: usize = CLASSES + 15;
    /// Walk pair bits, four bytes.
    pub const WALK_PAIR: usize = CLASSES + 17;
    /// Walk creatures kept.
    pub const WALK_CREATURES: usize = CLASSES + 21;
    /// Walk power kept.
    pub const WALK_POWER: usize = CLASSES + 22;
    /// Walk life delta + 128.
    pub const WALK_LIFE: usize = CLASSES + 23;
    /// Walk permanents delta + 128.
    pub const WALK_PERMANENTS: usize = CLASSES + 24;
}

/// Bytes of a candidate.
pub const CANDIDATE_BYTES: usize = CLASSES + 25;
/// Where the classes, demands, context and candidates of a row begin.
pub const OFFSETS: [usize; 4] = [
    0,
    CLASSES * CLASS_FEATURES,
    CLASSES * CLASS_FEATURES + DEMANDS * DEMAND_FEATURES,
    CLASSES * CLASS_FEATURES + DEMANDS * DEMAND_FEATURES + CONTEXT,
];
/// Bytes of a row.
pub const ROW_BYTES: usize = OFFSETS[3] + CANDIDATES * CANDIDATE_BYTES;

/// Input flag: the planner's own payment.
pub const FLAG_PLANNER: u8 = 1;
/// Label flag: another candidate dominates it.
pub const FLAG_DOMINATED: u8 = 2;
/// Label flag: no candidate dominates it.
pub const FLAG_FRONT: u8 = 4;
/// Input flag: the slot holds a candidate.
pub const FLAG_PRESENT: u8 = 128;

/// The shard format's name.
pub const FORMAT: &str = "mana4-shard-v2";

/// Components of a vector a candidate is compared by: a pay bit for each of
/// the fifteen demand slots after the spell, the pairs, creatures, power,
/// life, permanents, less taps, less priced taps.
pub const VECTOR: usize = (DEMANDS - 1) + PAIRS + 6;

/// What a class token's bytes are multiplied by to become inputs (clamped at
/// 127). In the order of the columns (`baylee_train::mana4::encode2`).
pub const CLASS_SCALE: [u8; CLASS_FEATURES] = [
    8, 64, 8, 8, 64, 64, 64, 64, 64, 64, 64, 64, 16, 64, 64, 64, 64, 64, 64, 16, 16, 64, 64, 64,
];
/// The same for a demand token.
pub const DEMAND_SCALE: [u8; DEMAND_FEATURES] = [
    32, 16, 16, 16, 16, 16, 16, 8, 16, 16, 32, 16, 64, 8, 64, 64, 64, 4, 32, 64, 32, 0, 0, 0,
];
/// The same for the context.
pub const CONTEXT_SCALE: [u8; CONTEXT] = [
    16, 64, 16, 4, 2, 2, 8, 16, 16, 16, 16, 16, 16, 16, 4, 4, 4, 32, 8, 1, 8, 2, 8, 2,
];
/// What the candidate's scalar inputs are multiplied by: taps, priced taps,
/// the planner's own, creatures kept, power kept, life delta, permanents delta.
pub const CANDIDATE_SCALE: [u8; 7] = [16, 16, 64, 8, 4, 8, 8];
/// What a pay or pair bit is multiplied by to become an input.
pub const BIT_SCALE: i32 = 64;

/// The two bytes at `at` as a little-endian number.
#[must_use]
pub fn u16_at(candidate: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([candidate[at], candidate[at + 1]])
}

/// The four bytes at `at` as a little-endian number.
#[must_use]
pub fn u32_at(candidate: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([
        candidate[at],
        candidate[at + 1],
        candidate[at + 2],
        candidate[at + 3],
    ])
}

/// The signed value of a byte stored with an offset of 128.
#[must_use]
pub fn signed(byte: u8) -> i32 {
    i32::from(byte) - 128
}

/// The vector of the **walk's** answer for one candidate's bytes.
#[must_use]
pub fn walk_vector(candidate: &[u8]) -> [i32; VECTOR] {
    vector(
        u16_at(candidate, at::WALK_PAY),
        u32_at(candidate, at::WALK_PAIR),
        [
            i32::from(candidate[at::WALK_CREATURES]),
            i32::from(candidate[at::WALK_POWER]),
            signed(candidate[at::WALK_LIFE]),
            signed(candidate[at::WALK_PERMANENTS]),
        ],
        candidate,
    )
}

/// The vector of the **static** answer, the one the net's monotone head sums.
#[must_use]
pub fn static_vector(candidate: &[u8]) -> [i32; VECTOR] {
    vector(
        u16_at(candidate, at::PAY),
        u32_at(candidate, at::PAIR),
        [
            i32::from(candidate[at::CREATURES]),
            i32::from(candidate[at::POWER]),
            signed(candidate[at::LIFE]),
            signed(candidate[at::PERMANENTS]),
        ],
        candidate,
    )
}

fn vector(pay: u16, pair: u32, board: [i32; 4], candidate: &[u8]) -> [i32; VECTOR] {
    let mut out = [0; VECTOR];
    for slot in 1..DEMANDS {
        out[slot - 1] = i32::from(pay >> slot & 1);
    }
    for index in 0..PAIRS {
        out[DEMANDS - 1 + index] = i32::from(pair >> index & 1 == 1);
    }
    let base = DEMANDS - 1 + PAIRS;
    out[base..base + 4].copy_from_slice(&board);
    out[base + 4] = -i32::from(candidate[at::TAPS]);
    out[base + 5] = -i32::from(candidate[at::PRICED]);
    out
}

/// Whether `a` is at least as good as `b` everywhere and better somewhere.
#[must_use]
pub fn dominates(a: &[i32], b: &[i32]) -> bool {
    a.iter().zip(b).all(|(x, y)| x >= y) && a.iter().zip(b).any(|(x, y)| x > y)
}

/// Per candidate of `vectors`: whether another dominates it.
#[must_use]
pub fn dominated(vectors: &[[i32; VECTOR]]) -> Vec<bool> {
    vectors
        .iter()
        .map(|own| vectors.iter().any(|other| dominates(other, own)))
        .collect()
}

/// Per candidate of `vectors`: the number of the first candidate with the
/// same vector.
#[must_use]
pub fn groups(vectors: &[[i32; VECTOR]]) -> Vec<u8> {
    let mut firsts: Vec<usize> = Vec::new();
    vectors
        .iter()
        .enumerate()
        .map(|(index, own)| {
            let group = firsts
                .iter()
                .position(|&at| vectors[at] == *own)
                .unwrap_or_else(|| {
                    firsts.push(index);
                    firsts.len() - 1
                });
            u8::try_from(group).unwrap_or(u8::MAX)
        })
        .collect()
}

/// The present candidates of a row's bytes, as slices of it, in slot order.
pub fn candidates_of(row: &[u8]) -> impl Iterator<Item = &[u8]> {
    row[OFFSETS[3]..]
        .as_chunks::<CANDIDATE_BYTES>()
        .0
        .iter()
        .map(<[u8; CANDIDATE_BYTES]>::as_slice)
        .filter(|bytes| bytes[at::FLAGS] & FLAG_PRESENT != 0)
}

/// Checks the label bytes of a row against the walk fields in the same row:
/// every present candidate's dominated and front flags and its group must be
/// what [`dominated`] and [`groups`] say about the row's own walk vectors.
///
/// # Errors
/// The first mismatch, in words.
pub fn check_labels(row: &[u8]) -> Result<(), String> {
    if row.len() != ROW_BYTES {
        return Err(format!("{} bytes, not a row of {ROW_BYTES}", row.len()));
    }
    let present: Vec<&[u8]> = candidates_of(row).collect();
    let vectors: Vec<[i32; VECTOR]> = present.iter().map(|bytes| walk_vector(bytes)).collect();
    let flags = dominated(&vectors);
    let group = groups(&vectors);
    for (at, bytes) in present.iter().enumerate() {
        let want = if flags[at] {
            FLAG_DOMINATED
        } else {
            FLAG_FRONT
        };
        if bytes[at::LABEL_FLAGS] != want {
            return Err(format!(
                "candidate {at}: label flags {} where the walk fields give {want}",
                bytes[at::LABEL_FLAGS]
            ));
        }
        if bytes[at::GROUP] != group[at] {
            return Err(format!(
                "candidate {at}: group {} where the walk fields give {}",
                bytes[at::GROUP],
                group[at]
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candidate(walk_pay: u16, taps: u8) -> Vec<u8> {
        let mut bytes = vec![0; CANDIDATE_BYTES];
        bytes[at::TAPS] = taps;
        bytes[at::FLAGS] = FLAG_PRESENT;
        bytes[at::WALK_PAY..at::WALK_PAY + 2].copy_from_slice(&walk_pay.to_le_bytes());
        bytes[at::WALK_LIFE] = 128;
        bytes[at::WALK_PERMANENTS] = 128;
        bytes
    }

    fn row(candidates: &[Vec<u8>]) -> Vec<u8> {
        let mut out = vec![0; ROW_BYTES];
        for (slot, bytes) in candidates.iter().enumerate() {
            let start = OFFSETS[3] + slot * CANDIDATE_BYTES;
            out[start..start + CANDIDATE_BYTES].copy_from_slice(bytes);
        }
        out
    }

    #[test]
    fn offsets_add_up() {
        assert_eq!(at::WALK_PERMANENTS + 1, CANDIDATE_BYTES);
        assert_eq!(ROW_BYTES, 768 + 384 + 24 + 32 * 57);
    }

    #[test]
    fn a_candidate_that_keeps_more_for_the_same_taps_dominates() {
        let mut a = candidate(0b10, 2);
        let b = candidate(0b110, 2);
        a[at::LABEL_FLAGS] = FLAG_DOMINATED;
        let vectors = [walk_vector(&a), walk_vector(&b)];
        assert_eq!(dominated(&vectors), vec![true, false]);
        assert_eq!(groups(&vectors), vec![0, 1]);
    }

    #[test]
    fn equal_vectors_do_not_dominate_each_other_and_share_a_group() {
        let a = candidate(0b10, 2);
        let vectors = [
            walk_vector(&a),
            walk_vector(&a),
            walk_vector(&candidate(0b100, 2)),
        ];
        assert_eq!(dominated(&vectors), vec![false, false, false]);
        assert_eq!(groups(&vectors), vec![0, 0, 1]);
    }

    #[test]
    fn the_check_names_a_flag_that_is_not_what_the_walk_fields_give() {
        let mut worse = candidate(0b10, 2);
        let better = candidate(0b110, 2);
        worse[at::LABEL_FLAGS] = FLAG_DOMINATED;
        let mut best = better.clone();
        best[at::LABEL_FLAGS] = FLAG_FRONT;
        best[at::GROUP] = 1;
        assert_eq!(check_labels(&row(&[worse.clone(), best.clone()])), Ok(()));
        worse[at::LABEL_FLAGS] = FLAG_FRONT;
        assert!(check_labels(&row(&[worse, best])).is_err());
    }
}
