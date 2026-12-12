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
use baylee_core::types::TypeSet;
use baylee_mana_net::shape2::{
    self, BIT_SCALE, CANDIDATE_SCALE, CLASS_SCALE, CONTEXT_SCALE, DEMAND_SCALE, FLAG_PRESENT,
    OFFSETS, PAIRS, VECTOR, at,
};
use baylee_view::{Phase, PlayerView};
use serde_json::{Value, json};

use super::explore::Class;

pub use baylee_mana_net::shape2::{
    CANDIDATE_BYTES, CANDIDATES, CLASS_FEATURES, CLASSES, CONTEXT, DEMAND_FEATURES, DEMANDS,
    FLAG_DOMINATED, FLAG_FRONT, FLAG_PLANNER, FORMAT, ROW_BYTES,
};

fn byte(value: impl TryInto<u8>) -> u8 {
    value.try_into().unwrap_or(u8::MAX)
}

fn offset(value: i32) -> u8 {
    byte((value + 128).clamp(0, 255))
}

/// One thing a payment may leave payable.
#[derive(Clone, Debug)]
pub struct Demand {
    /// 1 the spell being paid, 2 another card, 3 an ability.
    pub kind: u8,
    /// Its mana cost, where one is known.
    pub cost: Option<baylee_core::mana::ManaCost>,
    /// A card's mana value.
    pub mana_value: u32,
    /// A card's types.
    pub types: TypeSet,
    /// An ability's own class, where its permanent is one.
    pub class: Option<usize>,
    /// An ability's source: 1 a land, 2 a creature, 3 anything else; 0 for a card.
    pub source_kind: u8,
    /// An ability that costs no mana: its cost is the tap or other costs alone.
    pub tap_only: bool,
    /// Legal targets, clipped at 3. The census does not read them yet: 0.
    pub targets: u8,
}

impl Demand {
    fn features(&self) -> [u8; DEMAND_FEATURES] {
        let mut out = [0; DEMAND_FEATURES];
        out[0] = self.kind;
        if let Some(cost) = &self.cost {
            out[1..12].copy_from_slice(&super::encode::cost_features(cost));
            out[12] = 1;
        }
        out[13] = byte(self.mana_value);
        out[14] = u8::from(self.types.contains(TypeSet::INSTANT));
        out[15] = u8::from(self.types.contains(TypeSet::CREATURE));
        out[16] = u8::from(self.types.contains(TypeSet::SORCERY));
        out[17] = self.class.map_or(0, |class| byte(class + 1));
        out[18] = self.source_kind;
        out[19] = u8::from(self.tap_only);
        out[20] = self.targets.min(3);
        out
    }
}

/// What a payment leaves, as one answer: the static function's or the walk's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Fields {
    /// Bit `s`: demand slot `s` stays payable.
    pub pay: u16,
    /// Bit of the pair `a < b` of the first eight cards.
    pub pair: u32,
    /// Creatures kept.
    pub creatures: i32,
    /// Their power.
    pub power: i32,
    /// The seat's life after the taps, less before them.
    pub life: i32,
    /// Its permanents after the taps, less before them.
    pub permanents: i32,
}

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
        let taps = i32::from(byte(self.used.iter().map(|&used| u32::from(used)).sum::<u32>()));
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

