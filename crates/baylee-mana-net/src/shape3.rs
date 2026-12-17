//! The fixed shape of one payment situation, version 3 (`mana4-shard-v3`):
//! the labels look past the resolution of the spell.
//!
//! A v3 row is the **v2 row verbatim** ([`shape2::ROW_BYTES`], every input and
//! every v2 label as it was) followed by a trailer, so that a net trained on
//! v2 rows (`BMN2`) reads the prefix untouched and can be judged on v3 labels:
//!
//! | Part | Size | Holds |
//! |---|---|---|
//! | v2 row | [`shape2::ROW_BYTES`] | as before; its labels are the vector read **before** the resolution |
//! | amounts after | [`CLASSES`] | per class: what one untapped member pours once the spell has resolved (input) |
//! | header | [`HEADER_BYTES`] | byte 0: where the spell is cast from ([`from`]); the rest 0 |
//! | candidates | [`CANDIDATES`] × [`EXTRA_BYTES`] | the trailer of each candidate slot |
//!
//! Candidate trailer, [`EXTRA_BYTES`] bytes:
//!
//! | Byte | Holds |
//! |---|---|
//! | 0 | static mana left after the resolution (input) |
//! | 1, 2 | static pay bits with every class at its amount after (input) |
//! | 3 | walk component that replaces the taps: mana left + 128 where the fork resolved the spell, else the taps' negative + 128 |
//! | 4 | label flags: [`FLAG_DOMINATED`], [`FLAG_FRONT`] (the v3 vector's), [`FLAG_FALLBACK`] |
//! | 5 | label group of equal v3 vectors |
//! | 6 | riders the cast gained (uncounterable, haste): a component of the v3 vector that is never worse to have |
//! | 7 | mana later: what the seat's mana permanents that are still there will pour next turn (they untap, or were not tapped) |
//!
//! The v3 walk vector is the v2 vector with one component changed: the
//! `-taps` slot holds the mana left once the spell has resolved (the byte at
//! 3), because "fewer taps" is not "better" when a source grows with the
//! spell. Where any payment of the row could not be followed through the
//! resolution, **no** candidate has the new component: the row falls back to
//! `-taps` as a whole ([`FLAG_FALLBACK`] on each candidate), so a row never
//! mixes the two vectors.
//!
//! Label flags are masks: a reader tests a bit, it never compares the byte.
use crate::shape2::{
    self, CANDIDATE_BYTES, CANDIDATES, CLASSES, FLAG_DOMINATED, FLAG_FRONT, FLAG_PLANNER,
    FLAG_PRESENT, OFFSETS, ROW_BYTES as ROW_BYTES2, VECTOR, at,
};

/// The shard format's name.
pub const FORMAT: &str = "mana4-shard-v3";
/// Label flag: the row's vectors are the pre-resolution ones (`-taps`).
pub const FLAG_FALLBACK: u8 = 8;
/// Bytes of one candidate's trailer.
pub const EXTRA_BYTES: usize = 8;
/// Components of a v3 vector: the v2 ones, the taps slot read as mana left, and the riders.
pub const VECTOR3: usize = VECTOR + 2;
/// Where the amounts after begin.
pub const AMOUNTS_AT: usize = ROW_BYTES2;
/// Where the row header begins (one byte used: the spell's source, see [`source`]).
pub const HEADER_AT: usize = AMOUNTS_AT + CLASSES;
/// Bytes of the row header; the unused ones are 0.
pub const HEADER_BYTES: usize = 8;
/// Where the candidates' trailers begin.
pub const EXTRAS_AT: usize = HEADER_AT + HEADER_BYTES;

/// Where the spell was cast from (header byte 0). A hand cast is 0, which is
/// what every row without the field says.
pub mod from {
    /// The hand.
    pub const HAND: u8 = 0;
    /// The command zone (a commander, its tax in the price).
    pub const COMMAND: u8 = 1;
    /// The graveyard (flashback and the like).
    pub const GRAVEYARD: u8 = 2;
    /// Exile (foretell, adventure, plot, cascade-like casts).
    pub const EXILE: u8 = 3;
    /// The top of a library, or any other zone the table offers a cast from.
    pub const OTHER: u8 = 4;
}
/// Bytes of a v3 row.
pub const ROW_BYTES: usize = EXTRAS_AT + CANDIDATES * EXTRA_BYTES;

