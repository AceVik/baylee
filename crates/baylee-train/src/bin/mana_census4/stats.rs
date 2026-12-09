//! What the census counts, summed over games.
use std::collections::BTreeMap;

use serde_json::{Value, json};

/// Counters by name and the few sums a mean needs.
#[derive(Default, Clone)]
pub(super) struct Stats {
    pub games: u64,
    pub rejected: u64,
    pub counts: BTreeMap<String, u64>,
    pub sums: BTreeMap<String, f64>,
}

impl Stats {
    pub fn bump(&mut self, name: &str) {
        self.count(name, 1);
    }

    pub fn count(&mut self, name: &str, by: u64) {
        *self.counts.entry(name.to_owned()).or_default() += by;
    }

    /// Adds a count to a sum a mean is read from.
    #[allow(
        clippy::cast_precision_loss,
        reason = "Counts of one situation, far below 2^52"
    )]
    pub fn sum_count(&mut self, name: &str, by: usize) {
        self.sum(name, by as f64);
    }

    pub fn sum(&mut self, name: &str, by: f64) {
        *self.sums.entry(name.to_owned()).or_default() += by;
    }

    /// A rejected game's reason, by its first words.
    pub fn reject(&mut self, reason: &str) {
        let head: String = reason
            .split_whitespace()
            .filter(|word| !word.chars().any(|c| c.is_ascii_digit()))
            .take(4)
            .collect::<Vec<_>>()
            .join(" ");
        self.bump(&format!("reject: {head}"));
    }

    pub fn add(&mut self, other: &Self) {
        self.games += other.games;
        self.rejected += other.rejected;
        for (name, value) in &other.counts {
            *self.counts.entry(name.clone()).or_default() += value;
        }
        for (name, value) in &other.sums {
            *self.sums.entry(name.clone()).or_default() += value;
        }
    }

    pub fn report(&self) -> Value {
        json!({"games": self.games, "rejected": self.rejected,
            "counts": self.counts, "sums": self.sums})
    }
}
