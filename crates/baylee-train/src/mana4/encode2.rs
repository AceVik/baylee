//! The shape one payment situation is written in, version 2
//! (`mana4-shard-v2`; `baylee_mana_net::shape2` holds the sizes and the
//! candidate layout).
//!
//! A row is [`ROW_BYTES`] unsigned bytes:
//!
//! | Part | Size | Holds |
//! |---|---|---|
//! | classes | 32 × 24 | one token per class of interchangeable mana permanents |
//! | demands | 16 × 24 | slot 0 the spell being paid, then other cards, then abilities |
//! | context | 24 | the situation: turn, phase, step, lives, pool, board |
//! | candidates | 32 × 57 | one payment each |
//!
//! A candidate has **input** fields (what its payment leaves payable by the
//! static function, from the seat's view alone) and **label** fields (the
//! engine walk's answer, the dominated flag and the group of equal walk
//! vectors). The labels are never an input. Every feature is clamped into a
//! byte; the dominated flag is set from the *clamped* bytes, by the same
//! function that checks it ([`baylee_mana_net::shape2::check_labels`]).
pub use baylee_ai::mana::{Demand, Fields, context};
use baylee_ai::mana::{byte, offset};
use baylee_mana_net::shape2::{
    self, BIT_SCALE, CANDIDATE_SCALE, CLASS_SCALE, CONTEXT_SCALE, DEMAND_SCALE, FLAG_PRESENT,
    OFFSETS, PAIRS, VECTOR, at,
};
use serde_json::{Value, json};

use super::explore::Class;

pub use baylee_mana_net::shape2::{
    CANDIDATE_BYTES, CANDIDATES, CLASS_FEATURES, CLASSES, CONTEXT, DEMAND_FEATURES, DEMANDS,
    FLAG_DOMINATED, FLAG_FRONT, FLAG_PLANNER, FORMAT, ROW_BYTES,
};

/// One payment, with what the static function and the walk say it leaves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    /// Permanents tapped, per class.
    pub used: Vec<u16>,
    /// Taps the planner reads as priced.
    pub priced: u16,
    /// Whether it is the planner's own payment.
    pub planner: bool,
    /// The static answer: the input.
    pub statik: Fields,
    /// The walk's answer: the label.
    pub walk: Fields,
}

impl Candidate {
    /// The bytes of the candidate, its label flags and group left for [`row`].
    fn bytes(&self) -> [u8; CANDIDATE_BYTES] {
        let mut out = [0; CANDIDATE_BYTES];
        for (slot, &used) in out.iter_mut().zip(&self.used) {
            *slot = byte(used);
        }
        out[at::TAPS] = byte(self.used.iter().map(|&used| u32::from(used)).sum::<u32>());
        out[at::PRICED] = byte(self.priced);
        out[at::FLAGS] = FLAG_PRESENT | if self.planner { FLAG_PLANNER } else { 0 };
        out[at::PAY..at::PAY + 2].copy_from_slice(&self.statik.pay.to_le_bytes());
        out[at::PAIR..at::PAIR + 4].copy_from_slice(&self.statik.pair.to_le_bytes());
        out[at::CREATURES] = byte(self.statik.creatures.max(0));
        out[at::POWER] = byte(self.statik.power.max(0));
        out[at::LIFE] = offset(self.statik.life);
        out[at::PERMANENTS] = offset(self.statik.permanents);
        out[at::WALK_PAY..at::WALK_PAY + 2].copy_from_slice(&self.walk.pay.to_le_bytes());
        out[at::WALK_PAIR..at::WALK_PAIR + 4].copy_from_slice(&self.walk.pair.to_le_bytes());
        out[at::WALK_CREATURES] = byte(self.walk.creatures.max(0));
        out[at::WALK_POWER] = byte(self.walk.power.max(0));
        out[at::WALK_LIFE] = offset(self.walk.life);
        out[at::WALK_PERMANENTS] = offset(self.walk.permanents);
        out
    }