/// Where a trailer's fields are.
pub mod extra {
    /// Static mana left.
    pub const STATIC_LEFT: usize = 0;
    /// Static pay bits after the resolution, two bytes.
    pub const STATIC_PAY: usize = 1;
    /// The walk component that replaces the taps, plus 128.
    pub const WALK_LEFT: usize = 3;
    /// Label flags.
    pub const LABEL_FLAGS: usize = 4;
    /// Label group.
    pub const GROUP: usize = 5;
    /// Riders gained.
    pub const RIDERS: usize = 6;
    /// Mana later.
    pub const FUTURE: usize = 7;
}

/// What a class token's amount-after byte and the trailer's static mana left
/// are multiplied by to become inputs (clamped at 127).
pub const AFTER_SCALE: [u8; 3] = [16, 8, 64];

/// Class token features of a v3 net: the v2 token and the amount after.
pub const CLASS_FEATURES3: usize = shape2::CLASS_FEATURES + 1;
/// Context features a v3 net adds: a one-hot of [`from`] for every source but the hand.
pub const SOURCES: usize = 4;
/// Context features of a v3 net.
pub const CONTEXT3: usize = shape2::CONTEXT + SOURCES;
/// What a one-hot source feature is multiplied by (`AFTER_SCALE[2]`).
pub const SOURCE_SCALE: u8 = AFTER_SCALE[2];
/// What the static or resolved mana left is multiplied by in head F's input (`AFTER_SCALE[1]`).
pub const LEFT_SCALE: u8 = AFTER_SCALE[1];
/// What the riders are multiplied by in head F's input.
pub const RIDERS_SCALE: u8 = 64;
/// What the mana later is multiplied by in head F's input.
pub const FUTURE_SCALE: u8 = 8;

/// [`shape2::CLASS_SCALE`] and the scale of the amount after.
pub const CLASS_SCALE3: [u8; CLASS_FEATURES3] = {
    let mut out = [AFTER_SCALE[0]; CLASS_FEATURES3];
    let mut at = 0;
    while at < shape2::CLASS_FEATURES {
        out[at] = shape2::CLASS_SCALE[at];
        at += 1;
    }
    out
};
/// [`shape2::CONTEXT_SCALE`] and the scale of the source features.
pub const CONTEXT_SCALE3: [u8; CONTEXT3] = {
    let mut out = [SOURCE_SCALE; CONTEXT3];
    let mut at = 0;
    while at < shape2::CONTEXT {
        out[at] = shape2::CONTEXT_SCALE[at];
        at += 1;
    }
    out
};

/// A v3 class token: the v2 token and the class's amount after.
#[must_use]
pub fn class_token(token: &[u8; shape2::CLASS_FEATURES], after: u8) -> [u8; CLASS_FEATURES3] {
    let mut out = [after; CLASS_FEATURES3];
    out[..shape2::CLASS_FEATURES].copy_from_slice(token);
    out
}

/// A v3 context: the v2 context and the source as a one-hot (a hand cast is all zeros).
#[must_use]
pub fn context_of(context: &[u8; shape2::CONTEXT], source: u8) -> [u8; CONTEXT3] {
    let mut out = [0; CONTEXT3];
    out[..shape2::CONTEXT].copy_from_slice(context);
    if (from::COMMAND..=from::OTHER).contains(&source) {
        out[shape2::CONTEXT + usize::from(source - from::COMMAND)] = 1;
    }
    out
}

/// The per-candidate inputs a v3 net reads beside the v2 ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Inputs {
    /// Bit `s`: demand slot `s` stays payable once the spell has resolved (replaces the v2 pay bits).
    pub pay: u16,
    /// Mana left once the spell has resolved.
    pub left: u8,
    /// Riders gained.
    pub riders: u8,
    /// Mana later.
    pub future: u8,
}

/// The inputs a client can compute at the table (`serve`): the static pay bits
/// and static mana left of the trailer, riders and mana later 0 (neither has a
/// static reading yet).
#[must_use]
pub fn serve_inputs(extra: &[u8]) -> Inputs {
    Inputs {
        pay: shape2::u16_at(extra, extra::STATIC_PAY),
        left: extra[extra::STATIC_LEFT],
        riders: 0,
        future: 0,
    }
}

