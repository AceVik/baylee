//! The version 3 net (`BMN3`): the v2 net that reads what the spell does once
//! it has resolved (`shape3`).
//!
//! **Arithmetic and layers** are those of [`net2`] (its module comment is the
//! definition); this module lists only what differs, in the file's order:
//!
//! 1. the class token has 25 inputs (`d ← 25`): the 24 of v2 and the
//!    **amount after**, what one untapped member pours once the spell has
//!    resolved ([`shape3::amounts_after`]);
//! 2. the context has 28 (`d ← 28`): the 24 of v2 (the format byte among
//!    them) and a one-hot of **where the spell is cast from**, four features
//!    for the command zone, the graveyard, exile and the rest, all zero for
//!    the hand ([`shape3::context_of`]);
//! 3. head **F** reads `d ← d + 50`: the pay bits (the static ones **after**
//!    the resolution, [`shape3::Inputs::pay`]), the pair bits, creatures,
//!    power, life, permanents and the three new fields, mana left, riders, and
//!    mana later;
//! 4. head **M** weighs eight board fields (`8 ← 2d`) where v2 weighed six. In
//!    the order `creatures, power, life, permanents, left, -priced, riders,
//!    future`: mana left **replaces `-taps`**, and riders and mana later join.
//!    Every weight is at least one and every field is "more is better", so
//!    the monotonicity of v2 holds field by field: a candidate whose vector
//!    dominates another's in these fields, the pay bits and the pair bits
//!    scores strictly more in M.
//!
//! Layers 3 (the candidate layer, `d ← 4d + 3`: taps, priced taps and the
//! planner flag are still F's scalars) and the rounds are the v2 ones.
//!
//! **File** (`BMN3`, little-endian `u32`s): the magic, the format version
//! ([`VERSION`], 3: a v2 reader refuses the magic, this reader refuses `BMN2`),
//! `d`, `R`, flags ([`FLAG_READS_PLANNER`], [`FLAG_CENSUS_INPUTS`]), then the
//! layers as in v2.
//!
//! **Where the inputs come from.** A net trained on the resolved fork's
//! answers (`FLAG_CENSUS_INPUTS`) reads them off a v3 row
//! ([`shape3::census_inputs`]); one trained on what the client can compute
//! reads the static ones ([`shape3::serve_inputs`]). [`Net::row_scores`]
//! picks by the flag. The Engine passes [`Candidate`]s of its own and so
//! always feeds the serve inputs.
use crate::net2::{Dense, Error, MOST_ROUNDS, Reader, Score, WIDEST, clamp, input, signed_input};
use crate::shape2::{
    BIT_SCALE, CANDIDATE_BYTES, CANDIDATE_SCALE, CANDIDATES, CLASSES, CONTEXT, DEMAND_FEATURES,
    DEMAND_SCALE, DEMANDS, FLAG_PLANNER, FLAG_PRESENT, OFFSETS, PAIR_CARDS, PAIRS, at, signed,
    u32_at,
};
use crate::shape3::{
    self, CLASS_FEATURES3, CLASS_SCALE3, CONTEXT_SCALE3, CONTEXT3, FUTURE_SCALE, Inputs,
    LEFT_SCALE, RIDERS_SCALE, ROW_BYTES, extra as slot_at,
};

const MAGIC: &[u8; 4] = b"BMN3";
/// The format version in the file.
pub const VERSION: usize = 3;
/// File flag: the net is told which candidate is the planner's own.
pub const FLAG_READS_PLANNER: usize = 1;
/// File flag: the net was trained on the resolved fork's answers for mana
/// left, riders and mana later, not on the static ones.
pub const FLAG_CENSUS_INPUTS: usize = 2;
/// Inputs of head F beside the hidden layer: pay bits, pair bits, seven fields.
pub const F_FIELDS: usize = (DEMANDS - 1) + PAIRS + 7;
/// Board fields of head M.
pub const M_FIELDS: usize = 8;

/// One legal payment, as a v3 net reads it.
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
    /// Bit `s`: demand slot `s` stays payable after the resolution.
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
    /// Mana left once the spell has resolved.
    pub left: u8,
    /// Riders gained.
    pub riders: u8,
    /// Mana later.
    pub future: u8,
}

