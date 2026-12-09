//! The fixed shape one payment situation is written in (`mana4-shard-v1`):
//! what the trainer reads and what `baylee-mana-net` is fed.
//!
//! A row is [`ROW_BYTES`] unsigned bytes, in this order:
//!
//! | Part | Size | Holds |
//! |---|---|---|
//! | classes | 32 × 24 | one token per class of interchangeable mana permanents |
//! | demands | 16 × 20 | slot 0 the spell being paid, then other cards, then abilities |
//! | context | 24 | turn, phase, lives, pool |
//! | candidates | 32 × 42 | one payment each: taps per class, then its labels |
//!
//! Unused slots are zero; a candidate is present when bit 7 of its flags is
//! set. Every feature is clamped into a byte. [`layout`] names each column.
use baylee_core::mana::{ManaCost, ManaSymbol};
use baylee_core::types::TypeSet;
use baylee_view::{Phase, PlayerView};
use serde_json::{Value, json};

use super::explore::Class;

/// Class tokens of a row.
pub const CLASSES: usize = 32;
/// Features of a class token.
pub const CLASS_FEATURES: usize = 24;
/// Demand tokens of a row.
pub const DEMANDS: usize = 16;
/// Features of a demand token.
pub const DEMAND_FEATURES: usize = 20;
/// Context features of a row.
pub const CONTEXT: usize = 24;
/// Candidate payments of a row.
pub const CANDIDATES: usize = 32;
/// Bytes of a candidate: its taps per class, then ten label bytes.
pub const CANDIDATE_BYTES: usize = CLASSES + 10;
/// Bytes of a row.
pub const ROW_BYTES: usize =
    CLASSES * CLASS_FEATURES + DEMANDS * DEMAND_FEATURES + CONTEXT + CANDIDATES * CANDIDATE_BYTES;

/// Candidate flag: the planner's own payment.
pub const FLAG_PLANNER: u8 = 1;
/// Candidate flag: another candidate dominates it.
pub const FLAG_DOMINATED: u8 = 2;
/// Candidate flag: no candidate dominates it.
pub const FLAG_FRONT: u8 = 4;
/// Candidate flag: the slot holds a candidate.
pub const FLAG_PRESENT: u8 = 128;

/// The shard format's name, written into every shard's header.
pub const FORMAT: &str = "mana4-shard-v1";

fn byte(value: impl TryInto<u8>) -> u8 {
    value.try_into().unwrap_or(u8::MAX)
}

/// A cost as eleven counts: pips W U B R G C, generic, hybrid (two-or-colour
/// included), Phyrexian, X, snow.
#[must_use]
pub fn cost_features(cost: &ManaCost) -> [u8; 11] {
    let mut out = [0_u32; 11];
    for symbol in cost.symbols() {
        match symbol {
            ManaSymbol::White => out[0] += 1,
            ManaSymbol::Blue => out[1] += 1,
            ManaSymbol::Black => out[2] += 1,
            ManaSymbol::Red => out[3] += 1,
            ManaSymbol::Green => out[4] += 1,
            ManaSymbol::Colorless => out[5] += 1,
            ManaSymbol::Generic(n) => out[6] += n,
            ManaSymbol::Hybrid(_) | ManaSymbol::TwoOrColor(_) => out[7] += 1,
            ManaSymbol::Phyrexian(_) | ManaSymbol::HybridPhyrexian(_) => out[8] += 1,
            ManaSymbol::Variable(_) => out[9] += 1,
            ManaSymbol::Snow => out[10] += 1,
            ManaSymbol::HalfGeneric | ManaSymbol::Infinite => {}
        }
    }
    out.map(byte)
}

/// One thing a payment may leave payable.
#[derive(Clone, Debug)]
pub struct Demand {
    /// 1 the spell being paid, 2 another card, 3 an ability.
    pub kind: u8,
    /// Its mana cost, where one is known.
    pub cost: Option<ManaCost>,
    /// A card's mana value.
    pub mana_value: u32,
    /// A card's types.
    pub types: TypeSet,
    /// An ability's own class, where its permanent is one.
    pub class: Option<usize>,
}

impl Demand {
    fn features(&self) -> [u8; DEMAND_FEATURES] {
        let mut out = [0; DEMAND_FEATURES];
        out[0] = self.kind;
        if let Some(cost) = &self.cost {
            out[1..12].copy_from_slice(&cost_features(cost));
            out[12] = 1;
        }
        out[13] = byte(self.mana_value);
        out[14] = u8::from(self.types.contains(TypeSet::INSTANT));
        out[15] = u8::from(self.types.contains(TypeSet::CREATURE));
        out[16] = u8::from(self.types.contains(TypeSet::SORCERY));
        out[17] = self.class.map_or(0, |class| byte(class + 1));
        out
    }
}

/// One payment and what it leaves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    /// Permanents tapped, per class.
    pub used: Vec<u16>,
    /// Taps the planner reads as priced.
    pub priced: u16,
    /// [`FLAG_PLANNER`], [`FLAG_DOMINATED`], [`FLAG_FRONT`].
    pub flags: u8,
    /// Bit `s`: demand slot `s` stays payable.
    pub payable: u16,
    /// Pairs of cards that stay payable together.
    pub pairs: u32,
    /// Creatures among the mana permanents left untapped, and their power.
    pub creatures: (i32, i32),
    /// The seat's life and permanents after the taps, less before them.
    pub delta: (i32, i32),
}

