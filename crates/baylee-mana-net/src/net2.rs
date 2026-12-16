//! The version 2 net (`BMN2`): two scores for each legal payment, and the
//! pick between them.
//!
//! **Arithmetic** is that of `net` (the v1 module comment is the definition):
//! an activation is an integer in `0..=127`, a dense layer is
//! `clamp((W·x + b + 2^(s-1)) >> s)` with `W` in `i8`, `b` and the sum in `i32`,
//! a pooled set is `clamp((Σ tokens + 4) >> 3)`, a candidate's tapped and
//! untapped halves are `clamp((Σ count · token + 2) >> 2)`. Inputs may be
//! negative where a field is a signed change (life, permanents). Sums wrap, as
//! they do in the trainer's `int32`.
//!
//! **Layers**, for width `d` and `R` rounds, in the file's order:
//!
//! 1. class token `d ← 24`, demand token `d ← 24`, context `d ← 24`;
//! 2. `R` times: a class token from itself, the pooled demands and the
//!    context (`d ← 3d`), and a demand token the same way from the pooled
//!    classes, both from the tokens before the round;
//! 3. a candidate from its tapped half, its untapped half, the pooled demands,
//!    the context and three scalars (`d ← 4d + 3`);
//! 4. head **F**, free: `d ← d + 47` over the candidate's hidden layer, its
//!    static pay and pair bits (64 each) and its creatures, power, life and
//!    permanents; then its score (`1 ← d`, not shifted or clamped: the `i32` is
//!    the score);
//! 5. head **M**, monotone: a weight pair for each demand slot
//!    (`2 ← 3d`: the demand token, the pooled demands, the context) and a
//!    weight for each of six board fields (`6 ← 2d`: the pooled demands and the
//!    context).
//!
//! **M** is `Σ (a_s + 1) · pay_s + Σ (⌊(p_a + p_b + 1) / 2⌋ + 1) · pair_ab +
//! Σ (g_k + 1) · x_k` over the static fields, `x` being creatures, power, life,
//! permanents, less taps, less priced taps. Every weight is at least one and
//! nothing is shifted after the sum, so a candidate whose static vector
//! dominates another's scores strictly more. Used-per-class is not an input of
//! M.
//!
//! **The pick** is lexicographic: among the candidates whose M is exactly the
//! greatest, the one with the greatest F, the first of equals.
//!
//! **File** (`BMN2`, little-endian `u32`s): the magic, a format version, `d`,
//! `R`, flags ([`FLAG_READS_PLANNER`]), then each layer as `rows`, `cols`,
//! `shift`, `rows · cols` weights (`i8`, row-major) and `rows` biases (`i32`).
use crate::shape2::{
    BIT_SCALE, CANDIDATE_BYTES, CANDIDATE_SCALE, CANDIDATES, CLASS_FEATURES, CLASS_SCALE, CLASSES,
    CONTEXT, CONTEXT_SCALE, DEMAND_FEATURES, DEMAND_SCALE, DEMANDS, FLAG_PLANNER, FLAG_PRESENT,
    OFFSETS, PAIR_CARDS, PAIRS, ROW_BYTES, at, signed, u16_at, u32_at,
};

const MAGIC: &[u8; 4] = b"BMN2";
const VERSION: usize = 1;
/// File flag: the net is told which candidate is the planner's own.
pub const FLAG_READS_PLANNER: usize = 1;
pub(crate) const WIDEST: usize = 256;
pub(crate) const GREATEST_SHIFT: usize = 15;
pub(crate) const MOST_ROUNDS: usize = 8;
/// Inputs of head F beside the hidden layer: pay bits, pair bits, four fields.
pub const F_FIELDS: usize = (DEMANDS - 1) + PAIRS + 4;
/// Board fields of head M.
pub const M_FIELDS: usize = 6;

/// Why a weights file was not taken.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Error {
    /// Not a `BMN2` file of this version.
    NotThisFormat,
    /// The file ends inside a layer, or goes on after the last.
    Length,
    /// A layer's shape is not the one its place in the net has.
    Shape,
}

pub(crate) struct Dense {
    pub(crate) cols: usize,
    pub(crate) shift: u32,
    pub(crate) weights: Vec<i8>,
    pub(crate) biases: Vec<i32>,
}

