//! Both G3 splits use train decks. Validation must be independent of
//! training even for decks and deals that never made it into a record.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::RangeInclusive;

use anyhow::{Context as _, ensure};
use baylee_train::decksplit::{NEAR, share};
use serde_json::Value;

#[derive(Default)]
pub(crate) struct TrainPool {
    decks: BTreeMap<String, BTreeSet<u32>>,
    seeds: Vec<RangeInclusive<u64>>,
}

impl TrainPool {
    /// The converter reads all training runs before any validation run.
    pub(crate) fn check_run(
        &mut self,
        run: &Value,
        validation: bool,
    ) -> anyhow::Result<RangeInclusive<u64>> {
        super::admit(run)?;
        self.check_split(run, validation)
    }

    fn check_split(
        &mut self,
        run: &Value,
        validation: bool,
    ) -> anyhow::Result<RangeInclusive<u64>> {
        let range = seed_range(run)?;
        if validation {
            for other in &self.seeds {
                ensure!(
                    range.end() < other.start() || other.end() < range.start(),
                    "validation table seeds {range:?} overlap training {other:?}"
                );
            }
        } else {
            self.seeds.push(range.clone());
        }
        for deck in run["decks"].as_array().context("missing deck pool")? {
            let key = deck["key"].as_str().context("missing deck key")?;
            let distinct = deck["cards"]
                .as_array()
                .context("missing deck cards")?
                .iter()
                .map(|card| card.as_u64().and_then(|n| u32::try_from(n).ok()))
                .collect::<Option<BTreeSet<_>>>()
                .context("invalid card index")?;
            ensure!(!distinct.is_empty(), "deck {key} has no cards");
            if validation {
                // Identical multisets also have identical distinct sets.
                for (id, cards) in &self.decks {
                    ensure!(
                        id != key && share(cards, &distinct) < NEAR,
                        "validation deck {key} overlaps training deck {id} by key or at least {NEAR} of distinct cards"
                    );
                }
            } else if let Some(previous) = self.decks.insert(key.to_owned(), distinct) {
                ensure!(
                    previous == self.decks[key],
                    "training deck {key} changes between runs"
                );
            }
        }
        Ok(range)
    }
}

/// eval4 rotates focal seats at one table before advancing the shuffle.
fn seed_range(run: &Value) -> anyhow::Result<RangeInclusive<u64>> {
    let first = run["first_seed"].as_u64().context("missing first_seed")?;
    let offset = run["deal_offset"].as_u64().context("missing deal_offset")?;
    let count = run["planned_deals"]
        .as_u64()
        .filter(|&n| n > 0)
        .context("no planned deals")?;
    let seats = run["seats"]
        .as_u64()
        .filter(|n| (2..=8).contains(n))
        .context("invalid seats")?;
    let last = offset
        .checked_add(count - 1)
        .context("deal range overflow")?;
    let seed = |deal| {
        first
            .checked_add(deal / seats)
            .context("seed range overflow")
    };
    Ok(seed(offset)?..=seed(last)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn run(key: &str, cards: &[u32], seed: u64) -> Value {
        json!({"decks": [{"key": key, "cards": cards}], "first_seed": seed,
            "deal_offset": 1, "planned_deals": 4, "seats": 2})
    }

    #[test]
    fn validation_excludes_the_whole_training_pool_by_key_cards_and_near_match() {
        let mut pool = TrainPool::default();
        let mut train = run("a", &[1, 2, 2, 3, 4], 10);
        train["decks"]
            .as_array_mut()
            .unwrap()
            .push(json!({"key": "other", "cards": [8, 9]}));
        pool.check_split(&train, false).unwrap();
        for held in [
            run("a", &[11], 20),
            run("b", &[2, 1, 2, 4, 3], 20),
            run("b", &[1, 2, 3, 4, 5], 20),
            run("b", &[9, 8], 20),
            run("b", &[], 20),
        ] {
            assert!(pool.check_split(&held, true).is_err());
        }
        pool.check_split(&run("b", &[1, 2, 3, 5], 20), true)
            .unwrap();
    }

    #[test]
    fn disjoint_table_seeds_include_partial_rotations_at_either_end() {
        let mut pool = TrainPool::default();
        assert_eq!(
            pool.check_split(&run("a", &[1], 10), false).unwrap(),
            10..=12
        );
        for seed in [8, 10, 12, u64::MAX] {
            assert!(pool.check_split(&run("b", &[2], seed), true).is_err());
        }
        for seed in [7, 13] {
            pool.check_split(&run("b", &[2], seed), true).unwrap();
        }
    }
}
