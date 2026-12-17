//! What the Mana-AI and the heuristic said beside each other: counts of
//! every decision, and a few of the situations where they parted, in a form
//! small enough to send home and complete enough to train on.
//!
//! Nothing here names a player, an account, a game or an object of one: a
//! sample is the net's own input (the tokens of `baylee_mana_net::shape2`),
//! the scores, the two picks, the model that scored and the card being paid
//! for by its catalogue index. Whoever sends it says which game and seat it
//! belongs to, as the mana stream does already.
//!
//! **Sample** ([`SAMPLE_MAGIC`], little-endian):
//!
//! | Bytes | Holds |
//! |---|---|
//! | 4 | `MCS1` |
//! | 8 | the model's checksum |
//! | 4 | the card paid for, by catalogue index |
//! | 1 × 8 | format, seats, classes `c`, demands `d`, candidates `k`, the net's pick, the heuristic's, which was played (0 net, 1 heuristic) |
//! | 24 | the context |
//! | `c` × 25 | the row slot of a class, then its token |
//! | `d` × 25 | the row slot of a demand, then its token |
//! | `k` × 45 | a candidate's input bytes, as a row has them |
//! | `k` × 8 | its scores: M, F |
//!
//! [`Sample::row`] writes the row back (label bytes zero), so a sample goes
//! through every tool a shard row goes through.

use baylee_mana_net::model::ModelId;
use baylee_mana_net::net2::{Candidate, Score};
use baylee_mana_net::shape2::{
    CANDIDATE_BYTES, CANDIDATES, CLASS_FEATURES, CLASSES, CONTEXT, DEMAND_FEATURES, DEMANDS,
    FLAG_PLANNER, FLAG_PRESENT, OFFSETS, ROW_BYTES, at,
};

/// The first bytes of a sample.
pub const SAMPLE_MAGIC: &[u8; 4] = b"MCS1";
/// A candidate's input bytes: a row's candidate up to its labels.
pub const INPUT_BYTES: usize = at::LABEL_FLAGS;
/// Bytes of a sample's fixed head.
const HEAD: usize = 4 + 8 + 4 + 8 + CONTEXT;
/// The most bytes a sample has.
pub const SAMPLE_MOST: usize = HEAD
    + CLASSES * (1 + CLASS_FEATURES)
    + DEMANDS * (1 + DEMAND_FEATURES)
    + CANDIDATES * (INPUT_BYTES + 8);
/// Samples kept until someone takes them; the oldest goes first.
pub const SAMPLES_KEPT: usize = 32;

/// Why the heuristic's payment was played without the net being asked, or
/// in spite of its answer. Every one is counted ([`Counts::outside`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Outside {
    /// No model: none built in, or it failed its check.
    NoModel,
    /// The heuristic found no payment: there is nothing to compare, and the
    /// net is given no situation the heuristic cannot pay.
    NoHeuristicPlan,
    /// The spell is not cast from the hand.
    NotFromHand,
    /// It is cast another way than its own cost.
    NotNormalCast,
    /// Its cost has an `{X}`.
    VariableCost,
    /// The caller's price is not the one the net's inputs are read for.
    CostDiffers,
    /// More classes of mana permanents than a row holds.
    Classes,
    /// Nobody told the seat which format the game is played in.
    FormatUnknown,
    /// The heuristic taps a permanent no class holds.
    TapOutsideClasses,
    /// More multisets of taps than the search may visit.
    SearchCut,
    /// The static function finds no payment.
    NoPayment,
    /// The net's pick could not be made into taps: the planner found no plan
    /// over exactly its permanents.
    Unrealised,
}

impl Outside {
    /// Every reason, in the order of [`Counts::outside`].
    pub const ALL: [Self; 12] = [
        Self::NoModel,
        Self::NoHeuristicPlan,
        Self::NotFromHand,
        Self::NotNormalCast,
        Self::VariableCost,
        Self::CostDiffers,
        Self::Classes,
        Self::FormatUnknown,
        Self::TapOutsideClasses,
        Self::SearchCut,
        Self::NoPayment,
        Self::Unrealised,
    ];

    /// Its name, for a log and for the wire.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::NoModel => "no_model",
            Self::NoHeuristicPlan => "no_heuristic_plan",
            Self::NotFromHand => "not_from_hand",
            Self::NotNormalCast => "not_normal_cast",
            Self::VariableCost => "variable_cost",
            Self::CostDiffers => "cost_differs",
            Self::Classes => "classes",
            Self::FormatUnknown => "format_unknown",
            Self::TapOutsideClasses => "tap_outside_classes",
            Self::SearchCut => "search_cut",
            Self::NoPayment => "no_payment",
            Self::Unrealised => "unrealised",
        }
    }
}

