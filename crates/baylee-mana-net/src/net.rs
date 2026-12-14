//! The forward pass and the weights file.
//!
//! **Arithmetic.** An activation is an integer in `0..=127`. An input is
//! its byte times its column's scale (`shape`), clamped. A dense layer is
//! `clamp((W·x + b + 2^(s-1)) >> s)` with `W` in `i8`, `b` and the sum in
//! `i32`, and `s` the layer's own shift from the file; the shift is
//! arithmetic, so it floors. A pooled set is `clamp((Σ tokens + 4) >> 3)`,
//! and a candidate's tapped and untapped halves are
//! `clamp((Σ count · token + 2) >> 2)`. The last layer is not shifted or
//! clamped: its `i32` is the score. Sums wrap, as they do in the trainer's
//! `int32`; a trained net's stay far inside.
//!
//! **Layers**, for width `d` and `R` rounds:
//!
//! 1. class token `d ← 24`, demand token `d ← 20`, context `d ← 24`;
//! 2. `R` times: a class token from itself, the pooled demands and the
//!    context (`d ← 3d`), and a demand token from itself, the pooled classes
//!    and the context (`d ← 3d`), both from the tokens before the round;
//! 3. a candidate from its tapped half, its untapped half, the pooled
//!    demands, the context and three scalars (`d ← 4d + 3`), then its score
//!    (`1 ← d`).
//!
//! **File** (`BMN1`, little-endian `u32`s): the magic, a format version,
//! `d`, `R`, flags ([`FLAG_READS_PLANNER`]), then each layer in the order
//! above as `rows`, `cols`, `shift`, `rows · cols` weights (`i8`, row-major)
//! and `rows` biases (`i32`).
use crate::shape::{
    CANDIDATE_BYTES, CANDIDATE_SCALE, CANDIDATES, CLASS_FEATURES, CLASS_SCALE, CLASSES, CONTEXT,
    CONTEXT_SCALE, DEMAND_FEATURES, DEMAND_SCALE, DEMANDS, FLAG_PLANNER, FLAG_PRESENT, LABEL_FLAGS,
    LABEL_PRICED, LABEL_TAPS, OFFSETS, ROW_BYTES,
};

const MAGIC: &[u8; 4] = b"BMN1";
const VERSION: usize = 2;
/// File flag: the net is told which candidate is the planner's own. A net
/// without it scores the same whatever the planner would do.
pub const FLAG_READS_PLANNER: usize = 1;
/// The widest net a file may declare.
const WIDEST: usize = 256;
/// The greatest shift a layer may declare.
const GREATEST_SHIFT: usize = 15;
/// The most rounds a file may declare.
const MOST_ROUNDS: usize = 8;

/// Why a weights file was not taken.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Error {
    /// Not a `BMN1` file of this version.
    NotThisFormat,
    /// The file ends inside a layer, or goes on after the last.
    Length,
    /// A layer's shape is not the one its place in the net has.
    Shape,
}

struct Dense {
    cols: usize,
    shift: u32,
    weights: Vec<i8>,
    biases: Vec<i32>,
}

impl Dense {
    /// `W·x + b`, one sum per row.
    fn sums(&self, input: &[i32], out: &mut [i32]) {
        debug_assert_eq!(input.len(), self.cols);
        for ((row, bias), out) in self
            .weights
            .chunks_exact(self.cols)
            .zip(&self.biases)
            .zip(out.iter_mut())
        {
            *out = row.iter().zip(input).fold(*bias, |sum, (&weight, &x)| {
                sum.wrapping_add(i32::from(weight) * x)
            });
        }
    }

    /// The layer as an activation: shifted and clamped.
    fn activate(&self, input: &[i32], out: &mut [i32]) {
        self.sums(input, out);
        for value in out.iter_mut() {
            *value = clamp(*value, self.shift);
        }
    }
}

/// `clamp((value + half) >> shift)` into an activation; `shift` is not zero.
const fn clamp(value: i32, shift: u32) -> i32 {
    let shifted = value.wrapping_add(1 << (shift - 1)) >> shift;
    if shifted < 0 {
        0
    } else if shifted > 127 {
        127
    } else {
        shifted
    }
}

/// A byte as an input activation, by its column's scale.
fn input(byte: u8, scale: u8) -> i32 {
    (i32::from(byte) * i32::from(scale)).min(127)
}

/// One legal payment, as the net is told it.
#[derive(Clone, Copy, Debug)]
pub struct Candidate {
    /// Permanents tapped, per class.
    pub used: [u8; CLASSES],
    /// Taps the planner reads as priced.
    pub priced: u8,
    /// Taps in all.
    pub taps: u8,
    /// Whether it is the planner's own payment.
    pub planner: bool,
}

/// One payment situation: the tokens of `shape`, and the legal payments.
#[derive(Clone, Copy, Debug)]
pub struct Situation<'a> {
    /// A token per class of mana permanents; one with no member is skipped.
    pub classes: &'a [[u8; CLASS_FEATURES]],
    /// A token per demand; one of kind zero is skipped.
    pub demands: &'a [[u8; DEMAND_FEATURES]],
    /// The context.
    pub context: &'a [u8; CONTEXT],
    /// The payments to score.
    pub candidates: &'a [Candidate],
}

