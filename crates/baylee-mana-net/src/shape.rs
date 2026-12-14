//! The fixed shape of one payment situation (`mana4-shard-v1`).
//!
//! A row is [`ROW_BYTES`] unsigned bytes: the class tokens, the demand
//! tokens, the context, the candidates. `baylee_train::mana4::encode` names
//! every column.

/// Class tokens of a row.
pub const CLASSES: usize = 32;
/// Features of a class token; the first is the class's member count.
pub const CLASS_FEATURES: usize = 24;
/// Demand tokens of a row.
pub const DEMANDS: usize = 16;
/// Features of a demand token; the first is its kind, zero for an empty slot.
pub const DEMAND_FEATURES: usize = 20;
/// Context features of a row.
pub const CONTEXT: usize = 24;
/// Candidate payments of a row.
pub const CANDIDATES: usize = 32;
/// Label bytes that follow a candidate's taps per class.
pub const CANDIDATE_LABELS: usize = 10;
/// Bytes of a candidate.
pub const CANDIDATE_BYTES: usize = CLASSES + CANDIDATE_LABELS;
/// Where the classes, demands, context and candidates of a row begin.
pub const OFFSETS: [usize; 4] = [
    0,
    CLASSES * CLASS_FEATURES,
    CLASSES * CLASS_FEATURES + DEMANDS * DEMAND_FEATURES,
    CLASSES * CLASS_FEATURES + DEMANDS * DEMAND_FEATURES + CONTEXT,
];
/// Bytes of a row.
pub const ROW_BYTES: usize = OFFSETS[3] + CANDIDATES * CANDIDATE_BYTES;

/// Candidate label byte 0: taps the planner reads as priced.
pub const LABEL_PRICED: usize = 0;
/// Candidate label byte 1: taps in all.
pub const LABEL_TAPS: usize = 1;
/// Candidate label byte 2: the flags.
pub const LABEL_FLAGS: usize = 2;

/// Candidate flag: the planner's own payment.
pub const FLAG_PLANNER: u8 = 1;
/// Candidate flag: another candidate dominates it.
pub const FLAG_DOMINATED: u8 = 2;
/// Candidate flag: no candidate dominates it.
pub const FLAG_FRONT: u8 = 4;
/// Candidate flag: the slot holds a candidate.
pub const FLAG_PRESENT: u8 = 128;

/// The shard format's name.
pub const FORMAT: &str = "mana4-shard-v1";

/// What a class token's bytes are multiplied by to become inputs (clamped at
/// 127): flags by 64, counts by 8 or 16. In the order of the columns.
pub const CLASS_SCALE: [u8; CLASS_FEATURES] = [
    8, 64, 8, 8, 64, 64, 64, 64, 64, 64, 64, 64, 16, 64, 64, 64, 64, 64, 64, 16, 16, 64, 64, 64,
];
/// The same for a demand token.
pub const DEMAND_SCALE: [u8; DEMAND_FEATURES] = [
    32, 16, 16, 16, 16, 16, 16, 8, 16, 16, 32, 16, 64, 8, 64, 64, 64, 4, 0, 0,
];
/// The same for the context.
pub const CONTEXT_SCALE: [u8; CONTEXT] = [
    16, 64, 16, 4, 2, 2, 8, 16, 16, 16, 16, 16, 16, 16, 4, 4, 4, 0, 0, 0, 0, 0, 0, 0,
];
/// The same for a candidate's three scalars: priced taps, taps, the
/// planner's own.
pub const CANDIDATE_SCALE: [u8; 3] = [16, 16, 64];