/// How often what happened. Only ever added to; [`Ledger::take_counts`]
/// hands the sums out and starts again at zero.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Counts {
    /// Payments asked for.
    pub decisions: u32,
    /// Of them, those the net scored beside the heuristic.
    pub compared: u32,
    /// Compared, and the net picked another payment than the heuristic.
    pub disagreements: u32,
    /// Decisions the net's pick was played in.
    pub played_net: u32,
    /// Decisions the heuristic's was played in while the net was switched
    /// on: the fallbacks.
    pub fallbacks: u32,
    /// Why not, by [`Outside`]; counted whatever the switch says.
    pub outside: [u32; Outside::ALL.len()],
    /// Samples dropped because [`SAMPLES_KEPT`] were waiting.
    pub samples_dropped: u32,
    /// Samples not kept because the net is a v3 one, which has no sample
    /// format yet (see `Engine::keep_sample`); its disagreements are still
    /// counted in [`Self::disagreements`].
    pub samples_skipped: u32,
}

impl Counts {
    /// Whether nothing was counted.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// The count of one reason.
    #[must_use]
    pub const fn outside_of(&self, why: Outside) -> u32 {
        self.outside[why as usize]
    }
}

/// One situation the net and the heuristic parted in.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Sample(Vec<u8>);

/// What a sample is made of.
pub struct Parted<'a> {
    /// The model that scored.
    pub model: ModelId,
    /// The card paid for, by catalogue index.
    pub card: u32,
    /// The game's format, as the context has it.
    pub format: u8,
    /// Seats at the table.
    pub seats: u8,
    /// The present class tokens with their row slots.
    pub classes: &'a [(u8, [u8; CLASS_FEATURES])],
    /// The present demand tokens with their row slots.
    pub demands: &'a [(u8, [u8; DEMAND_FEATURES])],
    /// The context.
    pub context: &'a [u8; CONTEXT],
    /// The candidates scored.
    pub candidates: &'a [Candidate],
    /// Their scores.
    pub scores: &'a [Score],
    /// The net's pick among them.
    pub net: u8,
    /// The heuristic's.
    pub heuristic: u8,
    /// Whether the net's pick was played.
    pub played_net: bool,
}

/// A candidate's input bytes, as a row has them.
#[must_use]
pub fn input_bytes(candidate: &Candidate) -> [u8; INPUT_BYTES] {
    let mut out = [0; INPUT_BYTES];
    out[..CLASSES].copy_from_slice(&candidate.used);
    out[at::TAPS] = candidate.taps;
    out[at::PRICED] = candidate.priced;
    out[at::FLAGS] = FLAG_PRESENT | if candidate.planner { FLAG_PLANNER } else { 0 };
    out[at::PAY..at::PAY + 2].copy_from_slice(&candidate.pay.to_le_bytes());
    out[at::PAIR..at::PAIR + 4].copy_from_slice(&candidate.pair.to_le_bytes());
    out[at::CREATURES] = candidate.creatures;
    out[at::POWER] = candidate.power;
    out[at::LIFE] = candidate.life;
    out[at::PERMANENTS] = candidate.permanents;
    out
}

impl Sample {
    /// Writes a sample.
    #[must_use]
    pub fn of(parted: &Parted<'_>) -> Self {
        let (c, d, k) = (
            parted.classes.len().min(CLASSES),
            parted.demands.len().min(DEMANDS),
            parted.candidates.len().min(CANDIDATES),
        );
        let mut out = Vec::with_capacity(
            HEAD + c * (1 + CLASS_FEATURES) + d * (1 + DEMAND_FEATURES) + k * (INPUT_BYTES + 8),
        );
        out.extend_from_slice(SAMPLE_MAGIC);
        out.extend_from_slice(&parted.model.sum.to_le_bytes());
        out.extend_from_slice(&parted.card.to_le_bytes());
        out.extend_from_slice(&[
            parted.format,
            parted.seats,
            c as u8,
            d as u8,
            k as u8,
            parted.net,
            parted.heuristic,
            u8::from(!parted.played_net),
        ]);
        out.extend_from_slice(parted.context);
        for (slot, token) in &parted.classes[..c] {
            out.push(*slot);
            out.extend_from_slice(token);
        }
        for (slot, token) in &parted.demands[..d] {
            out.push(*slot);
            out.extend_from_slice(token);
        }
        for candidate in &parted.candidates[..k] {
            out.extend_from_slice(&input_bytes(candidate));
        }
        for score in &parted.scores[..k] {
            out.extend_from_slice(&score.m.to_le_bytes());
            out.extend_from_slice(&score.f.to_le_bytes());
        }
        Self(out)
    }