/// The weights.
pub struct Net {
    width: usize,
    reads_planner: bool,
    class: Dense,
    demand: Dense,
    context: Dense,
    rounds: Vec<(Dense, Dense)>,
    candidate: Dense,
    score: Dense,
}

struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn take(&mut self, len: usize) -> Result<&[u8], Error> {
        if self.0.len() < len {
            return Err(Error::Length);
        }
        let (head, tail) = self.0.split_at(len);
        self.0 = tail;
        Ok(head)
    }

    fn u32(&mut self) -> Result<usize, Error> {
        let bytes: [u8; 4] = self.take(4)?.try_into().map_err(|_| Error::Length)?;
        usize::try_from(u32::from_le_bytes(bytes)).map_err(|_| Error::Shape)
    }

    fn dense(&mut self, rows: usize, cols: usize) -> Result<Dense, Error> {
        if (self.u32()?, self.u32()?) != (rows, cols) {
            return Err(Error::Shape);
        }
        let shift = self.u32()?;
        if shift == 0 || shift > GREATEST_SHIFT {
            return Err(Error::Shape);
        }
        let weights = self
            .take(rows * cols)?
            .iter()
            .map(|&byte| i8::from_le_bytes([byte]))
            .collect();
        let biases = self
            .take(rows * 4)?
            .as_chunks::<4>()
            .0
            .iter()
            .map(|&bytes| i32::from_le_bytes(bytes))
            .collect();
        Ok(Dense {
            cols,
            shift: u32::try_from(shift).map_err(|_| Error::Shape)?,
            weights,
            biases,
        })
    }
}