impl Candidate {
    /// The candidate of a v3 row's slot: its v2 bytes, and `inputs` for the
    /// fields v3 adds (see [`shape3::serve_inputs`], [`shape3::census_inputs`]).
    #[must_use]
    pub fn of(bytes: &[u8], inputs: Inputs) -> Self {
        let mut used = [0; CLASSES];
        used.copy_from_slice(&bytes[..CLASSES]);
        Self {
            used,
            taps: bytes[at::TAPS],
            priced: bytes[at::PRICED],
            planner: bytes[at::FLAGS] & FLAG_PLANNER != 0,
            pay: inputs.pay,
            pair: u32_at(bytes, at::PAIR),
            creatures: bytes[at::CREATURES],
            power: bytes[at::POWER],
            life: bytes[at::LIFE],
            permanents: bytes[at::PERMANENTS],
            left: inputs.left,
            riders: inputs.riders,
            future: inputs.future,
        }
    }
}

/// One payment situation: the tokens of `shape3`, and the legal payments.
#[derive(Clone, Copy, Debug)]
pub struct Situation<'a> {
    /// A token per class of mana permanents; one with no member is skipped.
    pub classes: &'a [[u8; CLASS_FEATURES3]],
    /// A token per demand slot; one of kind zero is skipped.
    pub demands: &'a [[u8; DEMAND_FEATURES]],
    /// The context.
    pub context: &'a [u8; CONTEXT3],
    /// The payments to score.
    pub candidates: &'a [Candidate],
}

/// The weights.
pub struct Net {
    pub(crate) width: usize,
    pub(crate) reads_planner: bool,
    pub(crate) census_inputs: bool,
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

/// The board fields of head M, in the order of its weights.
#[must_use]
pub fn board_fields(candidate: &Candidate) -> [i32; M_FIELDS] {
    [
        i32::from(candidate.creatures),
        i32::from(candidate.power),
        signed(candidate.life),
        signed(candidate.permanents),
        i32::from(candidate.left),
        -i32::from(candidate.priced),
        i32::from(candidate.riders),
        i32::from(candidate.future),
    ]
}

impl Net {
    /// Reads a `BMN3` weights file.
    ///
    /// # Errors
    /// When `bytes` is not one (a `BMN2` file is not), or its layers do not
    /// fit the net it declares.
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
            census_inputs: flags & FLAG_CENSUS_INPUTS != 0,
            class: reader.dense(width, CLASS_FEATURES3)?,
            demand: reader.dense(width, DEMAND_FEATURES)?,
            context: reader.dense(width, CONTEXT3)?,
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

    /// Whether the net was trained on the resolved fork's answers (see the module comment).
    #[must_use]
    pub const fn census_inputs(&self) -> bool {
        self.census_inputs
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
            .map(|&(slot, _)| embed(&self.class, &at.classes[slot], &CLASS_SCALE3))
            .collect();
        let mut demands: Vec<Option<Vec<i32>>> = (0..DEMANDS)
            .map(|slot| {
                at.demands
                    .get(slot)
                    .filter(|token| token[0] > 0)
                    .map(|token| embed(&self.demand, token, &DEMAND_SCALE))
            })
            .collect();
        let context = embed(&self.context, at.context, &CONTEXT_SCALE3);

        let mut joined = vec![0; 3 * d];
        joined[2 * d..].copy_from_slice(&context);
        for (class_layer, demand_layer) in &self.rounds {
            let class_pool = crate::net2::pool(d, classes.iter());
            let demand_pool = crate::net2::pool(d, demands.iter().flatten());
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
        let demand_pool = crate::net2::pool(d, demands.iter().flatten());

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
                free_in[next + 4] = input(candidate.left, LEFT_SCALE);
                free_in[next + 5] = input(candidate.riders, RIDERS_SCALE);
                free_in[next + 6] = input(candidate.future, FUTURE_SCALE);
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
                for (weight, value) in board.iter().zip(board_fields(candidate)) {
                    m = m.wrapping_add((weight + 1).wrapping_mul(value));
                }
                Score { m, f: free_out[0] }
            })
            .collect()
    }

    /// The scores of a v3 row's candidates, in slot order, with `None` for an
    /// empty slot; `None` when `row` is not a v3 row. The inputs v3 adds are
    /// the census ones for a net trained on them and the serve ones otherwise.
    #[must_use]
    pub fn row_scores(&self, row: &[u8]) -> Option<Vec<Option<Score>>> {
        self.row_scores_with(row, self.census_inputs)
    }

    /// [`Net::row_scores`] with the inputs chosen by the caller (`census`: the
    /// fork's answers where the row has them), to measure the gap between the two.
    #[must_use]
    pub fn row_scores_with(&self, row: &[u8], census: bool) -> Option<Vec<Option<Score>>> {
        let parts = RowParts::read(row, census)?;
        let scores = self.scores(&parts.situation());
        Some(
            parts
                .slots
                .iter()
                .map(|slot| slot.map(|at| scores[at]))
                .collect(),
        )
    }

