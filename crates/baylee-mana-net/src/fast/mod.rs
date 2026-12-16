//! The version 2 net as the client runs it: the same scores as
//! [`net2::Net::scores`](crate::net2::Net::scores), bit for bit, without an
//! allocation per decision and through the widest integer kernel the machine
//! has ([`kernel`]).
//!
//! [`crate::net2`] stays the definition; this module is that forward pass
//! reordered, and three things make it fast:
//!
//! 1. **Shared inputs are summed once.** A round's layer reads
//!    `[token | pooled other set | context]`, and the last two thirds are the
//!    same for every token: their part of the sum is worked out once and every
//!    token starts from it. The candidate layer's pooled demands and context,
//!    and the demand weights of head M, are hoisted the same way. A sum that
//!    wraps in `i32` may be made in any order, so the scores do not change.
//! 2. **Weights are packed at load** ([`kernel::Mat`]): rows padded to cache
//!    lines, four rows to a pass, activations kept as bytes.
//! 3. **Nothing is allocated per decision.** A [`Scratch`] holds every buffer
//!    a forward pass writes; it is sized once for a net's width.
//!
//! The few inputs that are no activation (a candidate's taps, its life and
//! permanents changes, which may be negative) are kept out of the kernels and
//! added one column at a time.

pub mod kernel;
pub mod v3;

use kernel::{Kernel, Mat, padded, rows4};

use crate::net2::{self, Candidate, Net, Score, Situation, clamp, input, signed_input};
use crate::shape2::{
    BIT_SCALE, CANDIDATE_SCALE, CANDIDATES, CLASS_FEATURES, CLASS_SCALE, CLASSES, CONTEXT,
    CONTEXT_SCALE, DEMAND_FEATURES, DEMAND_SCALE, DEMANDS, PAIR_CARDS, PAIRS, signed,
};

/// Pay and pair bits head F reads beside the hidden layer.
const BITS: usize = (DEMANDS - 1) + PAIRS;

/// A dense layer whose inputs are all activations.
struct Layer {
    mat: Mat,
    /// One bias per padded row.
    biases: Vec<i32>,
    shift: u32,
}

impl Layer {
    /// The columns `from..to` of `dense`.
    fn of(dense: &net2::Dense, from: usize, to: usize) -> Self {
        let rows = dense.biases.len();
        let mat = Mat::pack(rows, to - from, |row, col| {
            dense.weights[row * dense.cols + from + col]
        });
        let mut biases = dense.biases.clone();
        biases.resize(mat.padded_rows(), 0);
        Self {
            mat,
            biases,
            shift: dense.shift,
        }
    }

    /// The columns `from..to` with no bias: the part of a layer that is added
    /// to a sum another part began.
    fn beside(dense: &net2::Dense, from: usize, to: usize) -> Mat {
        Mat::pack(dense.biases.len(), to - from, |row, col| {
            dense.weights[row * dense.cols + from + col]
        })
    }
}

/// Single columns of a layer, widened: for the inputs that are no activation.
fn columns(dense: &net2::Dense, from: usize, count: usize) -> Vec<Vec<i32>> {
    (from..from + count)
        .map(|col| {
            (0..dense.biases.len())
                .map(|row| i32::from(dense.weights[row * dense.cols + col]))
                .collect()
        })
        .collect()
}

/// `acc[r] += column[r] · value`, wrapping.
#[inline]
fn add_column(acc: &mut [i32], column: &[i32], value: i32) {
    for (sum, &weight) in acc.iter_mut().zip(column) {
        *sum = sum.wrapping_add(weight.wrapping_mul(value));
    }
}

/// `out[i] = clamp((acc[i] + half) >> shift)`, as bytes.
#[inline]
fn activate(acc: &[i32], shift: u32, out: &mut [u8]) {
    for (byte, &sum) in out.iter_mut().zip(acc) {
        *byte = clamp(sum, shift) as u8;
    }
}

