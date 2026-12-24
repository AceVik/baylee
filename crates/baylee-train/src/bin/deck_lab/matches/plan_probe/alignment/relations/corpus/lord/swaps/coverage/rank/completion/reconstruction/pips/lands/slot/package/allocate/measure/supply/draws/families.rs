//! Both windows and all methods share one inclusion decision per list
//! and metric. Within each family give equal weight to eligible lists,
//! then give equal weight to the represented families.
use super::{DrawList, Result, Row, ensure};
use std::collections::BTreeMap;

mod survey;

type Rates<const N: usize> = [[f64; 2]; N];

#[derive(Default)]
struct Metric<const N: usize> {
    families: BTreeMap<u64, Vec<Rates<N>>>,
    copies: u64,
    missing_lists: u32,
}

#[derive(Debug, PartialEq)]
struct Estimate<const N: usize> {
    copies: u64,
    lists: u32,
    missing_lists: u32,
    families: u32,
    missing_families: u32,
    mean: Option<Rates<N>>,
}

fn average<const N: usize>(items: impl Iterator<Item = Rates<N>>) -> Option<Rates<N>> {
    let mut sums = [[0.; 2]; N];
    let mut count = 0u32;
    for item in items {
        count += 1;
        for (sum, rates) in sums.iter_mut().zip(item) {
            sum[0] += rates[0];
            sum[1] += rates[1];
        }
    }
    (count != 0).then(|| sums.map(|pair| pair.map(|x| x / f64::from(count))))
}

impl<const N: usize> Metric<N> {
    fn add(&mut self, family: u64, observations: [(u32, Option<[f64; 2]>); N]) -> Result<()> {
        let copies = observations
            .first()
            .ok_or_else(|| anyhow::anyhow!("empty comparison"))?
            .0;
        ensure!(
            observations
                .iter()
                .all(|(n, v)| *n == copies && v.is_some() == (copies > 0))
        );
        if copies == 0 {
            self.families.entry(family).or_default();
            self.missing_lists += 1;
        } else {
            let rates = observations.map(|(_, v)| v.expect("positive copy count has both windows"));
            ensure!(
                rates
                    .iter()
                    .all(|&[early, late]| (0.0..=1.0).contains(&early)
                        && (0.0..=1.0).contains(&late)
                        && early <= late + 1e-12)
            );
            self.families.entry(family).or_default().push(rates);
            self.copies += u64::from(copies);
        }
        Ok(())
    }

    fn estimate(&self) -> Result<Estimate<N>> {
        let mut lists = 0;
        let mut missing_families = 0;
        for rows in self.families.values() {
            lists += u32::try_from(rows.len())?;
            missing_families += u32::from(rows.is_empty());
        }
        let families = u32::try_from(self.families.len())? - missing_families;
        let mean = average(
            self.families
                .values()
                .filter_map(|rows| average(rows.iter().copied())),
        );
        ensure!(mean.is_some() == (families > 0) && (lists > 0) == (self.copies > 0));
        Ok(Estimate {
            copies: self.copies,
            lists,
            missing_lists: self.missing_lists,
            families,
            missing_families,
            mean,
        })
    }
}

// Index zero covers all eligible copies. The rest are mana values 1..=4.
#[derive(Default)]
struct Cohort<const N: usize>([Metric<N>; 5]);

impl<const N: usize> Cohort<N> {
    fn add(&mut self, family: u64, lists: [&DrawList; N]) -> Result<()> {
        ensure!(N > 0 && lists.iter().all(|l| lists[0].same_population(l)));
        let metrics = lists.map(DrawList::metrics);
        for (i, metric) in self.0.iter_mut().enumerate() {
            metric.add(family, metrics.map(|list| list[i]))?;
        }
        Ok(())
    }
}

#[derive(Default)]
struct Groups {
    forced: Cohort<1>,
    // Same order everywhere: even, pips, frozen.
    choice: Cohort<3>,
    excluded: usize,
}