    /// The walk's vector at full precision: what the byte clamps may change.
    #[must_use]
    pub fn walk_vector_exact(&self) -> [i32; VECTOR] {
        let taps = i32::from(byte(
            self.used.iter().map(|&used| u32::from(used)).sum::<u32>(),
        ));
        let mut out = [0; VECTOR];
        for slot in 1..DEMANDS {
            out[slot - 1] = i32::from(self.walk.pay >> slot & 1);
        }
        for index in 0..PAIRS {
            out[DEMANDS - 1 + index] = i32::from(self.walk.pair >> index & 1 == 1);
        }
        let base = DEMANDS - 1 + PAIRS;
        out[base..base + 4].copy_from_slice(&[
            self.walk.creatures,
            self.walk.power,
            self.walk.life,
            self.walk.permanents,
        ]);
        out[base + 4] = -taps;
        out[base + 5] = -i32::from(self.priced);
        out
    }
}

/// The candidates a row keeps, by index, in slot order: the first
/// [`CANDIDATES`], and a planner's payment past them replaces the last slot
/// when none of those is the planner's.
#[must_use]
pub fn kept_indices<'a>(candidates: impl IntoIterator<Item = &'a Candidate>) -> Vec<usize> {
    let candidates: Vec<&Candidate> = candidates.into_iter().collect();
    let mut kept: Vec<usize> = (0..candidates.len().min(CANDIDATES)).collect();
    if candidates.len() > CANDIDATES
        && !kept.iter().any(|&at| candidates[at].planner)
        && let Some(at) = (CANDIDATES..candidates.len()).find(|&at| candidates[at].planner)
    {
        kept[CANDIDATES - 1] = at;
    }
    kept
}

/// One row; `None` when the situation has more classes than a row holds.
/// Demands past a row's slots are left out. Candidates past its slots are cut
/// in the order given (the caller's order must not depend on the labels); the
/// planner's, where present, is kept. The labels (the dominated flag and the
/// group) are set from the bytes of the candidates kept.
///
/// # Errors
/// When the labels do not read back from the row's own walk fields: a bug.
pub fn row(
    classes: &[Class],
    demands: &[Demand],
    context: [u8; CONTEXT],
    candidates: &[Candidate],
) -> Result<Option<Vec<u8>>, String> {
    if classes.len() > CLASSES {
        return Ok(None);
    }
    let mut out = Vec::with_capacity(ROW_BYTES);
    for slot in 0..CLASSES {
        out.extend_from_slice(
            &classes
                .get(slot)
                .map_or([0; CLASS_FEATURES], |c| c.features),
        );
    }
    for slot in 0..DEMANDS {
        out.extend_from_slice(
            &demands
                .get(slot)
                .map_or([0; DEMAND_FEATURES], Demand::features),
        );
    }
    out.extend_from_slice(&context);
    let mut kept: Vec<[u8; CANDIDATE_BYTES]> = kept_indices(candidates)
        .into_iter()
        .map(|at| candidates[at].bytes())
        .collect();
    let vectors: Vec<[i32; VECTOR]> = kept
        .iter()
        .map(|bytes| shape2::walk_vector(bytes))
        .collect();
    let flags = shape2::dominated(&vectors);
    let groups = shape2::groups(&vectors);
    for ((bytes, dominated), group) in kept.iter_mut().zip(flags).zip(groups) {
        bytes[at::LABEL_FLAGS] = if dominated {
            FLAG_DOMINATED
        } else {
            FLAG_FRONT
        };
        bytes[at::GROUP] = group;
    }
    for slot in 0..CANDIDATES {
        out.extend_from_slice(&kept.get(slot).copied().unwrap_or([0; CANDIDATE_BYTES]));
    }
    debug_assert_eq!(out.len(), ROW_BYTES);
    shape2::check_labels(&out)?;
    Ok(Some(out))
}

/// Whether two candidates of the row read the same to a net (every input byte
/// alike) and carry different dominated flags: no pick tells them apart, so
/// such a row sets a floor under the error of any net.
#[must_use]
pub fn input_twins_disagree(row: &[u8]) -> bool {
    let present: Vec<&[u8]> = shape2::candidates_of(row).collect();
    present.iter().enumerate().any(|(at, a)| {
        present[at + 1..].iter().any(|b| {
            a[..at::LABEL_FLAGS] == b[..at::LABEL_FLAGS] && a[at::LABEL_FLAGS] != b[at::LABEL_FLAGS]
        })
    })
}