/// A round's layer for one set of tokens: its own third, and the two thirds
/// every token shares.
struct Round {
    own: Layer,
    shared: Mat,
}

impl Round {
    fn of(dense: &net2::Dense, d: usize) -> Self {
        Self {
            own: Layer::of(dense, 0, d),
            shared: Layer::beside(dense, d, 3 * d),
        }
    }
}

/// The weights, packed for the kernels.
pub struct PackedNet {
    width: usize,
    reads_planner: bool,
    class: Layer,
    demand: Layer,
    context: Layer,
    rounds: Vec<(Round, Round)>,
    /// The candidate layer's tapped and untapped halves.
    candidate: Layer,
    /// Its pooled demands and context.
    candidate_shared: Mat,
    /// Its taps, priced taps and planner flag.
    candidate_scalars: Vec<Vec<i32>>,
    /// Head F over the hidden layer and the pay and pair bits.
    free: Layer,
    /// Its creatures, power, life and permanents.
    free_scalars: Vec<Vec<i32>>,
    free_score: Layer,
    weigh_demand: Round,
    weigh_board: Layer,
}

/// Every buffer one forward pass writes, for one width.
pub struct Scratch {
    width: usize,
    /// A token's features as inputs, padded.
    features: Vec<u8>,
    /// Class tokens, `stride` bytes each, the present ones first.
    classes: Vec<u8>,
    /// Slot and member count of each present class.
    members: [(u8, u8); CLASSES],
    /// Demand tokens by slot.
    demands: Vec<u8>,
    present: [bool; DEMANDS],
    context: Vec<u8>,
    /// `[pooled set | context]`: what every token of a round shares.
    shared: Vec<u8>,
    pool: Vec<i32>,
    class_pool: Vec<u8>,
    demand_pool: Vec<u8>,
    base: Vec<i32>,
    acc: Vec<i32>,
    small: Vec<i32>,
    /// `[tapped | untapped]` of one candidate.
    halves: Vec<u8>,
    half_sums: Vec<i32>,
    /// `[hidden | pay bits | pair bits]` of one candidate.
    free_in: Vec<u8>,
    free_hidden: Vec<u8>,
    scores: Vec<Score>,
}

impl Scratch {
    /// Buffers for a net of `width`.
    #[must_use]
    pub fn new(width: usize) -> Self {
        let stride = padded(width);
        let rows = rows4(width).max(8);
        Self {
            width,
            features: vec![
                0;
                padded(
                    CLASS_FEATURES
                        .max(DEMAND_FEATURES)
                        .max(CONTEXT)
                        .max(crate::shape3::CLASS_FEATURES3)
                        .max(crate::shape3::CONTEXT3)
                )
            ],
            classes: vec![0; CLASSES * stride],
            members: [(0, 0); CLASSES],
            demands: vec![0; DEMANDS * stride],
            present: [false; DEMANDS],
            context: vec![0; stride],
            shared: vec![0; padded(2 * width)],
            pool: vec![0; width],
            class_pool: vec![0; width],
            demand_pool: vec![0; width],
            base: vec![0; rows],
            acc: vec![0; rows],
            small: vec![0; 8],
            halves: vec![0; padded(2 * width)],
            half_sums: vec![0; 2 * width],
            free_in: vec![0; padded(width + BITS)],
            free_hidden: vec![0; stride],
            scores: Vec::with_capacity(CANDIDATES),
        }
    }

    /// The width it was made for.
    #[must_use]
    pub const fn width(&self) -> usize {
        self.width
    }
}

/// The clamped mean of `count` tokens of `stride` bytes: `clamp((Σ + 4) >> 3)`.
#[inline]
fn pooled<'t>(tokens: impl Iterator<Item = &'t [u8]>, sums: &mut [i32], out: &mut [u8]) {
    sums.fill(0);
    for token in tokens {
        for (sum, &value) in sums.iter_mut().zip(token) {
            *sum += i32::from(value);
        }
    }
    activate(sums, 3, out);
}