impl Dense {
    pub(crate) fn sums(&self, input: &[i32], out: &mut [i32]) {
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

    pub(crate) fn activate(&self, input: &[i32], out: &mut [i32]) {
        self.sums(input, out);
        for value in out.iter_mut() {
            *value = clamp(*value, self.shift);
        }
    }
}

/// The clamped mean of the tokens of a set: `clamp((Σ + 4) >> 3)`.
pub(crate) fn pool<'t>(width: usize, tokens: impl Iterator<Item = &'t Vec<i32>>) -> Vec<i32> {
    let mut pool = vec![0; width];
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

/// `clamp((value + half) >> shift)` into an activation; `shift` is not zero.
pub(crate) const fn clamp(value: i32, shift: u32) -> i32 {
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
pub(crate) fn input(byte: u8, scale: u8) -> i32 {
    (i32::from(byte) * i32::from(scale)).min(127)
}

/// A byte stored with an offset of 128 as a signed input.
pub(crate) fn signed_input(byte: u8, scale: u8) -> i32 {
    (signed(byte) * i32::from(scale)).clamp(-127, 127)
}

/// One legal payment, as the net reads it: its input fields.
#[derive(Clone, Copy, Debug)]
pub struct Candidate {
    /// Permanents tapped, per class.
    pub used: [u8; CLASSES],
    /// Taps in all.
    pub taps: u8,
    /// Taps the planner reads as priced.
    pub priced: u8,
    /// Whether it is the planner's own payment.
    pub planner: bool,
    /// Bit `s`: demand slot `s` stays payable (the static answer).
    pub pay: u16,
    /// Bit of the pair `a < b` of the first eight cards: both stay payable.
    pub pair: u32,
    /// Creatures kept.
    pub creatures: u8,
    /// Their power.
    pub power: u8,
    /// Life delta, plus 128.
    pub life: u8,
    /// Permanents delta, plus 128.
    pub permanents: u8,
}

impl Candidate {
    /// The candidate of a row's candidate bytes.
    #[must_use]
    pub fn of(bytes: &[u8]) -> Self {
        let mut used = [0; CLASSES];
        used.copy_from_slice(&bytes[..CLASSES]);
        Self {
            used,
            taps: bytes[at::TAPS],
            priced: bytes[at::PRICED],
            planner: bytes[at::FLAGS] & FLAG_PLANNER != 0,
            pay: u16_at(bytes, at::PAY),
            pair: u32_at(bytes, at::PAIR),
            creatures: bytes[at::CREATURES],
            power: bytes[at::POWER],
            life: bytes[at::LIFE],
            permanents: bytes[at::PERMANENTS],
        }
    }
}

/// One payment situation: the tokens of `shape2`, and the legal payments.
#[derive(Clone, Copy, Debug)]
pub struct Situation<'a> {
    /// A token per class of mana permanents; one with no member is skipped.
    pub classes: &'a [[u8; CLASS_FEATURES]],
    /// A token per demand slot; one of kind zero is skipped.
    pub demands: &'a [[u8; DEMAND_FEATURES]],
    /// The context.
    pub context: &'a [u8; CONTEXT],
    /// The payments to score.
    pub candidates: &'a [Candidate],
}

/// The two scores of a payment.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Score {
    /// The monotone head.
    pub m: i32,
    /// The free head.
    pub f: i32,
}

/// The weights.
pub struct Net {
    pub(crate) width: usize,
    pub(crate) reads_planner: bool,
    pub(crate) class: Dense,
    pub(crate) demand: Dense,
    pub(crate) context: Dense,
    pub(crate) rounds: Vec<(Dense, Dense)>,
    pub(crate) candidate: Dense,
    pub(crate) free: Dense,
    pub(crate) free_score: Dense,
    pub(crate) weigh_demand: Dense,
    pub(crate) weigh_board: Dense,
}

pub(crate) struct Reader<'a>(pub(crate) &'a [u8]);

