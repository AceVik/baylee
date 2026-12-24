//! Reach counts a list once per method, regardless of how many changes
//! or controls it contributes. Report families from the underlying lists,
//! never by summing distinct counts across overlapping groups.
use super::{
    CardIndex, Changes, Count, Counts, Package, Proposals, Result, ensure, proposals, strip_basics,
};
use std::collections::BTreeMap;

mod survey;
#[cfg(test)]
mod tests;

#[derive(Default)]
struct Method {
    totals: Changes,
    reached: Count,
    by_pairs: BTreeMap<usize, Count>,
}

impl Method {
    fn add(&mut self, family: u64, places: u32, row: &Changes) {
        let total = &mut self.totals;
        total.gains += row.gains;
        total.fixed += row.fixed;
        total.observed += row.observed;
        total.unresolved += row.unresolved;
        total.missing += row.missing;
        total.matched += row.matched;
        // Distinct within one proposal only. The same change on a
        // different list contributes a new observation.
        total.distinct_controls += row.distinct_controls;
        total.pairs += row.pairs;
        if row.matched > 0 {
            self.reached.add(family, places);
        }
        self.by_pairs
            .entry(row.pairs)
            .or_default()
            .add(family, places);
    }

    fn check(&self, lists: usize) -> Result<()> {
        let c = &self.totals;
        ensure!(c.gains == c.fixed + c.observed + c.unresolved + c.missing + c.matched);
        ensure!(c.matched <= c.pairs && c.distinct_controls <= c.pairs);
        let mut seen = 0;
        let mut reached = 0;
        let mut pairs = 0;
        for (&n, count) in &self.by_pairs {
            let rows = count.totals().1;
            seen += rows;
            if n > 0 {
                reached += rows;
                pairs += n * rows;
            }
        }
        ensure!(seen == lists && reached == self.reached.totals().1 && pairs == c.pairs);
        Ok(())
    }
}

#[derive(Default)]
struct Summary {
    all: Count,
    unsupported: Count,
    empty: Count,
    forced: Count,
    choices: Count,
    even: Method,
    pips: Method,
    frozen: Method,
    // Pips is structurally unable to match. For the other two, joint
    // reach requires matches on the same list, not the same exchange.
    either: Count,
    both: Count,
}

impl Summary {
    fn add(&mut self, family: u64, places: u32, proposal: &Proposals) -> Result<()> {
        match proposal {
            Proposals::Abstained(Package::Unsupported) => self.unsupported.add(family, places),
            Proposals::Abstained(Package::NoSlots) if places == 0 => self.empty.add(family, places),
            Proposals::Abstained(reason) => anyhow::bail!("unexpected exclusion {reason:?}"),
            Proposals::Forced => self.forced.add(family, places),
            Proposals::Choice { even, pips, frozen } => {
                self.choices.add(family, places);
                self.even.add(family, places, even);
                self.pips.add(family, places, pips);
                self.frozen.add(family, places, frozen);
                if even.matched > 0 || frozen.matched > 0 {
                    self.either.add(family, places);
                }
                if even.matched > 0 && frozen.matched > 0 {
                    self.both.add(family, places);
                }
            }
        }
        self.all.add(family, places);
        Ok(())
    }

    fn check(&self) -> Result<()> {
        let choices = self.choices.totals().1;
        let parts = [&self.unsupported, &self.empty, &self.forced, &self.choices];
        ensure!(self.all.totals().1 == parts.iter().map(|x| x.totals().1).sum::<usize>());
        ensure!(self.all.totals().0 == parts.iter().map(|x| x.totals().0).sum::<u64>());
        for method in [&self.even, &self.pips, &self.frozen] {
            method.check(choices)?;
        }
        ensure!(self.pips.totals.matched == 0 && self.pips.totals.missing == 0);
        ensure!(
            self.either.totals().1 + self.both.totals().1
                == self.even.reached.totals().1 + self.frozen.reached.totals().1
        );
        Ok(())
    }
}

fn record(
    groups: &mut BTreeMap<String, Summary>,
    family: u64,
    full: &Counts,
    format: &str,
    leaders: &[CardIndex],
) -> Result<()> {
    ensure!(format != "all");
    let (rest, places) = strip_basics(full)?;
    let proposal = proposals(&rest, places, format, leaders)?;
    for name in ["all", format] {
        groups
            .entry(name.to_owned())
            .or_default()
            .add(family, places, &proposal)?;
    }
    Ok(())
}