impl PackedNet {
    /// Packs the weights of `net`.
    #[must_use]
    pub fn new(net: &Net) -> Self {
        let d = net.width;
        Self {
            width: d,
            reads_planner: net.reads_planner,
            class: Layer::of(&net.class, 0, CLASS_FEATURES),
            demand: Layer::of(&net.demand, 0, DEMAND_FEATURES),
            context: Layer::of(&net.context, 0, CONTEXT),
            rounds: net
                .rounds
                .iter()
                .map(|(class, demand)| (Round::of(class, d), Round::of(demand, d)))
                .collect(),
            candidate: Layer::of(&net.candidate, 0, 2 * d),
            candidate_shared: Layer::beside(&net.candidate, 2 * d, 4 * d),
            candidate_scalars: columns(&net.candidate, 4 * d, 3),
            free: Layer::of(&net.free, 0, d + BITS),
            free_scalars: columns(&net.free, d + BITS, 4),
            free_score: Layer::of(&net.free_score, 0, d),
            weigh_demand: Round::of(&net.weigh_demand, d),
            weigh_board: Layer::of(&net.weigh_board, 0, 2 * d),
        }
    }

    /// Reads and packs a `BMN2` weights file.
    ///
    /// # Errors
    /// As [`Net::from_bytes`].
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, net2::Error> {
        Net::from_bytes(bytes).map(|net| Self::new(&net))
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

    /// A token from its feature bytes.
    #[inline(always)]
    #[allow(clippy::inline_always, reason = "Inlined into the pass")]
    fn embed(
        layer: &Layer,
        kernel: Kernel,
        token: &[u8],
        scale: &[u8],
        features: &mut [u8],
        acc: &mut [i32],
        out: &mut [u8],
    ) {
        for ((slot, &byte), &scale) in features.iter_mut().zip(token).zip(scale) {
            *slot = input(byte, scale) as u8;
        }
        let acc = &mut acc[..layer.mat.padded_rows()];
        acc.copy_from_slice(&layer.biases);
        layer.mat.apply(kernel, features, acc);
        activate(acc, layer.shift, out);
    }

    /// Both scores of each of `at.candidates`, in order: exactly
    /// [`Net::scores`]. The slice is `scratch`'s and holds until its next use.
    /// Nothing is allocated while `at` has at most [`CANDIDATES`] candidates.
    ///
    /// # Panics
    /// When `scratch` was made for another width.
    #[allow(
        clippy::too_many_lines,
        reason = "One forward pass read top to bottom, as the definition is"
    )]
    pub fn scores<'s>(
        &self,
        kernel: Kernel,
        at: &Situation<'_>,
        scratch: &'s mut Scratch,
    ) -> &'s [Score] {
        assert_eq!(scratch.width, self.width, "a scratch of another width");
        // The whole pass is compiled once per instruction set, so the loops
        // around the kernel (activations, pools, a candidate's halves) are
        // vectorised with it and the kernel is inlined into them.
        match kernel.kind() {
            #[cfg(target_arch = "x86_64")]
            kernel::Kind::Avx2 => {
                // SAFETY: a `Kernel` of this kind exists only where AVX2 was
                // detected (`Kernel::get`).
                unsafe { self.scores_avx2(kernel, at, scratch) }
            }
            #[cfg(target_arch = "x86_64")]
            kernel::Kind::Avx512Vnni => {
                // SAFETY: a `Kernel` of this kind exists only where AVX2 and
                // AVX-512 VNNI and VL were detected (`Kernel::get`).
                unsafe { self.scores_vnni(kernel, at, scratch) }
            }
            #[cfg(target_arch = "aarch64")]
            kernel::Kind::NeonDot => {
                // SAFETY: a `Kernel` of this kind exists only where NEON and
                // the dot product were detected (`Kernel::get`).
                unsafe { self.scores_dot(kernel, at, scratch) }
            }
            _ => self.pass(kernel, at, scratch),
        }
    }

    /// # Safety
    /// AVX2 must be available.
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    unsafe fn scores_avx2<'s>(
        &self,
        kernel: Kernel,
        at: &Situation<'_>,
        scratch: &'s mut Scratch,
    ) -> &'s [Score] {
        self.pass(kernel, at, scratch)
    }

    /// # Safety
    /// AVX2 and AVX-512 VNNI and VL must be available.
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,avx512vnni,avx512vl")]
    unsafe fn scores_vnni<'s>(
        &self,
        kernel: Kernel,
        at: &Situation<'_>,
        scratch: &'s mut Scratch,
    ) -> &'s [Score] {
        self.pass(kernel, at, scratch)
    }

    /// # Safety
    /// NEON and the dot-product extension must be available.
    #[cfg(target_arch = "aarch64")]
    #[target_feature(enable = "neon,dotprod")]
    unsafe fn scores_dot<'s>(
        &self,
        kernel: Kernel,
        at: &Situation<'_>,
        scratch: &'s mut Scratch,
    ) -> &'s [Score] {
        self.pass(kernel, at, scratch)
    }

    /// The forward pass, inlined into each of the entries above.
    #[inline(always)]
    #[allow(
        clippy::too_many_lines,
        clippy::inline_always,
        reason = "One forward pass read top to bottom, compiled once per instruction set"
    )]
    fn pass<'s>(
        &self,
        kernel: Kernel,
        at: &Situation<'_>,
        scratch: &'s mut Scratch,
    ) -> &'s [Score] {
        let d = self.width;
        let stride = padded(d);
        let s = scratch;

        // Tokens.
        let mut classes = 0;
        for (slot, token) in at.classes.iter().enumerate().take(CLASSES) {
            if token[0] == 0 {
                continue;
            }
            s.members[classes] = (slot as u8, token[0]);
            Self::embed(
                &self.class,
                kernel,
                token,
                &CLASS_SCALE,
                &mut s.features,
                &mut s.acc,
                &mut s.classes[classes * stride..][..d],
            );
            classes += 1;
        }
        for slot in 0..DEMANDS {
            let token = at.demands.get(slot).filter(|token| token[0] > 0);
            s.present[slot] = token.is_some();
            if let Some(token) = token {
                Self::embed(
                    &self.demand,
                    kernel,
                    token,
                    &DEMAND_SCALE,
                    &mut s.features,
                    &mut s.acc,
                    &mut s.demands[slot * stride..][..d],
                );
            }
        }
        Self::embed(
            &self.context,
            kernel,
            at.context,
            &CONTEXT_SCALE,
            &mut s.features,
            &mut s.acc,
            &mut s.context[..d],
        );
        s.shared[d..2 * d].copy_from_slice(&s.context[..d]);

        // Rounds: both pools from the tokens before the round.
        let present = s.present;
        for (class_round, demand_round) in &self.rounds {
            pooled(
                s.classes
                    .chunks_exact(stride)
                    .take(classes)
                    .map(|t| &t[..d]),
                &mut s.pool,
                &mut s.class_pool,
            );
            pooled(
                demand_tokens(&s.demands, &present, stride, d).iter(),
                &mut s.pool,
                &mut s.demand_pool,
            );

            s.shared[..d].copy_from_slice(&s.demand_pool);
            let rows = class_round.own.mat.padded_rows();
            s.base[..rows].copy_from_slice(&class_round.own.biases);
            class_round
                .shared
                .apply(kernel, &s.shared, &mut s.base[..rows]);
            for token in s.classes.chunks_exact_mut(stride).take(classes) {
                s.acc[..rows].copy_from_slice(&s.base[..rows]);
                class_round.own.mat.apply(kernel, token, &mut s.acc[..rows]);
                activate(&s.acc[..d], class_round.own.shift, &mut token[..d]);
            }

            s.shared[..d].copy_from_slice(&s.class_pool);
            let rows = demand_round.own.mat.padded_rows();
            s.base[..rows].copy_from_slice(&demand_round.own.biases);
            demand_round
                .shared
                .apply(kernel, &s.shared, &mut s.base[..rows]);
            for slot in 0..DEMANDS {
                if !present[slot] {
                    continue;
                }
                let token = &mut s.demands[slot * stride..][..stride];
                s.acc[..rows].copy_from_slice(&s.base[..rows]);
                demand_round
                    .own
                    .mat
                    .apply(kernel, token, &mut s.acc[..rows]);
                activate(&s.acc[..d], demand_round.own.shift, &mut token[..d]);
            }
        }
        pooled(
            demand_tokens(&s.demands, &present, stride, d).iter(),
            &mut s.pool,
            &mut s.demand_pool,
        );
        // From here on every layer shares `[pooled demands | context]`.
        s.shared[..d].copy_from_slice(&s.demand_pool);

        // The weights of M: a pair for each demand slot, six for the board.
        let mut weights = [(0_i32, 0_i32); DEMANDS];
        let own = &self.weigh_demand.own;
        let mut pair_base = [0_i32; 4];
        pair_base[..own.mat.padded_rows()].copy_from_slice(&own.biases);
        self.weigh_demand
            .shared
            .apply(kernel, &s.shared, &mut pair_base[..own.mat.padded_rows()]);
        for slot in 0..DEMANDS {
            if !present[slot] {
                continue;
            }
            let mut out = pair_base;
            own.mat.apply(
                kernel,
                &s.demands[slot * stride..][..stride],
                &mut out[..own.mat.padded_rows()],
            );
            weights[slot] = (clamp(out[0], own.shift), clamp(out[1], own.shift));
        }
        let board_layer = &self.weigh_board;
        s.small[..board_layer.mat.padded_rows()].copy_from_slice(&board_layer.biases);
        board_layer.mat.apply(
            kernel,
            &s.shared,
            &mut s.small[..board_layer.mat.padded_rows()],
        );
        let mut board = [0_i32; net2::M_FIELDS];
        for (weight, &sum) in board.iter_mut().zip(&s.small) {
            *weight = clamp(sum, board_layer.shift);
        }
        // The weight of each pair of the first eight cards.
        let mut pair_weights = [0_i32; PAIRS];
        let mut index = 0;
        for a in 0..PAIR_CARDS {
            for b in a + 1..PAIR_CARDS {
                pair_weights[index] = ((weights[a + 1].1 + weights[b + 1].1 + 1) >> 1) + 1;
                index += 1;
            }
        }

        // Candidates: the shared part of their layer once.
        let rows = self.candidate.mat.padded_rows();
        s.base[..rows].copy_from_slice(&self.candidate.biases);
        self.candidate_shared
            .apply(kernel, &s.shared, &mut s.base[..rows]);
        s.scores.clear();
        for candidate in at.candidates {
            let score = self.score(
                kernel,
                candidate,
                classes,
                &weights,
                &pair_weights,
                &board,
                s,
            );
            s.scores.push(score);
        }
        &s.scores
    }

    /// One candidate's scores, the tokens and the shared sums being in `s`.
    #[inline(always)]
    #[allow(
        clippy::too_many_arguments,
        clippy::inline_always,
        reason = "One candidate's whole context, inlined into the pass"
    )]
    fn score(
        &self,
        kernel: Kernel,
        candidate: &Candidate,
        classes: usize,
        weights: &[(i32, i32); DEMANDS],
        pair_weights: &[i32; PAIRS],
        board: &[i32; net2::M_FIELDS],
        s: &mut Scratch,
    ) -> Score {
        let d = self.width;
        let stride = padded(d);
        // The tapped and untapped halves: counts times class tokens.
        s.half_sums.fill(0);
        let (tapped, untapped) = s.half_sums.split_at_mut(d);
        for (&(slot, count), token) in s.members[..classes]
            .iter()
            .zip(s.classes.chunks_exact(stride))
        {
            let used = i32::from(candidate.used[usize::from(slot)]);
            let left = (i32::from(count) - used).max(0);
            for ((tapped, untapped), &value) in
                tapped.iter_mut().zip(untapped.iter_mut()).zip(&token[..d])
            {
                *tapped += used * i32::from(value);
                *untapped += left * i32::from(value);
            }
        }
        activate(&s.half_sums, 2, &mut s.halves[..2 * d]);

        let rows = self.candidate.mat.padded_rows();
        s.acc[..rows].copy_from_slice(&s.base[..rows]);
        self.candidate
            .mat
            .apply(kernel, &s.halves, &mut s.acc[..rows]);
        let scalars = [
            input(candidate.taps, CANDIDATE_SCALE[0]),
            input(candidate.priced, CANDIDATE_SCALE[1]),
            input(
                u8::from(candidate.planner && self.reads_planner),
                CANDIDATE_SCALE[2],
            ),
        ];
        for (column, value) in self.candidate_scalars.iter().zip(scalars) {
            add_column(&mut s.acc[..d], column, value);
        }
        // The hidden layer is the head of F's input.
        activate(&s.acc[..d], self.candidate.shift, &mut s.free_in[..d]);

        // Head F.
        let bit = BIT_SCALE as u8;
        for slot in 1..DEMANDS {
            s.free_in[d + slot - 1] = (candidate.pay >> slot & 1) as u8 * bit;
        }
        for index in 0..PAIRS {
            s.free_in[d + DEMANDS - 1 + index] = (candidate.pair >> index & 1) as u8 * bit;
        }
        let rows = self.free.mat.padded_rows();
        s.acc[..rows].copy_from_slice(&self.free.biases);
        self.free.mat.apply(kernel, &s.free_in, &mut s.acc[..rows]);
        let fields = [
            input(candidate.creatures, CANDIDATE_SCALE[3]),
            input(candidate.power, CANDIDATE_SCALE[4]),
            signed_input(candidate.life, CANDIDATE_SCALE[5]),
            signed_input(candidate.permanents, CANDIDATE_SCALE[6]),
        ];
        for (column, value) in self.free_scalars.iter().zip(fields) {
            add_column(&mut s.acc[..d], column, value);
        }
        activate(&s.acc[..d], self.free.shift, &mut s.free_hidden[..d]);
        let mut f = [0_i32; 4];
        f[..self.free_score.mat.padded_rows()].copy_from_slice(&self.free_score.biases);
        self.free_score.mat.apply(
            kernel,
            &s.free_hidden,
            &mut f[..self.free_score.mat.padded_rows()],
        );

        // Head M.
        let mut m = 0_i32;
        for (slot, weight) in weights.iter().enumerate().skip(1) {
            let bit = i32::from(candidate.pay >> slot & 1);
            m = m.wrapping_add(bit * (weight.0 + 1));
        }
        for (index, weight) in pair_weights.iter().enumerate() {
            m = m.wrapping_add(i32::from(candidate.pair >> index & 1 == 1) * weight);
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
        Score { m, f: f[0] }
    }
}