    /// The sample's bytes: what is sent.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.0
    }

    /// Takes received bytes as a sample when they have a sample's shape.
    #[must_use]
    pub fn read(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < HEAD || &bytes[..4] != SAMPLE_MAGIC {
            return None;
        }
        let (c, d, k) = (
            usize::from(bytes[18]),
            usize::from(bytes[19]),
            usize::from(bytes[20]),
        );
        let fits = c <= CLASSES
            && d <= DEMANDS
            && k <= CANDIDATES
            && bytes.len()
                == HEAD
                    + c * (1 + CLASS_FEATURES)
                    + d * (1 + DEMAND_FEATURES)
                    + k * (INPUT_BYTES + 8);
        fits.then(|| Self(bytes.to_vec()))
    }

    /// The checksum of the model that scored.
    #[must_use]
    pub fn model(&self) -> u64 {
        u64::from_le_bytes(self.0[4..12].try_into().unwrap_or([0; 8]))
    }

    /// The net's pick and the heuristic's, among the candidates in order.
    #[must_use]
    pub fn picks(&self) -> (u8, u8) {
        (self.0[21], self.0[22])
    }

    /// The sample as a row of `shape2`, the label bytes zero; `None` when a
    /// slot it names is no slot of a row.
    #[must_use]
    pub fn row(&self) -> Option<Vec<u8>> {
        let bytes = &self.0;
        let (c, d, k) = (
            usize::from(bytes[18]),
            usize::from(bytes[19]),
            usize::from(bytes[20]),
        );
        let mut row = vec![0; ROW_BYTES];
        row[OFFSETS[2]..OFFSETS[3]].copy_from_slice(&bytes[HEAD - CONTEXT..HEAD]);
        let mut next = HEAD;
        for _ in 0..c {
            let slot = usize::from(bytes[next]);
            if slot >= CLASSES {
                return None;
            }
            row[OFFSETS[0] + slot * CLASS_FEATURES..][..CLASS_FEATURES]
                .copy_from_slice(&bytes[next + 1..next + 1 + CLASS_FEATURES]);
            next += 1 + CLASS_FEATURES;
        }
        for _ in 0..d {
            let slot = usize::from(bytes[next]);
            if slot >= DEMANDS {
                return None;
            }
            row[OFFSETS[1] + slot * DEMAND_FEATURES..][..DEMAND_FEATURES]
                .copy_from_slice(&bytes[next + 1..next + 1 + DEMAND_FEATURES]);
            next += 1 + DEMAND_FEATURES;
        }
        for slot in 0..k {
            row[OFFSETS[3] + slot * CANDIDATE_BYTES..][..INPUT_BYTES]
                .copy_from_slice(&bytes[next..next + INPUT_BYTES]);
            next += INPUT_BYTES;
        }
        Some(row)
    }

    /// The scores the sample carries, by candidate.
    #[must_use]
    pub fn scores(&self) -> Vec<Score> {
        let k = usize::from(self.0[20]);
        self.0[self.0.len() - k * 8..]
            .as_chunks::<8>()
            .0
            .iter()
            .map(|bytes| Score {
                m: i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
                f: i32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]),
            })
            .collect()
    }
}

/// The counts and the samples waiting to be taken.
#[derive(Debug, Default)]
pub struct Ledger {
    counts: Counts,
    samples: std::collections::VecDeque<Sample>,
}

impl Ledger {
    /// The counts since they were last taken.
    #[must_use]
    pub const fn counts(&self) -> &Counts {
        &self.counts
    }

    pub(super) const fn counts_mut(&mut self) -> &mut Counts {
        &mut self.counts
    }

    pub(super) const fn outside(&mut self, why: Outside) {
        self.counts.outside[why as usize] += 1;
    }

    /// Keeps a sample; with [`SAMPLES_KEPT`] waiting, the oldest is dropped.
    pub(super) fn keep(&mut self, sample: Sample) {
        if self.samples.len() == SAMPLES_KEPT {
            self.samples.pop_front();
            self.counts.samples_dropped += 1;
        }
        self.samples.push_back(sample);
    }

    /// Samples waiting.
    #[must_use]
    pub fn waiting(&self) -> usize {
        self.samples.len()
    }

    /// Hands out the counts and starts them again at zero.
    pub fn take_counts(&mut self) -> Counts {
        core::mem::take(&mut self.counts)
    }

    /// Adds `counts` back: a sender whose batch was not taken returns them,
    /// so the next batch carries them.
    pub fn put_back(&mut self, counts: &Counts) {
        let own = &mut self.counts;
        own.decisions = own.decisions.saturating_add(counts.decisions);
        own.compared = own.compared.saturating_add(counts.compared);
        own.disagreements = own.disagreements.saturating_add(counts.disagreements);
        own.played_net = own.played_net.saturating_add(counts.played_net);
        own.fallbacks = own.fallbacks.saturating_add(counts.fallbacks);
        own.samples_dropped = own.samples_dropped.saturating_add(counts.samples_dropped);
        own.samples_skipped = own.samples_skipped.saturating_add(counts.samples_skipped);
        for (own, add) in own.outside.iter_mut().zip(counts.outside) {
            *own = own.saturating_add(add);
        }
    }

    /// Hands out at most `most` samples, the oldest first, whose bytes add up
    /// to at most `bytes`.
    pub fn take_samples(&mut self, most: usize, bytes: usize) -> Vec<Sample> {
        let mut out = Vec::new();
        let mut size = 0;
        while out.len() < most
            && let Some(next) = self.samples.front()
            && size + next.bytes().len() <= bytes
        {
            size += next.bytes().len();
            out.extend(self.samples.pop_front());
        }
        out
    }
}