impl Reader<'_> {
    pub(crate) fn take(&mut self, len: usize) -> Result<&[u8], Error> {
        if self.0.len() < len {
            return Err(Error::Length);
        }
        let (head, tail) = self.0.split_at(len);
        self.0 = tail;
        Ok(head)
    }

    pub(crate) fn u32(&mut self) -> Result<usize, Error> {
        let bytes: [u8; 4] = self.take(4)?.try_into().map_err(|_| Error::Length)?;
        usize::try_from(u32::from_le_bytes(bytes)).map_err(|_| Error::Shape)
    }

    pub(crate) fn dense(&mut self, rows: usize, cols: usize) -> Result<Dense, Error> {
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
    /// Reads a `BMN2` weights file.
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
            free: reader.dense(width, width + F_FIELDS)?,
            free_score: reader.dense(1, width)?,
            weigh_demand: reader.dense(2, 3 * width)?,
            weigh_board: reader.dense(M_FIELDS, 2 * width)?,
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

    fn pooled<'t>(&self, tokens: impl Iterator<Item = &'t Vec<i32>>) -> Vec<i32> {
        pool(self.width, tokens)
    }

    /// Both scores of each of `at.candidates`, in order.
    #[must_use]
    #[allow(
        clippy::too_many_lines,
        reason = "One forward pass read top to bottom, as the trainer's repeats it"
    )]
    pub fn scores(&self, at: &Situation<'_>) -> Vec<Score> {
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
        // Demand tokens by slot; an empty slot has none.
        let mut demands: Vec<Option<Vec<i32>>> = (0..DEMANDS)
            .map(|slot| {
                at.demands
                    .get(slot)
                    .filter(|token| token[0] > 0)
                    .map(|token| embed(&self.demand, token, &DEMAND_SCALE))
            })
            .collect();
        let context = embed(&self.context, at.context, &CONTEXT_SCALE);

        let mut joined = vec![0; 3 * d];
        joined[2 * d..].copy_from_slice(&context);
        for (class_layer, demand_layer) in &self.rounds {
            let class_pool = self.pooled(classes.iter());
            let demand_pool = self.pooled(demands.iter().flatten());
            joined[d..2 * d].copy_from_slice(&demand_pool);
            for token in &mut classes {
                joined[..d].copy_from_slice(token);
                class_layer.activate(&joined, token);
            }
            joined[d..2 * d].copy_from_slice(&class_pool);
            for token in demands.iter_mut().flatten() {
                joined[..d].copy_from_slice(token);
                demand_layer.activate(&joined, token);
            }
        }
        let demand_pool = self.pooled(demands.iter().flatten());

        // The weights of M: a pair for each demand slot, six for the board.
        let mut weights = [(0_i32, 0_i32); DEMANDS];
        let mut beside = vec![0; 3 * d];
        beside[d..2 * d].copy_from_slice(&demand_pool);
        beside[2 * d..].copy_from_slice(&context);
        for (slot, token) in demands.iter().enumerate() {
            if let Some(token) = token {
                beside[..d].copy_from_slice(token);
                let mut out = [0; 2];
                self.weigh_demand.activate(&beside, &mut out);
                weights[slot] = (out[0], out[1]);
            }
        }
        let mut board_in = vec![0; 2 * d];
        board_in[..d].copy_from_slice(&demand_pool);
        board_in[d..].copy_from_slice(&context);
        let mut board = [0; M_FIELDS];
        self.weigh_board.activate(&board_in, &mut board);

        let mut wide = vec![0; 4 * d + 3];
        wide[2 * d..3 * d].copy_from_slice(&demand_pool);
        wide[3 * d..4 * d].copy_from_slice(&context);
        let mut hidden = vec![0; d];
        let mut free_in = vec![0; d + F_FIELDS];
        let mut free_hidden = vec![0; d];
        let mut free_out = [0];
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
                wide[4 * d] = input(candidate.taps, CANDIDATE_SCALE[0]);
                wide[4 * d + 1] = input(candidate.priced, CANDIDATE_SCALE[1]);
                wide[4 * d + 2] = input(
                    u8::from(candidate.planner && self.reads_planner),
                    CANDIDATE_SCALE[2],
                );
                self.candidate.activate(&wide, &mut hidden);

                // Head F.
                free_in[..d].copy_from_slice(&hidden);
                let mut next = d;
                for slot in 1..DEMANDS {
                    free_in[next] = i32::from(candidate.pay >> slot & 1) * BIT_SCALE;
                    next += 1;
                }
                for index in 0..PAIRS {
                    free_in[next] = i32::from(candidate.pair >> index & 1 == 1) * BIT_SCALE;
                    next += 1;
                }
                free_in[next] = input(candidate.creatures, CANDIDATE_SCALE[3]);
                free_in[next + 1] = input(candidate.power, CANDIDATE_SCALE[4]);
                free_in[next + 2] = signed_input(candidate.life, CANDIDATE_SCALE[5]);
                free_in[next + 3] = signed_input(candidate.permanents, CANDIDATE_SCALE[6]);
                self.free.activate(&free_in, &mut free_hidden);
                self.free_score.sums(&free_hidden, &mut free_out);

                // Head M.
                let mut m = 0_i32;
                for (slot, weight) in weights.iter().enumerate().skip(1) {
                    let bit = i32::from(candidate.pay >> slot & 1);
                    m = m.wrapping_add(bit * (weight.0 + 1));
                }
                let mut index = 0;
                for a in 0..PAIR_CARDS {
                    for b in a + 1..PAIR_CARDS {
                        let bit = i32::from(candidate.pair >> index & 1 == 1);
                        let weight = ((weights[a + 1].1 + weights[b + 1].1 + 1) >> 1) + 1;
                        m = m.wrapping_add(bit * weight);
                        index += 1;
                    }
                }
                let fields = [
                    i32::from(candidate.creatures),
                    i32::from(candidate.power),
                    signed(candidate.life),
                    signed(candidate.permanents),
                    -i32::from(candidate.taps),
                    -i32::from(candidate.priced),
                ];
                for (weight, value) in board.iter().zip(fields) {
                    m = m.wrapping_add((weight + 1).wrapping_mul(value));
                }
                Score { m, f: free_out[0] }
            })
            .collect()
    }

    /// The lexicographic pick among `scores`: the greatest M, then the
    /// greatest F, the first of equals; `None` for no candidate.
    #[must_use]
    pub fn pick(scores: &[Score]) -> Option<usize> {
        let top = scores.iter().map(|score| score.m).max()?;
        let mut best: Option<usize> = None;
        for (at, score) in scores.iter().enumerate() {
            if score.m == top && best.is_none_or(|best| score.f > scores[best].f) {
                best = Some(at);
            }
        }
        best
    }

    /// The scores of a row's candidates, in slot order, with `None` for an
    /// empty slot; `None` when `row` is not a row.
    #[must_use]
    pub fn row_scores(&self, row: &[u8]) -> Option<Vec<Option<Score>>> {
        let (slots, scores) = self.row_scored(row)?;
        Some(
            slots
                .into_iter()
                .map(|at| at.map(|at| scores[at]))
                .collect(),
        )
    }

    /// The slot of the row's pick, and every present candidate's scores, by
    /// slot; `None` when `row` is not a row or holds no candidate.
    #[must_use]
    pub fn row_pick(&self, row: &[u8]) -> Option<(usize, Vec<Option<Score>>)> {
        let (slots, scores) = self.row_scored(row)?;
        let best = Self::pick(&scores)?;
        let slot = slots.iter().position(|&at| at == Some(best))?;
        Some((
            slot,
            slots
                .into_iter()
                .map(|at| at.map(|at| scores[at]))
                .collect(),
        ))
    }

    fn row_scored(&self, row: &[u8]) -> Option<(Vec<Option<usize>>, Vec<Score>)> {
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
            if bytes[at::FLAGS] & FLAG_PRESENT == 0 {
                continue;
            }
            slots[slot] = Some(candidates.len());
            candidates.push(Candidate::of(bytes));
        }
        let scores = self.scores(&Situation {
            classes: &classes,
            demands: &demands,
            context,
            candidates: &candidates,
        });
        Some((slots, scores))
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
        assert_eq!(clamp(-65, 7), 0);
    }

    #[test]
    fn a_file_must_be_whole_and_of_this_format() {
        assert_eq!(Net::from_bytes(b"nope").err(), Some(Error::NotThisFormat));
        let mut head = MAGIC.to_vec();
        head.extend_from_slice(&1_u32.to_le_bytes());
        head.extend_from_slice(&8_u32.to_le_bytes());
        head.extend_from_slice(&1_u32.to_le_bytes());
        head.extend_from_slice(&0_u32.to_le_bytes());
        assert_eq!(Net::from_bytes(&head).err(), Some(Error::Length));
    }

    #[test]
    fn the_pick_is_the_best_f_among_the_exact_best_m_and_the_first_of_equals() {
        let s = |m, f| Score { m, f };
        assert_eq!(Net::pick(&[]), None);
        assert_eq!(
            Net::pick(&[s(1, 9), s(3, 0), s(3, 5), s(3, 5), s(2, 99)]),
            Some(2)
        );
        assert_eq!(Net::pick(&[s(3, 5), s(3, 5)]), Some(0));
    }
}