/// The present demand tokens of `demands`, by slot.
fn demand_tokens<'t>(
    demands: &'t [u8],
    present: &[bool; DEMANDS],
    stride: usize,
    d: usize,
) -> DemandTokens<'t> {
    (0..DEMANDS)
        .filter(|&slot| present[slot])
        .map(|slot| &demands[slot * stride..][..d])
        .collect()
}

/// The present demand tokens of a situation: at most [`DEMANDS`] slices, on
/// the stack.
struct DemandTokens<'t> {
    tokens: [&'t [u8]; DEMANDS],
    len: usize,
}

impl<'t> FromIterator<&'t [u8]> for DemandTokens<'t> {
    fn from_iter<I: IntoIterator<Item = &'t [u8]>>(iter: I) -> Self {
        let mut out = Self {
            tokens: [&[]; DEMANDS],
            len: 0,
        };
        for token in iter.into_iter().take(DEMANDS) {
            out.tokens[out.len] = token;
            out.len += 1;
        }
        out
    }
}

impl<'t> DemandTokens<'t> {
    fn iter(&self) -> impl Iterator<Item = &'t [u8]> + '_ {
        self.tokens[..self.len].iter().copied()
    }
}

/// A row of `shape2` taken apart on the stack: what [`PackedNet::scores`]
/// reads, without the vectors [`Net::row_scores`] builds.
pub struct Row {
    classes: [[u8; CLASS_FEATURES]; CLASSES],
    demands: [[u8; DEMAND_FEATURES]; DEMANDS],
    context: [u8; CONTEXT],
    candidates: [Candidate; CANDIDATES],
    /// The row slot of each present candidate.
    slots: [u8; CANDIDATES],
    len: usize,
}

