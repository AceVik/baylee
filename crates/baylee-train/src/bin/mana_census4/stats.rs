//! What the census counts, summed over games.
use std::collections::BTreeMap;

use serde_json::{Value, json};

/// Examples one report keeps.
const EXAMPLE_CAP: usize = 60;

/// A paired difference summed with its game as the cluster.
#[derive(Default, Clone, Copy)]
pub(super) struct Paired {
    /// Pairs.
    pub n: u64,
    /// Sum of the differences.
    pub sum: f64,
    /// Pairs whose two outcomes differ.
    pub flips: u64,
    /// Games with a pair.
    pub games: u64,
    /// Sum over games of the squared sum of a game's differences.
    pub squares: f64,
}

/// Counters by name and the few sums a mean needs.
#[derive(Default, Clone)]
pub(super) struct Stats {
    pub games: u64,
    pub rejected: u64,
    pub counts: BTreeMap<String, u64>,
    pub sums: BTreeMap<String, f64>,
    /// The pairs of the game being read, until [`Self::close_game`].
    open: BTreeMap<String, (u64, f64, u64)>,
    pub paired: BTreeMap<String, Paired>,
    /// A few dominated situations in words, for a reader to check.
    pub examples: Vec<String>,
    /// Whether situations are written as rows and catalogue cases.
    pub emit: bool,
    /// Whether spells cast from outside the hand (the command zone, the
    /// graveyard, exile) are read too.
    pub outside: bool,
    /// Whether payments are continued through the spell's resolution (v3 rows), and how its questions are answered.
    pub resolve: Option<baylee_train::mana4::Answers>,
    /// The record input and seat of the situation being read.
    pub at: (u64, u8),
    /// The rows of this game (`mana4::ROW_BYTES` each).
    pub rows: Vec<u8>,
    /// The format of the game being read (`FormatId` as a number).
    pub format: u8,
    /// The seat each row's situation is of.
    pub row_seats: Vec<u8>,
    /// The dominated situations of this game, for the catalogue.
    pub catalogue: Vec<Value>,
    /// Nanoseconds of each situation's static path: the adapter and the
    /// function, and the function alone.
    pub static_ns: Vec<u32>,
    pub core_ns: Vec<u32>,
    /// Nanoseconds of each situation that was given a net: the static path, the
    /// row, the net's pick.
    pub total_ns: Vec<u32>,
    /// Nanoseconds of each situation on the client's own path
    /// (`baylee_ai::mana::Engine::assess`), and of the planner's plan before it.
    pub runtime_ns: Vec<u32>,
    pub planner_ns: Vec<u32>,
    /// Nanoseconds of the whole decision: the planner's plan, the assessment,
    /// the pick made into taps.
    pub decide_ns: Vec<u32>,
    /// Static-versus-walk disagreements in words.
    pub disagreements: Vec<String>,
    /// Residual cases of the diagnosis, in words.
    pub diag_examples: Vec<String>,
}

impl Stats {
    pub fn bump(&mut self, name: &str) {
        *self.counts.entry(name.to_owned()).or_default() += 1;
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

    /// One pair's difference (alternative less planner) in this game.
    pub fn pair(&mut self, name: &str, difference: f64) {
        let open = self.open.entry(name.to_owned()).or_default();
        open.0 += 1;
        open.1 += difference;
        open.2 += u64::from(difference != 0.0);
    }

    /// Folds the game's pairs into the clustered sums.
    pub fn close_game(&mut self) {
        for (name, (n, sum, flips)) in std::mem::take(&mut self.open) {
            let paired = self.paired.entry(name).or_default();
            paired.n += n;
            paired.sum += sum;
            paired.flips += flips;
            paired.games += 1;
            paired.squares += sum * sum;
        }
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

    /// Keeps `example` while there is room.
    pub fn example(&mut self, example: String) {
        if self.examples.len() < EXAMPLE_CAP {
            self.examples.push(example);
        }
    }

    pub fn add(&mut self, other: &Self) {
        self.static_ns.extend_from_slice(&other.static_ns);
        self.core_ns.extend_from_slice(&other.core_ns);
        self.total_ns.extend_from_slice(&other.total_ns);
        self.runtime_ns.extend_from_slice(&other.runtime_ns);
        self.planner_ns.extend_from_slice(&other.planner_ns);
        self.decide_ns.extend_from_slice(&other.decide_ns);
        for text in &other.disagreements {
            if self.disagreements.len() < 40 {
                self.disagreements.push(text.clone());
            }
        }
        for text in &other.diag_examples {
            if self.diag_examples.len() < 400 {
                self.diag_examples.push(text.clone());
            }
        }
        for example in &other.examples {
            self.example(example.clone());
        }
        self.games += other.games;
        self.rejected += other.rejected;
        for (name, value) in &other.counts {
            *self.counts.entry(name.clone()).or_default() += value;
        }
        for (name, value) in &other.sums {
            *self.sums.entry(name.clone()).or_default() += value;
        }
        for (name, value) in &other.paired {
            let paired = self.paired.entry(name.clone()).or_default();
            paired.n += value.n;
            paired.sum += value.sum;
            paired.flips += value.flips;
            paired.games += value.games;
            paired.squares += value.squares;
        }
    }

    #[allow(clippy::cast_precision_loss, reason = "Pair counts, far below 2^52")]
    pub fn report(&self) -> Value {
        let paired: BTreeMap<&String, Value> = self
            .paired
            .iter()
            .map(|(name, paired)| {
                // The sum over its game-clustered standard error.
                let z = if paired.squares > 0.0 {
                    paired.sum / paired.squares.sqrt()
                } else {
                    0.0
                };
                (
                    name,
                    json!({"pairs": paired.n, "games": paired.games, "flips": paired.flips,
                        "sum": paired.sum, "mean": paired.sum / paired.n.max(1) as f64,
                        "z_clustered_by_game": z}),
                )
            })
            .collect();
        json!({"games": self.games, "rejected": self.rejected,
            "counts": self.counts, "sums": self.sums, "paired": paired,
            "examples": self.examples,
            "agreement": super::agree::report(self, &super::situation::PART_NAMES, &super::situation::variant_names())})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairs_cluster_by_game() {
        let mut stats = Stats::default();
        stats.pair("d", 1.0);
        stats.pair("d", 1.0);
        stats.close_game();
        stats.pair("d", -1.0);
        stats.pair("d", 0.0);
        stats.close_game();
        let paired = stats.paired["d"];
        assert_eq!((paired.n, paired.flips, paired.games), (4, 3, 2));
        assert!((paired.sum - 1.0).abs() < 1e-9);
        // Game sums 2 and -1: squares 5, where four independent pairs give 3.
        assert!((paired.squares - 5.0).abs() < 1e-9);
    }
}