/// The layout a shard header carries: every size and every column name.
#[must_use]
pub fn layout() -> Value {
    json!({
        "format": FORMAT,
        "row_bytes": ROW_BYTES,
        "offsets": OFFSETS,
        "classes": CLASSES, "class_features": CLASS_FEATURES,
        "demands": DEMANDS, "demand_features": DEMAND_FEATURES,
        "context": CONTEXT,
        "candidates": CANDIDATES, "candidate_bytes": CANDIDATE_BYTES,
        "pairs": PAIRS,
        "class_columns": ["members", "creature", "power", "toughness", "land", "artifact",
            "makes_w", "makes_u", "makes_b", "makes_r", "makes_g", "makes_c",
            "amount", "bundle", "snow", "priced", "dear", "converter", "restricted",
            "bonus", "ways", "ability_offered", "ability_unpaid", "summoning_sick"],
        "demand_columns": ["kind", "w", "u", "b", "r", "g", "c", "generic", "hybrid",
            "phyrexian", "x", "snow", "has_cost", "mana_value", "instant", "creature",
            "sorcery", "own_class_plus_1", "source_kind", "tap_only", "targets",
            "reserved", "reserved", "reserved"],
        "context_columns": ["phase", "own_turn", "seats", "turn", "life", "least_other_life",
            "hand", "stack", "pool_w", "pool_u", "pool_b", "pool_r", "pool_g", "pool_c",
            "classes", "demands", "candidates", "format", "step", "library",
            "attackers", "attack_power", "blockers", "block_power"],
        "candidate_columns": {
            "used": [at::USED, CLASSES], "taps": at::TAPS, "priced": at::PRICED,
            "flags": at::FLAGS, "pay": at::PAY, "pair": at::PAIR, "creatures": at::CREATURES,
            "power": at::POWER, "life+128": at::LIFE, "permanents+128": at::PERMANENTS,
            "label_flags": at::LABEL_FLAGS, "group": at::GROUP, "walk_pay": at::WALK_PAY,
            "walk_pair": at::WALK_PAIR, "walk_creatures": at::WALK_CREATURES,
            "walk_power": at::WALK_POWER, "walk_life+128": at::WALK_LIFE,
            "walk_permanents+128": at::WALK_PERMANENTS,
        },
        "class_scale": CLASS_SCALE, "demand_scale": DEMAND_SCALE,
        "context_scale": CONTEXT_SCALE, "candidate_scale": CANDIDATE_SCALE,
        "bit_scale": BIT_SCALE,
        "flags": {"planner": FLAG_PLANNER, "dominated": FLAG_DOMINATED,
            "front": FLAG_FRONT, "present": FLAG_PRESENT},
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candidate(used: Vec<u16>, walk_pay: u16) -> Candidate {
        Candidate {
            used,
            priced: 0,
            planner: false,
            statik: Fields {
                pay: walk_pay,
                ..Fields::default()
            },
            walk: Fields {
                pay: walk_pay,
                ..Fields::default()
            },
        }
    }

    #[test]
    fn a_row_has_its_fixed_size_and_labels_that_read_back() {
        let candidates = [
            candidate(vec![2, 0, 1], 0b10),
            candidate(vec![1, 1, 1], 0b110),
            candidate(vec![1, 1, 1], 0b110),
        ];
        let row = row(&[], &[], [0; CONTEXT], &candidates).unwrap().unwrap();
        assert_eq!(row.len(), ROW_BYTES);
        let first = OFFSETS[3];
        assert_eq!(row[first + at::LABEL_FLAGS], FLAG_DOMINATED);
        let second = first + CANDIDATE_BYTES;
        assert_eq!(row[second + at::LABEL_FLAGS], FLAG_FRONT);
        // The twin has the same vector, so the same group and no dominance.
        let third = second + CANDIDATE_BYTES;
        assert_eq!(row[third + at::GROUP], row[second + at::GROUP]);
        assert_eq!(row[third + at::LABEL_FLAGS], FLAG_FRONT);
        // The next slot is empty.
        assert_eq!(row[third + CANDIDATE_BYTES + at::FLAGS], 0);
    }

    #[test]
    fn candidates_past_the_last_slot_are_cut_and_the_planner_is_kept() {
        let mut candidates: Vec<Candidate> = (0..40)
            .map(|i| candidate(vec![1], 1 << (1 + i % 3)))
            .collect();
        candidates[37].planner = true;
        let row = row(&[], &[], [0; CONTEXT], &candidates).unwrap().unwrap();
        let last = OFFSETS[3] + (CANDIDATES - 1) * CANDIDATE_BYTES;
        assert_eq!(row[last + at::FLAGS] & FLAG_PLANNER, FLAG_PLANNER);
    }
}
