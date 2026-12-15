//! The shape one payment situation is written in, version 3
//! (`mana4-shard-v3`; `baylee_mana_net::shape3` holds the layout): the v2 row
//! as it was, and a trailer whose labels look past the resolution of the
//! spell.
use baylee_ai::mana::{byte, offset};
use baylee_mana_net::shape2::{self, CANDIDATES, CLASSES, CONTEXT, at};
use baylee_mana_net::shape3::{
    self, EXTRA_BYTES, FLAG_FALLBACK, ROW_BYTES, VECTOR3, extra as slot_at,
};
use serde_json::{Value, json};

use super::encode2::{self, Candidate, Demand, FLAG_DOMINATED, FLAG_FRONT, kept_indices};
use super::explore::Class;

/// What a v3 candidate adds to a v2 one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct After {
    /// The static estimate of mana left once the spell has resolved (input).
    pub static_left: i32,
    /// The static pay bits with every class at its amount after (input).
    pub static_pay: u16,
    /// The mana left in the fork that resolved the spell; `None` where the
    /// fork could not be followed to the end.
    pub walk_left: Option<i32>,
    /// The riders the cast gained (uncounterable, haste), 0 where the fork
    /// did not resolve.
    pub riders: u8,
    /// What the surviving mana permanents pour next turn, 0 where the fork
    /// did not resolve.
    pub future: i32,
}

/// A v2 candidate and what v3 adds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate3 {
    /// The v2 candidate: its walk fields are the pre-resolution reading.
    pub base: Candidate,
    /// What the resolution adds.
    pub after: After,
}

/// One v3 row; `None` when the situation has more classes than a row holds.
/// The row falls back to the vector read before the resolution, as a whole,
/// when any candidate has no `walk_left`.
///
/// # Errors
/// When the labels do not read back from the row's own fields: a bug.
pub fn row3(
    classes: &[Class],
    amounts_after: &[u8],
    demands: &[Demand],
    context: [u8; CONTEXT],
    source: u8,
    candidates: &[Candidate3],
) -> Result<Option<Vec<u8>>, String> {
    let bases: Vec<Candidate> = candidates.iter().map(|c| c.base.clone()).collect();
    let Some(mut out) = encode2::row(classes, demands, context, &bases)? else {
        return Ok(None);
    };
    let fallback = candidates.iter().any(|c| c.after.walk_left.is_none());
    let mut amounts = [0_u8; CLASSES];
    for (slot, &amount) in amounts.iter_mut().zip(amounts_after) {
        *slot = amount;
    }
    out.extend_from_slice(&amounts);
    let mut header = [0_u8; shape3::HEADER_BYTES];
    header[0] = source;
    out.extend_from_slice(&header);
    let kept = kept_indices(candidates.iter().map(|c| &c.base));
    let mut extras = vec![[0_u8; EXTRA_BYTES]; CANDIDATES];
    for (slot, &at_index) in kept.iter().enumerate() {
        let after = candidates[at_index].after;
        let extra = &mut extras[slot];
        extra[slot_at::STATIC_LEFT] = byte(after.static_left.max(0));
        extra[slot_at::STATIC_PAY..slot_at::STATIC_PAY + 2]
            .copy_from_slice(&after.static_pay.to_le_bytes());
        let taps = shape2::candidates_of(&out[..shape3::AMOUNTS_AT])
            .nth(slot)
            .map_or(0, |bytes| i32::from(bytes[at::TAPS]));
        extra[slot_at::WALK_LEFT] = if fallback {
            offset(-taps)
        } else {
            offset(after.walk_left.unwrap_or(0))
        };
        extra[slot_at::LABEL_FLAGS] = if fallback { FLAG_FALLBACK } else { 0 };
        extra[slot_at::RIDERS] = if fallback { 0 } else { after.riders };
        extra[slot_at::FUTURE] = if fallback {
            0
        } else {
            byte(after.future.max(0))
        };
    }
    // The v3 labels, from the vectors of the candidates kept.
    let vectors: Vec<[i32; VECTOR3]> = (0..kept.len())
        .map(|slot| {
            let first = shape2::OFFSETS[3] + slot * shape2::CANDIDATE_BYTES;
            shape3::walk_vector(&out[first..first + shape2::CANDIDATE_BYTES], &extras[slot])
        })
        .collect();
    let flags = shape3::dominated_among(&vectors);
    let groups = shape3::groups_among(&vectors);
    for (slot, extra) in extras.iter_mut().enumerate().take(kept.len()) {
        extra[slot_at::LABEL_FLAGS] |= if flags[slot] {
            FLAG_DOMINATED
        } else {
            FLAG_FRONT
        };
        extra[slot_at::GROUP] = groups[slot];
    }
    for extra in &extras {
        out.extend_from_slice(extra);
    }
    debug_assert_eq!(out.len(), ROW_BYTES);
    shape3::check_labels(&out)?;
    Ok(Some(out))
}

