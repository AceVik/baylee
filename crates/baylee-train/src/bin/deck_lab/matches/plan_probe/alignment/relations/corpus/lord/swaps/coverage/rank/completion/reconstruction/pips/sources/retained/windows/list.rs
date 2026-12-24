//! Exact counts within one printed mana value and sample size. Across
//! values each physical spell contributes one conditional probability,
//! regardless of the number of ways to draw the other cards.
use super::super::{Coverage, ensure};
use super::{BTreeMap, CardIndex, Result, Window, windows};

#[derive(Default, Debug, PartialEq, Eq)]
struct Bucket {
    copies: u32,
    counts: [(u128, u128); 2],
}

impl Bucket {
    fn add(&mut self, copies: u32, counts: [(u128, u128); 2], covered: bool) -> Result<()> {
        // A feasible fixed payment uses at most four sources, all of
        // which fit in either sample. Any hit proves static feasibility.
        for ((hits, total), (n, d)) in self.counts.iter_mut().zip(counts) {
            ensure!(d > 0 && n <= d && (n > 0) == covered);
            ensure!(*total == u128::from(self.copies) * d);
            // At most 250 copies times choose(249,10) per bucket.
            *hits += u128::from(copies) * n;
            *total += u128::from(copies) * d;
        }
        self.copies += copies;
        Ok(())
    }

    #[expect(
        clippy::cast_precision_loss,
        reason = "only the reported probability rounds, both exact counts stay in the bucket"
    )]
    fn mean(&self) -> Option<[f64; 2]> {
        (self.copies > 0).then(|| self.counts.map(|(n, d)| n as f64 / d as f64))
    }
}

#[derive(Default, Debug, PartialEq, Eq)]
pub(crate) struct List {
    by_value: [Bucket; 4],
    free: u32,
    above_four: u32,
    // Retained cards outside the fixed printed cost model, including
    // retained lands. The added basics are only in the drawn population.
    outside: u32,
}

impl List {
    pub(crate) fn read(
        rest: &BTreeMap<CardIndex, u32>,
        fill: [u32; 5],
        after: &BTreeMap<CardIndex, Coverage>,
    ) -> Result<Self> {
        Ok(Self::with_windows(rest, fill, after)?.0)
    }

    /// Keep the exact per-copy events behind each bucket for exchange
    /// comparisons. The aggregated survey can drop them immediately.
    pub(crate) fn with_windows(
        rest: &BTreeMap<CardIndex, u32>,
        fill: [u32; 5],
        after: &BTreeMap<CardIndex, Coverage>,
    ) -> Result<(Self, BTreeMap<CardIndex, Window>)> {
        let rows = windows(rest, fill)?;
        ensure!(rows.keys().eq(rest.keys()) && after.keys().all(|id| rest.contains_key(id)));
        let mut list = Self::default();
        for (&id, &window) in &rows {
            let copies = rest[&id];
            match (window, after.get(&id)) {
                (Window::Outside, None) => list.outside += copies,
                (Window::Free, Some(Coverage::NoCost)) => list.free += copies,
                (Window::AboveFour(5..), Some(Coverage::Reserve(_) | Coverage::Unknown)) => {
                    list.above_four += copies;
                }
                (
                    Window::Fixed { value, counts },
                    Some(c @ (Coverage::Reserve(_) | Coverage::Unknown)),
                ) => {
                    list.by_value[value - 1].add(
                        copies,
                        counts,
                        matches!(c, Coverage::Reserve(_)),
                    )?;
                }
                _ => anyhow::bail!("static and sampled cost classes differ"),
            }
        }
        ensure!(
            list.copies() + list.free + list.above_four + list.outside
                == rest.values().sum::<u32>()
        );
        Ok((list, rows))
    }

    pub(crate) fn copies(&self) -> u32 {
        self.by_value.iter().map(|b| b.copies).sum()
    }

    pub(crate) fn metrics(&self) -> [(u32, Option<[f64; 2]>); 5] {
        std::array::from_fn(|i| {
            if i == 0 {
                (self.copies(), self.mean())
            } else {
                let bucket = &self.by_value[i - 1];
                (bucket.copies, bucket.mean())
            }
        })
    }

    pub(crate) fn counts(&self) -> [[(u128, u128); 2]; 4] {
        self.by_value.each_ref().map(|b| b.counts)
    }

    pub(crate) fn same_population(&self, other: &Self) -> bool {
        self.free == other.free
            && self.outside == other.outside
            && self.above_four == other.above_four
            && self.copies() == other.copies()
            && self.by_value.iter().zip(&other.by_value).all(|(a, b)| {
                a.copies == b.copies && a.counts.map(|(_, d)| d) == b.counts.map(|(_, d)| d)
            })
    }