/// The context of a situation, read off the seat's own view. `format` is the
/// game's format as the record names it (`FormatId` as a number); the view
/// does not carry it.
#[must_use]
pub fn context(
    view: &PlayerView,
    format: u8,
    classes: usize,
    demands: usize,
    candidates: usize,
) -> [u8; CONTEXT] {
    let actor = view.decision_player.unwrap_or(view.seat);
    let own = view.seat(actor);
    let pool = own.map_or_default(|seat| seat.mana_pool);
    let mut out = [0; CONTEXT];
    out[0] = match view.phase {
        Phase::Beginning => 0,
        Phase::FirstMain => 1,
        Phase::Combat => 2,
        Phase::SecondMain => 3,
        Phase::Ending => 4,
    };
    out[1] = u8::from(view.active == actor);
    out[2] = byte(view.seats.len());
    out[3] = byte(view.turn);
    out[4] = byte(own.map_or(0, |seat| seat.life.max(0)));
    out[5] = byte(
        view.seats
            .iter()
            .filter(|seat| seat.player != actor)
            .map(|seat| seat.life.max(0))
            .min()
            .unwrap_or(0),
    );
    out[6] = byte(view.hand.len());
    out[7] = byte(view.stack.len());
    for (slot, floating) in out[8..14].iter_mut().zip([
        pool.white,
        pool.blue,
        pool.black,
        pool.red,
        pool.green,
        pool.colorless,
    ]) {
        *slot = byte(floating);
    }
    out[14] = byte(classes);
    out[15] = byte(demands);
    out[16] = byte(candidates);
    out[17] = format;
    out[18] = byte(view.step as u8);
    out[19] = byte(own.map_or(0, |seat| seat.library_count));
    // Creatures that can attack the seat: every opposing creature, except
    // that on the opponent's own turn one that is tapped or summoning sick
    // cannot. And the seat's own untapped creatures, its blockers.
    let creature = |object: &baylee_view::PublicObject| {
        object.types.contains(TypeSet::CREATURE)
            && !object.status.contains(baylee_view::ObjectStatus::PHASED_OUT)
    };
    let power = |object: &baylee_view::PublicObject| u32::from(object.power.unwrap_or(0).max(0).unsigned_abs());
    let (mut attackers, mut attack_power, mut blockers, mut block_power) = (0_u32, 0_u32, 0_u32, 0_u32);
    for object in view.battlefield.iter().filter(|object| creature(object)) {
        let tapped = object.status.contains(baylee_view::ObjectStatus::TAPPED);
        if object.controller == actor {
            if !tapped {
                blockers += 1;
                block_power += power(object);
            }
        } else if view.active == actor || !(tapped || object.summoning_sick) {
            attackers += 1;
            attack_power += power(object);
        }
    }
    out[20] = byte(attackers);
    out[21] = byte(attack_power);
    out[22] = byte(blockers);
    out[23] = byte(block_power);
    out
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
    let mut kept: Vec<[u8; CANDIDATE_BYTES]> =
        candidates.iter().take(CANDIDATES).map(Candidate::bytes).collect();
    // A planner's payment past the last slot replaces the last candidate.
    if candidates.len() > CANDIDATES
        && let Some(planner) = candidates.iter().skip(CANDIDATES).find(|c| c.planner)
        && !kept.iter().any(|bytes| bytes[at::FLAGS] & FLAG_PLANNER != 0)
    {
        kept[CANDIDATES - 1] = planner.bytes();
    }
    let vectors: Vec<[i32; VECTOR]> = kept.iter().map(|bytes| shape2::walk_vector(bytes)).collect();
    let flags = shape2::dominated(&vectors);
    let groups = shape2::groups(&vectors);
    for ((bytes, dominated), group) in kept.iter_mut().zip(flags).zip(groups) {
        bytes[at::LABEL_FLAGS] = if dominated { FLAG_DOMINATED } else { FLAG_FRONT };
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
            a[..at::LABEL_FLAGS] == b[..at::LABEL_FLAGS]
                && a[at::LABEL_FLAGS] != b[at::LABEL_FLAGS]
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
        let mut candidates: Vec<Candidate> =
            (0..40).map(|i| candidate(vec![1], 1 << (1 + i % 3))).collect();
        candidates[37].planner = true;
        let row = row(&[], &[], [0; CONTEXT], &candidates).unwrap().unwrap();
        let last = OFFSETS[3] + (CANDIDATES - 1) * CANDIDATE_BYTES;
        assert_eq!(row[last + at::FLAGS] & FLAG_PLANNER, FLAG_PLANNER);
    }
}
