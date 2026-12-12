//! Harvest round 2's shape of a payment situation (`mana4-shard-v1`), which
//! `mana_data4` still reads, and the cost features both versions share. A v1
//! row is [`ROW_BYTES`] bytes: 32 class tokens of 24, 16 demand tokens of 20,
//! a context of 24, 32 candidates of 42 (taps per class, then labels).
//! [`layout`] names each column. The labeler writes `encode2` now.
use baylee_core::mana::{ManaCost, ManaSymbol};
use serde_json::{Value, json};


pub use baylee_mana_net::shape::{
    CANDIDATE_BYTES, CANDIDATE_SCALE, CANDIDATES, CLASS_FEATURES, CLASS_SCALE, CLASSES, CONTEXT,
    CONTEXT_SCALE, DEMAND_FEATURES, DEMAND_SCALE, DEMANDS, FLAG_DOMINATED, FLAG_FRONT,
    FLAG_PLANNER, FLAG_PRESENT, FORMAT, ROW_BYTES,
};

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
        "class_scale": CLASS_SCALE, "demand_scale": DEMAND_SCALE,
        "context_scale": CONTEXT_SCALE, "candidate_scale": CANDIDATE_SCALE,
        "flags": {"planner": FLAG_PLANNER, "dominated": FLAG_DOMINATED,
            "front": FLAG_FRONT, "present": FLAG_PRESENT},
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cost_counts_its_symbols() {
        let cost: ManaCost = "{2}{U}{U}".parse().unwrap();
        assert_eq!(cost_features(&cost), [0, 2, 0, 0, 0, 0, 2, 0, 0, 0, 0]);
    }
}