impl Candidate {
    fn bytes(&self) -> [u8; CANDIDATE_BYTES] {
        let mut out = [0; CANDIDATE_BYTES];
        for (slot, &used) in out.iter_mut().zip(&self.used) {
            *slot = byte(used);
        }
        let labels = &mut out[CLASSES..];
        labels[0] = byte(self.priced);
        labels[1] = byte(self.used.iter().map(|&used| u32::from(used)).sum::<u32>());
        labels[2] = self.flags | FLAG_PRESENT;
        labels[3..5].copy_from_slice(&self.payable.to_le_bytes());
        labels[5] = byte(self.pairs);
        labels[6] = byte(self.creatures.0.max(0));
        labels[7] = byte(self.creatures.1.max(0));
        // Signed deltas, offset by 128.
        labels[8] = byte((self.delta.0 + 128).clamp(0, 255));
        labels[9] = byte((self.delta.1 + 128).clamp(0, 255));
        out
    }
}

/// The context of a situation, read off the seat's own view.
#[must_use]
pub fn context(
    view: &PlayerView,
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
    out
}

/// One row; `None` when the situation has more classes than a row holds.
/// Demands and candidates past a row's slots are left out, the caller's
/// order deciding which.
#[must_use]
pub fn row(
    classes: &[Class],
    demands: &[Demand],
    context: [u8; CONTEXT],
    candidates: &[Candidate],
) -> Option<Vec<u8>> {
    if classes.len() > CLASSES {
        return None;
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
    for slot in 0..CANDIDATES {
        out.extend_from_slice(
            &candidates
                .get(slot)
                .map_or([0; CANDIDATE_BYTES], Candidate::bytes),
        );
    }
    debug_assert_eq!(out.len(), ROW_BYTES);
    Some(out)
}

/// The layout a shard's header carries: every size and every column's name.
#[must_use]
pub fn layout() -> Value {
    json!({
        "format": FORMAT,
        "row_bytes": ROW_BYTES,
        "classes": CLASSES, "class_features": CLASS_FEATURES,
        "demands": DEMANDS, "demand_features": DEMAND_FEATURES,
        "context": CONTEXT,
        "candidates": CANDIDATES, "candidate_bytes": CANDIDATE_BYTES,
        "class_columns": ["members", "creature", "power", "toughness", "land", "artifact",
            "makes_w", "makes_u", "makes_b", "makes_r", "makes_g", "makes_c",
            "amount", "bundle", "snow", "priced", "dear", "converter", "restricted",
            "bonus", "ways", "ability_offered", "ability_unpaid", "summoning_sick"],
        "demand_columns": ["kind", "w", "u", "b", "r", "g", "c", "generic", "hybrid",
            "phyrexian", "x", "snow", "has_cost", "mana_value", "instant", "creature",
            "sorcery", "own_class_plus_1", "reserved", "reserved"],
        "context_columns": ["phase", "own_turn", "seats", "turn", "life", "least_other_life",
            "hand", "stack", "pool_w", "pool_u", "pool_b", "pool_r", "pool_g", "pool_c",
            "classes", "demands", "candidates"],
        "candidate_columns": ["used[32]", "priced", "taps", "flags", "payable_lo",
            "payable_hi", "pairs", "creatures_kept", "power_kept", "life_delta+128",
            "permanents_delta+128"],
        "flags": {"planner": FLAG_PLANNER, "dominated": FLAG_DOMINATED,
            "front": FLAG_FRONT, "present": FLAG_PRESENT},
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_has_its_fixed_size_and_marks_present_candidates() {
        let candidate = Candidate {
            used: vec![2, 0, 1],
            priced: 1,
            flags: FLAG_FRONT,
            payable: 0b101,
            pairs: 1,
            creatures: (1, 3),
            delta: (-2, 0),
        };
        let row = row(&[], &[], [0; CONTEXT], &[candidate]).unwrap();
        assert_eq!(row.len(), ROW_BYTES);
        let at = CLASSES * CLASS_FEATURES + DEMANDS * DEMAND_FEATURES + CONTEXT;
        assert_eq!(&row[at..at + 3], &[2, 0, 1]);
        let labels = &row[at + CLASSES..at + CANDIDATE_BYTES];
        assert_eq!(
            labels,
            &[1, 3, FLAG_FRONT | FLAG_PRESENT, 5, 0, 1, 1, 3, 126, 128]
        );
        // The next slot is empty.
        assert_eq!(row[at + CANDIDATE_BYTES + CLASSES + 2], 0);
    }

    #[test]
    fn a_cost_counts_its_symbols() {
        let cost: ManaCost = "{2}{U}{U}".parse().unwrap();
        assert_eq!(cost_features(&cost), [0, 2, 0, 0, 0, 0, 2, 0, 0, 0, 0]);
    }
}