impl Net {
    /// Reads a `BMN1` weights file.
    ///
    /// # Errors
    /// When `bytes` is not one, or its layers do not fit the net it declares.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        let mut reader = Reader(bytes);
        if reader.take(4).ok() != Some(MAGIC) || reader.u32()? != VERSION {
            return Err(Error::NotThisFormat);
        }
        let width = reader.u32()?;
        let rounds = reader.u32()?;
        let flags = reader.u32()?;
        if width == 0 || width > WIDEST || rounds > MOST_ROUNDS {
            return Err(Error::Shape);
        }
        let net = Self {
            width,
            reads_planner: flags & FLAG_READS_PLANNER != 0,
            class: reader.dense(width, CLASS_FEATURES)?,
            demand: reader.dense(width, DEMAND_FEATURES)?,
            context: reader.dense(width, CONTEXT)?,
            rounds: (0..rounds)
                .map(|_| {
                    Ok((
                        reader.dense(width, 3 * width)?,
                        reader.dense(width, 3 * width)?,
                    ))
                })
                .collect::<Result<_, Error>>()?,
            candidate: reader.dense(width, 4 * width + 3)?,
            score: reader.dense(1, width)?,
        };
        if reader.0.is_empty() {
            Ok(net)
        } else {
            Err(Error::Length)
        }
    }

    /// The net's width.
    #[must_use]
    pub const fn width(&self) -> usize {
        self.width
    }

    /// Whether the net is told which candidate is the planner's own.
    #[must_use]
    pub const fn reads_planner(&self) -> bool {
        self.reads_planner
    }

    /// The sum of a set's tokens, pooled into one.
    fn pooled(&self, tokens: &[Vec<i32>]) -> Vec<i32> {
        let mut pool = vec![0; self.width];
        for token in tokens {
            for (sum, value) in pool.iter_mut().zip(token) {
                *sum += value;
            }
        }
        for value in &mut pool {
            *value = clamp(*value, 3);
        }
        pool
    }

    /// A score for each of `at.candidates`, in order; the greatest is the
    /// payment to make, the first of equals.
    #[must_use]
    pub fn scores(&self, at: &Situation<'_>) -> Vec<i32> {
        let d = self.width;
        let embed = |layer: &Dense, token: &[u8], scale: &[u8]| {
            let token: Vec<i32> = token
                .iter()
                .zip(scale)
                .map(|(&byte, &scale)| input(byte, scale))
                .collect();
            let mut out = vec![0; d];
            layer.activate(&token, &mut out);
            out
        };
        // Tokens, with the class counts kept beside them.
        let members: Vec<(usize, i32)> = at
            .classes
            .iter()
            .enumerate()
            .take(CLASSES)
            .filter(|(_, token)| token[0] > 0)
            .map(|(slot, token)| (slot, i32::from(token[0])))
            .collect();
        let mut classes: Vec<Vec<i32>> = members
            .iter()
            .map(|&(slot, _)| embed(&self.class, &at.classes[slot], &CLASS_SCALE))
            .collect();
        let mut demands: Vec<Vec<i32>> = at
            .demands
            .iter()
            .take(DEMANDS)
            .filter(|token| token[0] > 0)
            .map(|token| embed(&self.demand, token, &DEMAND_SCALE))
            .collect();
        let context = embed(&self.context, at.context, &CONTEXT_SCALE);

        let mut joined = vec![0; 3 * d];
        joined[2 * d..].copy_from_slice(&context);
        for (class_layer, demand_layer) in &self.rounds {
            let class_pool = self.pooled(&classes);
            let demand_pool = self.pooled(&demands);
            joined[d..2 * d].copy_from_slice(&demand_pool);
            for token in &mut classes {
                joined[..d].copy_from_slice(token);
                class_layer.activate(&joined, token);
            }
            joined[d..2 * d].copy_from_slice(&class_pool);
            for token in &mut demands {
                joined[..d].copy_from_slice(token);
                demand_layer.activate(&joined, token);
            }
        }
        let demand_pool = self.pooled(&demands);

        let mut wide = vec![0; 4 * d + 3];
        wide[2 * d..3 * d].copy_from_slice(&demand_pool);
        wide[3 * d..4 * d].copy_from_slice(&context);
        let mut hidden = vec![0; d];
        let mut score = [0];
        at.candidates
            .iter()
            .map(|candidate| {
                let (tapped, untapped) = wide[..2 * d].split_at_mut(d);
                tapped.fill(0);
                untapped.fill(0);
                for (&(slot, count), token) in members.iter().zip(&classes) {
                    let used = i32::from(candidate.used[slot]);
                    let left = (count - used).max(0);
                    for ((tapped, untapped), value) in
                        tapped.iter_mut().zip(untapped.iter_mut()).zip(token)
                    {
                        *tapped += used * value;
                        *untapped += left * value;
                    }
                }
                for value in &mut wide[..2 * d] {
                    *value = clamp(*value, 2);
                }
                wide[4 * d] = input(candidate.priced, CANDIDATE_SCALE[0]);
                wide[4 * d + 1] = input(candidate.taps, CANDIDATE_SCALE[1]);
                wide[4 * d + 2] = input(
                    u8::from(candidate.planner && self.reads_planner),
                    CANDIDATE_SCALE[2],
                );
                self.candidate.activate(&wide, &mut hidden);
                self.score.sums(&hidden, &mut score);
                score[0]
            })
            .collect()
    }

    /// The scores of a row's candidates, in slot order, with `None` for an
    /// empty slot; `None` when `row` is not a row.
    #[must_use]
    pub fn row_scores(&self, row: &[u8]) -> Option<Vec<Option<i32>>> {
        if row.len() != ROW_BYTES {
            return None;
        }
        let classes: Vec<[u8; CLASS_FEATURES]> = row[OFFSETS[0]..OFFSETS[1]]
            .as_chunks::<CLASS_FEATURES>()
            .0
            .to_vec();
        let demands: Vec<[u8; DEMAND_FEATURES]> = row[OFFSETS[1]..OFFSETS[2]]
            .as_chunks::<DEMAND_FEATURES>()
            .0
            .to_vec();
        let context: &[u8; CONTEXT] = row[OFFSETS[2]..OFFSETS[3]].try_into().ok()?;
        let mut slots = vec![None; CANDIDATES];
        let mut candidates = Vec::new();
        for (slot, bytes) in row[OFFSETS[3]..]
            .as_chunks::<CANDIDATE_BYTES>()
            .0
            .iter()
            .enumerate()
        {
            let labels = &bytes[CLASSES..];
            if labels[LABEL_FLAGS] & FLAG_PRESENT == 0 {
                continue;
            }
            slots[slot] = Some(candidates.len());
            candidates.push(Candidate {
                used: bytes[..CLASSES].try_into().ok()?,
                priced: labels[LABEL_PRICED],
                taps: labels[LABEL_TAPS],
                planner: labels[LABEL_FLAGS] & FLAG_PLANNER != 0,
            });
        }
        let scores = self.scores(&Situation {
            classes: &classes,
            demands: &demands,
            context,
            candidates: &candidates,
        });
        Some(
            slots
                .into_iter()
                .map(|at| at.map(|at| scores[at]))
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounding_shift_floors_and_clamps() {
        assert_eq!(clamp(63, 7), 0);
        assert_eq!(clamp(64, 7), 1);
        assert_eq!(clamp(-1000, 7), 0);
        assert_eq!(clamp(1 << 20, 7), 127);
        // An arithmetic shift floors: -65 + 64 = -1, >> 7 is -1, clamped.
        assert_eq!(clamp(-65, 7), 0);
    }

    #[test]
    fn a_file_must_be_whole_and_of_this_format() {
        assert_eq!(Net::from_bytes(b"nope").err(), Some(Error::NotThisFormat));
        let mut head = MAGIC.to_vec();
        head.extend_from_slice(&2_u32.to_le_bytes());
        head.extend_from_slice(&8_u32.to_le_bytes());
        head.extend_from_slice(&1_u32.to_le_bytes());
        head.extend_from_slice(&0_u32.to_le_bytes());
        assert_eq!(Net::from_bytes(&head).err(), Some(Error::Length));
    }
}