    pub(crate) fn mean(&self) -> Option<[f64; 2]> {
        let copies = self.copies();
        if copies == 0 {
            return None;
        }
        let mut sums = [0.; 2];
        for b in &self.by_value {
            if let Some(means) = b.mean() {
                for (sum, m) in sums.iter_mut().zip(means) {
                    *sum += f64::from(b.copies) * m;
                }
            }
        }
        Some(sums.map(|total| total / f64::from(copies)))
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::capacities;
    use super::super::tests::{FILL, rest};
    use super::*;
    use baylee_core::generated::index::{
        AZORIUS_CHARM, COUNTERSPELL, FIREBALL, KARN_SILVER_GOLEM, MANA_VAULT, ORNITHOPTER, WASTES,
    };

    fn check(list: &List, expected: [f64; 2]) {
        for (a, b) in list.mean().unwrap().into_iter().zip(expected) {
            assert!((a - b).abs() < 1e-12);
        }
    }

    #[test]
    fn each_copy_has_equal_weight_across_different_sample_sizes() -> Result<()> {
        let mut deck = rest(WASTES);
        let list = List::read(&deck, FILL, &capacities(&deck, FILL)?)?;
        assert_eq!(
            (list.copies(), list.free, list.above_four, list.outside),
            (5, 1, 1, 2)
        );
        // Two WU and one UU. Never pool their denominators with the
        // generic one-mana spell or the four-mana spell.
        assert_eq!(
            list.by_value[1],
            Bucket {
                copies: 3,
                counts: [(252, 360), (112, 135)]
            }
        );
        assert_eq!(list.by_value[2].mean(), None);
        check(&list, [388. / 525., 202. / 225.]);
        deck.remove(&ORNITHOPTER);
        deck.insert(MANA_VAULT, 1);
        let same = List::read(&deck, FILL, &capacities(&deck, FILL)?)?;
        assert_eq!(same.copies(), 6);
        assert_eq!(
            same.by_value[0],
            Bucket {
                copies: 2,
                counts: [(418, 420), (240, 240)]
            }
        );
        check(&same, [197. / 252., 247. / 270.]);
        Ok(())
    }

    #[test]
    fn missing_price_is_distinct_from_zero_successes() -> Result<()> {
        let mut deck = BTreeMap::from([(KARN_SILVER_GOLEM, 1), (FIREBALL, 5), (ORNITHOPTER, 3)]);
        let none = List::read(&deck, FILL, &capacities(&deck, FILL)?)?;
        assert_eq!(
            (none.mean(), none.above_four, none.outside, none.free),
            (None, 1, 5, 3)
        );
        deck.insert(COUNTERSPELL, 1);
        let mut after = capacities(&deck, FILL)?;
        let zero = List::read(&deck, FILL, &after)?;
        assert_eq!(zero.mean(), Some([0., 0.]));
        after.insert(COUNTERSPELL, Coverage::Reserve(0));
        assert!(List::read(&deck, FILL, &after).is_err());
        Ok(())
    }

    #[test]
    fn large_populations_keep_exact_counts_until_reporting() -> Result<()> {
        use baylee_core::generated::index::THOUGHT_KNOT_SEER;
        let deck = BTreeMap::from([(THOUGHT_KNOT_SEER, 246), (WASTES, 1)]);
        let fill = [3, 0, 0, 0, 0];
        let list = List::read(&deck, fill, &capacities(&deck, fill)?)?;
        assert!(list.by_value[3].counts[1].1 > u128::from(u64::MAX));
        // All four specific sources must be among k of the remaining
        // 249 cards. Compare to the direct inclusion probability.
        check(
            &list,
            [9.0, 10.0]
                .map(|k| k * (k - 1.0) * (k - 2.0) * (k - 3.0) / (249.0 * 248.0 * 247.0 * 246.0)),
        );
        Ok(())
    }

    #[test]
    fn notice_population_drift_even_when_the_total_stays_constant() -> Result<()> {
        let deck = rest(WASTES);
        let after = capacities(&deck, FILL)?;
        let a = List::read(&deck, FILL, &after)?;
        let mut b = List::read(&deck, FILL, &after)?;
        b.by_value[1].counts[1].1 += 1;
        assert!(!a.same_population(&b));
        b.by_value[1].counts[1].1 -= 1;
        b.by_value.swap(0, 3);
        assert!(!a.same_population(&b));
        b.by_value.swap(0, 3);
        b.free -= 1;
        b.outside += 1;
        assert!(!a.same_population(&b));
        Ok(())
    }

    #[test]
    fn reject_mismatched_static_counts_and_denominators() -> Result<()> {
        let deck = rest(WASTES);
        let mut after = capacities(&deck, FILL)?;
        after.remove(&AZORIUS_CHARM);
        assert!(List::read(&deck, FILL, &after).is_err());
        let mut b = Bucket::default();
        b.add(2, [(1, 10), (2, 5)], true)?;
        assert!(b.add(1, [(1, 9), (2, 5)], true).is_err());
        Ok(())
    }
}