/// The inputs read off the fork that resolved the spell (`census`): its mana
/// left, riders and mana later. On a [`FLAG_FALLBACK`] row there is no fork
/// answer (the byte holds `-taps`), so the serve inputs stand.
#[must_use]
pub fn census_inputs(extra: &[u8], fallback: bool) -> Inputs {
    let serve = serve_inputs(extra);
    if fallback {
        return serve;
    }
    Inputs {
        left: u8::try_from(shape2::signed(extra[extra::WALK_LEFT]).clamp(0, 255)).unwrap_or(0),
        riders: extra[extra::RIDERS],
        future: extra[extra::FUTURE],
        ..serve
    }
}

/// The v2 row a v2 net reads: the prefix of a v3 row.
#[must_use]
pub fn v2_row(row: &[u8]) -> &[u8] {
    &row[..ROW_BYTES2]
}

/// Where the spell of the row is cast from ([`from`]).
#[must_use]
pub fn source(row: &[u8]) -> u8 {
    row[HEADER_AT]
}

/// The class amounts after the resolution.
#[must_use]
pub fn amounts_after(row: &[u8]) -> &[u8] {
    &row[AMOUNTS_AT..HEADER_AT]
}

/// Slot `slot`'s v2 candidate bytes and its trailer.
#[must_use]
pub fn slot(row: &[u8], slot: usize) -> (&[u8], &[u8]) {
    let first = OFFSETS[3] + slot * CANDIDATE_BYTES;
    let extra = EXTRAS_AT + slot * EXTRA_BYTES;
    (
        &row[first..first + CANDIDATE_BYTES],
        &row[extra..extra + EXTRA_BYTES],
    )
}

/// The present candidates of a v3 row, as `(v2 bytes, trailer)`, in slot order.
pub fn candidates_of(row: &[u8]) -> impl Iterator<Item = (&[u8], &[u8])> {
    (0..CANDIDATES)
        .map(|at| slot(row, at))
        .filter(|(bytes, _)| bytes[at::FLAGS] & FLAG_PRESENT != 0)
}

/// The vector of the walk's answer, the v3 reading.
#[must_use]
pub fn walk_vector(candidate: &[u8], extra: &[u8]) -> [i32; VECTOR3] {
    let v2 = shape2::walk_vector(candidate);
    let mut out = [0; VECTOR3];
    out[..VECTOR].copy_from_slice(&v2);
    out[VECTOR - 2] = shape2::signed(extra[extra::WALK_LEFT]);
    out[VECTOR] = i32::from(extra[extra::RIDERS]);
    out[VECTOR + 1] = i32::from(extra[extra::FUTURE]);
    out
}

/// Per vector: whether another dominates it.
#[must_use]
pub fn dominated_among(vectors: &[[i32; VECTOR3]]) -> Vec<bool> {
    vectors
        .iter()
        .map(|own| vectors.iter().any(|other| shape2::dominates(other, own)))
        .collect()
}