    /// The slot of the row's pick and every present candidate's scores by
    /// slot; `None` when `row` is not a v3 row or holds no candidate.
    #[must_use]
    pub fn row_pick(&self, row: &[u8], census: bool) -> Option<(usize, Vec<Option<Score>>)> {
        let scores = self.row_scores_with(row, census)?;
        let flat: Vec<Score> = scores.iter().flatten().copied().collect();
        let best = crate::net2::Net::pick(&flat)?;
        let slot = scores
            .iter()
            .enumerate()
            .filter(|(_, score)| score.is_some())
            .nth(best)?
            .0;
        Some((slot, scores))
    }
}

/// A v3 row taken apart: what [`Net::scores`] reads.
pub struct RowParts {
    classes: Vec<[u8; CLASS_FEATURES3]>,
    demands: Vec<[u8; DEMAND_FEATURES]>,
    context: [u8; CONTEXT3],
    candidates: Vec<Candidate>,
    /// For each row slot, the index of its candidate.
    pub slots: Vec<Option<usize>>,
}

impl RowParts {
    /// Takes `row` apart with the census or the serve inputs; `None` when it is not a v3 row.
    #[must_use]
    pub fn read(row: &[u8], census: bool) -> Option<Self> {
        if row.len() != ROW_BYTES {
            return None;
        }
        let after = shape3::amounts_after(row);
        let classes = row[OFFSETS[0]..OFFSETS[1]]
            .as_chunks::<{ crate::shape2::CLASS_FEATURES }>()
            .0
            .iter()
            .zip(after)
            .map(|(token, &after)| shape3::class_token(token, after))
            .collect();
        let demands = row[OFFSETS[1]..OFFSETS[2]]
            .as_chunks::<DEMAND_FEATURES>()
            .0
            .to_vec();
        let v2_context: &[u8; CONTEXT] = row[OFFSETS[2]..OFFSETS[3]].try_into().ok()?;
        let context = shape3::context_of(v2_context, shape3::source(row));
        let fallback = shape3::fell_back(row);
        let mut slots = vec![None; CANDIDATES];
        let mut candidates = Vec::new();
        for (slot, slot_slot) in slots.iter_mut().enumerate() {
            let (bytes, extra) = shape3::slot(row, slot);
            if bytes[at::FLAGS] & FLAG_PRESENT == 0 {
                continue;
            }
            let inputs = if census {
                shape3::census_inputs(extra, fallback)
            } else {
                shape3::serve_inputs(extra)
            };
            *slot_slot = Some(candidates.len());
            candidates.push(Candidate::of(bytes, inputs));
        }
        const {
            assert!(slot_at::FUTURE < shape3::EXTRA_BYTES && CANDIDATE_BYTES == 57);
        }
        Some(Self {
            classes,
            demands,
            context,
            candidates,
            slots,
        })
    }

    /// The row as the net reads it.
    #[must_use]
    pub fn situation(&self) -> Situation<'_> {
        Situation {
            classes: &self.classes,
            demands: &self.demands,
            context: &self.context,
            candidates: &self.candidates,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_v2_file_is_not_a_v3_net_and_the_other_way_round() {
        let v2 = include_bytes!("../tests/data/v2/net.bmn");
        assert_eq!(Net::from_bytes(v2).err(), Some(Error::NotThisFormat));
        let mut v3 = MAGIC.to_vec();
        v3.extend_from_slice(&3_u32.to_le_bytes());
        assert_eq!(
            crate::net2::Net::from_bytes(&v3).err(),
            Some(Error::NotThisFormat)
        );
    }

    #[test]
    fn the_board_has_eight_fields_with_mana_left_in_the_place_of_the_taps() {
        let mut candidate = Candidate::of(&[0; CANDIDATE_BYTES], Inputs::default());
        candidate.left = 5;
        candidate.riders = 1;
        candidate.future = 9;
        candidate.priced = 2;
        let fields = board_fields(&candidate);
        assert_eq!(fields.len(), M_FIELDS);
        assert_eq!(fields[4], 5);
        assert_eq!(fields[5], -2);
        assert_eq!(fields[6..], [1, 9]);
    }

    #[test]
    fn the_context_one_hot_leaves_the_hand_at_zero() {
        let context = [3; CONTEXT];
        assert_eq!(
            shape3::context_of(&context, shape3::from::HAND)[CONTEXT..],
            [0; 4]
        );
        assert_eq!(
            shape3::context_of(&context, shape3::from::COMMAND)[CONTEXT..],
            [1, 0, 0, 0]
        );
        assert_eq!(
            shape3::context_of(&context, shape3::from::OTHER)[CONTEXT..],
            [0, 0, 0, 1]
        );
    }
}