impl Groups {
    fn add(&mut self, family: u64, row: &Row) -> Result<()> {
        match row {
            Row::Excluded(_) => self.excluded += 1,
            Row::Forced(only) => self.forced.add(family, [only])?,
            Row::Choice(c) => self.choice.add(family, [&c.even, &c.pips, &c.frozen])?,
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Counts, paired};
    use super::*;
    use baylee_core::generated::index::{
        COUNTERSPELL, KRENKO_MOB_BOSS, LIGHTNING_BOLT, SHIVAN_DRAGON, WASTES,
    };

    fn miss(other: u32, mountains: u32, k: u32) -> f64 {
        (0..k)
            .map(|i| f64::from(other - mountains - i) / f64::from(other - i))
            .product()
    }

    #[test]
    fn reject_unpaired_or_impossible_rates_before_counting() -> Result<()> {
        let mut m = Metric::<3>::default();
        let ok = (1, Some([0.25, 0.5]));
        for bad in [
            (0, None),
            (1, None),
            (2, ok.1),
            (1, Some([0.5, 0.25])),
            (1, Some([0., f64::NAN])),
        ] {
            assert!(m.add(1, [ok, bad, ok]).is_err());
        }
        let e = m.estimate()?;
        assert_eq!(
            (
                e.copies,
                e.lists,
                e.families,
                e.missing_lists,
                e.missing_families
            ),
            (0, 0, 0, 0, 0)
        );
        Ok(())
    }

    #[test]
    fn different_main_sizes_and_family_sizes_get_their_own_denominators() -> Result<()> {
        let mut g = Groups::default();
        for (family, wastes, open) in [(1, 35, 24), (1, 0, 60), (2, 0, 59)] {
            let mut rest = Counts::from([(LIGHTNING_BOLT, 1)]);
            if wastes != 0 {
                rest.insert(WASTES, wastes);
            }
            g.add(family, &paired(&rest, open, "constructed", &[])?)?;
        }
        // One family has a missing sibling. A third has no usable price.
        let missing = paired(&Counts::from([(SHIVAN_DRAGON, 1)]), 59, "constructed", &[])?;
        for family in [1, 3] {
            g.add(family, &missing)?;
        }
        let all = g.choice.0[0].estimate()?;
        assert_eq!(
            (
                all.copies,
                all.lists,
                all.missing_lists,
                all.families,
                all.missing_families
            ),
            (3, 3, 2, 2, 1)
        );
        assert_eq!(all, g.choice.0[1].estimate()?);
        let [even, pips, _] = all.mean.unwrap();
        for (i, k) in [6, 7].into_iter().enumerate() {
            let expected = 1. - (miss(59, 5, k) + miss(60, 12, k) + 2. * miss(59, 12, k)) / 4.;
            assert!((even[i] - expected).abs() < 1e-12);
            assert!((pips[i] - (1. - miss(59, 24, k) / 4.)).abs() < 1e-12);
        }
        for m in &g.choice.0[2..] {
            let e = m.estimate()?;
            assert_eq!((e.mean, e.missing_lists, e.missing_families), (None, 5, 3));
        }
        Ok(())
    }

    #[test]
    fn forced_and_missing_value_classes_never_replace_a_choice() -> Result<()> {
        let mut g = Groups::default();
        let red = Counts::from([(LIGHTNING_BOLT, 1)]);
        g.add(5, &paired(&red, 98, "commander", &[KRENKO_MOB_BOSS])?)?;
        g.add(6, &paired(&Counts::new(), 0, "constructed", &[])?)?;
        g.add(
            7,
            &paired(&Counts::from([(COUNTERSPELL, 2)]), 58, "constructed", &[])?,
        )?;
        g.add(7, &paired(&red, 59, "constructed", &[])?)?;
        assert_eq!(g.excluded, 1);
        assert_eq!(g.forced.0[0].estimate()?.mean, Some([[1., 1.]]));
        assert_eq!(g.choice.0[0].estimate()?.copies, 3);
        for (i, n) in [(1, 1), (2, 2)] {
            let e = g.choice.0[i].estimate()?;
            assert_eq!(
                (
                    e.copies,
                    e.lists,
                    e.missing_lists,
                    e.families,
                    e.missing_families
                ),
                (n, 1, 1, 1, 0)
            );
        }
        Ok(())
    }
}