impl Row {
    /// Takes `row` apart; `None` when it is not a row.
    #[must_use]
    pub fn read(row: &[u8]) -> Option<Self> {
        use crate::shape2::{CANDIDATE_BYTES, FLAG_PRESENT, OFFSETS, ROW_BYTES, at};
        if row.len() != ROW_BYTES {
            return None;
        }
        let mut out = Self {
            classes: [[0; CLASS_FEATURES]; CLASSES],
            demands: [[0; DEMAND_FEATURES]; DEMANDS],
            context: [0; CONTEXT],
            candidates: [Candidate::of(&[0; CANDIDATE_BYTES]); CANDIDATES],
            slots: [0; CANDIDATES],
            len: 0,
        };
        for (token, bytes) in out
            .classes
            .iter_mut()
            .zip(row[OFFSETS[0]..OFFSETS[1]].as_chunks::<CLASS_FEATURES>().0)
        {
            *token = *bytes;
        }
        for (token, bytes) in out
            .demands
            .iter_mut()
            .zip(row[OFFSETS[1]..OFFSETS[2]].as_chunks::<DEMAND_FEATURES>().0)
        {
            *token = *bytes;
        }
        out.context.copy_from_slice(&row[OFFSETS[2]..OFFSETS[3]]);
        for (slot, bytes) in row[OFFSETS[3]..]
            .as_chunks::<CANDIDATE_BYTES>()
            .0
            .iter()
            .enumerate()
        {
            if bytes[at::FLAGS] & FLAG_PRESENT != 0 {
                out.candidates[out.len] = Candidate::of(bytes);
                out.slots[out.len] = slot as u8;
                out.len += 1;
            }
        }
        Some(out)
    }