/// The layout a v3 shard header carries: the v2 layout and the trailer.
#[must_use]
pub fn layout() -> Value {
    let mut layout = encode2::layout();
    layout["format"] = json!(shape3::FORMAT);
    layout["row_bytes"] = json!(ROW_BYTES);
    layout["v2_row_bytes"] = json!(shape2::ROW_BYTES);
    layout["trailer"] = json!({
        "amounts_after": [shape3::AMOUNTS_AT, CLASSES],
        "header": [shape3::HEADER_AT, shape3::HEADER_BYTES],
        "header_columns": {"source": 0, "source_values": {"hand": 0, "command": 1, "graveyard": 2, "exile": 3, "other": 4}},
        "candidate_extras": [shape3::EXTRAS_AT, CANDIDATES, EXTRA_BYTES],
        "extra_columns": {
            "static_left": slot_at::STATIC_LEFT, "static_pay": slot_at::STATIC_PAY,
            "walk_left+128": slot_at::WALK_LEFT, "label_flags": slot_at::LABEL_FLAGS,
            "group": slot_at::GROUP,
        },
        "flags": {"dominated": FLAG_DOMINATED, "front": FLAG_FRONT, "fallback": FLAG_FALLBACK},
        "after_scale": shape3::AFTER_SCALE,
    });
    layout
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_ai::mana::Fields;

    fn candidate(used: Vec<u16>, creatures: i32, walk_left: Option<i32>) -> Candidate3 {
        Candidate3 {
            base: Candidate {
                used,
                priced: 0,
                planner: false,
                statik: Fields::default(),
                walk: Fields {
                    creatures,
                    ..Fields::default()
                },
            },
            after: After {
                static_left: 0,
                static_pay: 0,
                walk_left,
                riders: 0,
                future: 0,
            },
        }
    }

    fn row_of(candidates: &[Candidate3]) -> Vec<u8> {
        row3(&[], &[], &[], [0; CONTEXT], 0, candidates)
            .unwrap()
            .unwrap()
    }

    #[test]
    fn mana_left_makes_the_land_payment_dominate_the_druid_payment() {
        let row = row_of(&[
            candidate(vec![1, 0], 0, Some(2)),
            candidate(vec![0, 2], 1, Some(3)),
        ]);
        assert_eq!(row.len(), ROW_BYTES);
        let flags: Vec<bool> = shape3::candidates_of(&row)
            .map(|(_, e)| shape3::dominated(e))
            .collect();
        assert_eq!(flags, vec![true, false]);
        // The v2 labels of the same row stay what they were: incomparable.
        assert!(
            shape2::candidates_of(shape3::v2_row(&row)).all(|c| c[at::LABEL_FLAGS] == FLAG_FRONT)
        );
        assert!(!shape3::fell_back(&row));
    }

    #[test]
    fn one_unresolved_candidate_sends_the_whole_row_back_to_the_taps() {
        let row = row_of(&[
            candidate(vec![1, 0], 0, Some(2)),
            candidate(vec![0, 2], 1, None),
        ]);
        assert!(shape3::fell_back(&row));
        // The v2 reading: taps against a creature kept, incomparable.
        assert!(shape3::candidates_of(&row).all(|(_, e)| !shape3::dominated(e)));
    }

    #[test]
    fn the_planner_past_the_last_slot_keeps_its_trailer() {
        let mut candidates: Vec<Candidate3> =
            (0..40).map(|i| candidate(vec![1], 0, Some(i))).collect();
        candidates[37].base.planner = true;
        let row = row_of(&candidates);
        let (bytes, extra) = shape3::slot(&row, CANDIDATES - 1);
        assert!(shape3::planner(bytes));
        assert_eq!(shape2::signed(extra[slot_at::WALK_LEFT]), 37);
    }
}