/// Per vector: the number of the first with the same vector.
#[must_use]
pub fn groups_among(vectors: &[[i32; VECTOR3]]) -> Vec<u8> {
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

/// The vector of the static answer the net's monotone head sums, the v3
/// reading: the static mana left where v2 had `-taps`.
#[must_use]
pub fn static_vector(candidate: &[u8], extra: &[u8]) -> [i32; VECTOR] {
    let mut out = shape2::static_vector(candidate);
    out[VECTOR - 2] = i32::from(extra[extra::STATIC_LEFT]);
    out
}

/// Whether the row fell back to the pre-resolution vector.
#[must_use]
pub fn fell_back(row: &[u8]) -> bool {
    candidates_of(row).any(|(_, extra)| extra[extra::LABEL_FLAGS] & FLAG_FALLBACK != 0)
}

/// Whether the candidate is dominated by the v3 labels.
#[must_use]
pub fn dominated(extra: &[u8]) -> bool {
    extra[extra::LABEL_FLAGS] & FLAG_DOMINATED != 0
}

/// Whether the candidate is the planner's own payment.
#[must_use]
pub fn planner(candidate: &[u8]) -> bool {
    candidate[at::FLAGS] & FLAG_PLANNER != 0
}

/// Checks a v3 row: its v2 part as [`shape2::check_labels`] does, and every
/// present candidate's v3 flags and group against the v3 vectors of the row;
/// the fallback flag all or none, and no resolved component on a fallback row.
///
/// # Errors
/// The first mismatch, in words.
pub fn check_labels(row: &[u8]) -> Result<(), String> {
    if row.len() != ROW_BYTES {
        return Err(format!("{} bytes, not a v3 row of {ROW_BYTES}", row.len()));
    }
    shape2::check_labels(v2_row(row))?;
    let present: Vec<(&[u8], &[u8])> = candidates_of(row).collect();
    let vectors: Vec<[i32; VECTOR3]> = present.iter().map(|&(c, e)| walk_vector(c, e)).collect();
    let flags = dominated_among(&vectors);
    let group = groups_among(&vectors);
    let fallback = present
        .first()
        .is_some_and(|(_, e)| e[extra::LABEL_FLAGS] & FLAG_FALLBACK != 0);
    for (at, &(candidate, extra)) in present.iter().enumerate() {
        let bits = extra[extra::LABEL_FLAGS];
        let want = if flags[at] {
            FLAG_DOMINATED
        } else {
            FLAG_FRONT
        };
        if bits & (FLAG_DOMINATED | FLAG_FRONT) != want {
            return Err(format!(
                "candidate {at}: v3 label flags {bits} where the vectors give {want}"
            ));
        }
        if extra[extra::GROUP] != group[at] {
            return Err(format!(
                "candidate {at}: v3 group {} where the vectors give {}",
                extra[extra::GROUP],
                group[at]
            ));
        }
        if (bits & FLAG_FALLBACK != 0) != fallback {
            return Err(format!(
                "candidate {at}: the fallback flag differs inside a row"
            ));
        }
        if fallback && shape2::signed(extra[extra::WALK_LEFT]) != -i32::from(candidate[at::TAPS]) {
            return Err(format!(
                "candidate {at}: a fallback row holds a resolved component"
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put(row: &mut [u8], slot: usize, taps: u8, pay: u16, creatures: u8, left: i32, flags: u8) {
        let first = OFFSETS[3] + slot * CANDIDATE_BYTES;
        row[first + at::TAPS] = taps;
        row[first + at::FLAGS] = FLAG_PRESENT;
        row[first + at::WALK_PAY..][..2].copy_from_slice(&pay.to_le_bytes());
        row[first + at::WALK_CREATURES] = creatures;
        row[first + at::WALK_LIFE] = 128;
        row[first + at::WALK_PERMANENTS] = 128;
        let extra = EXTRAS_AT + slot * EXTRA_BYTES;
        row[extra + extra::WALK_LEFT] = u8::try_from(left + 128).unwrap();
        row[extra + extra::LABEL_FLAGS] = flags;
    }

    /// Sets the v2 and v3 labels the way the writer does.
    fn label(row: &mut [u8], slots: usize) {
        let v2: Vec<_> = (0..slots)
            .map(|s| shape2::walk_vector(slot(row, s).0))
            .collect();
        let (flags2, groups2) = (shape2::dominated(&v2), shape2::groups(&v2));
        let v3: Vec<_> = (0..slots)
            .map(|s| walk_vector(slot(row, s).0, slot(row, s).1))
            .collect();
        let (flags3, groups3) = (dominated_among(&v3), groups_among(&v3));
        for s in 0..slots {
            let first = OFFSETS[3] + s * CANDIDATE_BYTES;
            row[first + at::LABEL_FLAGS] = if flags2[s] {
                FLAG_DOMINATED
            } else {
                FLAG_FRONT
            };
            row[first + at::GROUP] = groups2[s];
            let extra = EXTRAS_AT + s * EXTRA_BYTES;
            let keep = row[extra + extra::LABEL_FLAGS] & FLAG_FALLBACK;
            row[extra + extra::LABEL_FLAGS] = keep
                | if flags3[s] {
                    FLAG_DOMINATED
                } else {
                    FLAG_FRONT
                };
            row[extra + extra::GROUP] = groups3[s];
        }
    }

    #[test]
    fn a_v3_row_is_the_v2_row_and_a_trailer() {
        assert_eq!(
            ROW_BYTES,
            ROW_BYTES2 + CLASSES + HEADER_BYTES + CANDIDATES * EXTRA_BYTES
        );
        let mut row = vec![0; ROW_BYTES];
        row[HEADER_AT] = from::COMMAND;
        assert_eq!(source(&row), from::COMMAND);
        assert_eq!(amounts_after(&row).len(), CLASSES);
        assert_eq!(v2_row(&vec![7; ROW_BYTES]).len(), ROW_BYTES2);
    }

    /// The Harabaz row: the Druid payment taps one, the land payment two; v2
    /// calls them incomparable (taps against a creature kept), v3 reads the
    /// mana left and the land payment dominates.
    #[test]
    fn the_resolved_component_makes_an_incomparable_pair_comparable() {
        let mut row = vec![0; ROW_BYTES];
        // Slot 0 taps the Druid (one tap, no creature kept, two mana left),
        // slot 1 two Plains (a creature kept, three mana left).
        put(&mut row, 0, 1, 0, 0, 2, 0);
        put(&mut row, 1, 2, 0, 1, 3, 0);
        label(&mut row, 2);
        assert_eq!(check_labels(&row), Ok(()));
        let flags2: Vec<u8> = (0..2).map(|s| slot(&row, s).0[at::LABEL_FLAGS]).collect();
        assert_eq!(flags2, vec![FLAG_FRONT, FLAG_FRONT]);
        let flags3: Vec<bool> = (0..2).map(|s| dominated(slot(&row, s).1)).collect();
        assert_eq!(flags3, vec![true, false]);
    }

    #[test]
    fn a_fallback_row_keeps_the_taps_for_every_candidate() {
        let mut row = vec![0; ROW_BYTES];
        put(&mut row, 0, 1, 0, 0, -1, FLAG_FALLBACK);
        put(&mut row, 1, 2, 0, 1, -2, FLAG_FALLBACK);
        label(&mut row, 2);
        assert_eq!(check_labels(&row), Ok(()));
        assert!(fell_back(&row));
        // Mixed: one candidate resolved on a fallback row.
        put(&mut row, 1, 2, 0, 1, 3, FLAG_FALLBACK);
        label(&mut row, 2);
        assert!(check_labels(&row).is_err());
        // The flag on one candidate only.
        put(&mut row, 1, 2, 0, 1, -2, 0);
        label(&mut row, 2);
        assert!(check_labels(&row).is_err());
    }

    #[test]
    fn a_rider_makes_a_payment_that_is_otherwise_equal_dominate() {
        let mut row = vec![0; ROW_BYTES];
        put(&mut row, 0, 1, 0, 0, 2, 0);
        put(&mut row, 1, 1, 0, 0, 2, 0);
        row[EXTRAS_AT + EXTRA_BYTES + extra::RIDERS] = 1;
        label(&mut row, 2);
        assert_eq!(check_labels(&row), Ok(()));
        assert!(dominated(slot(&row, 0).1));
        assert!(!dominated(slot(&row, 1).1));
    }

    #[test]
    fn a_wrong_v3_flag_is_named() {
        let mut row = vec![0; ROW_BYTES];
        put(&mut row, 0, 1, 0, 0, 2, 0);
        put(&mut row, 1, 2, 0, 1, 3, 0);
        label(&mut row, 2);
        row[EXTRAS_AT + extra::LABEL_FLAGS] = FLAG_FRONT;
        assert!(check_labels(&row).is_err());
    }

    #[test]
    fn the_static_vector_reads_the_static_mana_left_for_the_taps() {
        let mut row = vec![0; ROW_BYTES];
        put(&mut row, 0, 3, 0, 0, 0, 0);
        row[EXTRAS_AT + extra::STATIC_LEFT] = 5;
        let (candidate, extra) = slot(&row, 0);
        assert_eq!(static_vector(candidate, extra)[VECTOR - 2], 5);
        assert_eq!(shape2::static_vector(candidate)[VECTOR - 2], -3);
    }
}