    /// The row as the net reads it.
    #[must_use]
    pub fn situation(&self) -> Situation<'_> {
        Situation {
            classes: &self.classes,
            demands: &self.demands,
            context: &self.context,
            candidates: &self.candidates[..self.len],
        }
    }

    /// The row slot of the `at`-th present candidate.
    #[must_use]
    pub fn slot(&self, at: usize) -> Option<usize> {
        self.slots[..self.len]
            .get(at)
            .map(|&slot| usize::from(slot))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The smoke check of the build: the first rows of the trainer's fixture
    /// through every kernel of this machine against the definition.
    #[test]
    fn the_packed_net_scores_fixture_rows_as_the_definition_does() {
        let bytes = include_bytes!("../../tests/data/v2/net.bmn");
        let rows = include_bytes!("../../tests/data/v2/rows.bin");
        let net = Net::from_bytes(bytes).unwrap();
        let packed = PackedNet::new(&net);
        let mut scratch = Scratch::new(packed.width());
        let mut seen = 0;
        for bytes in rows
            .as_chunks::<{ crate::shape2::ROW_BYTES }>()
            .0
            .iter()
            .take(200)
        {
            let row = Row::read(bytes).unwrap();
            let want = net.scores(&row.situation());
            for kernel in Kernel::available() {
                let got = packed.scores(kernel, &row.situation(), &mut scratch);
                assert_eq!(got, &want[..], "{}", kernel.kind().name());
            }
            seen += want.len();
        }
        assert!(seen > 400);
    }
}
