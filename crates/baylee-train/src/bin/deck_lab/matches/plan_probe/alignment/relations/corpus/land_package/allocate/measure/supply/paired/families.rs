//! Average each list's fraction inside its family, then give every
//! represented family equal weight. Keep the pooled counts separately.
//! An absent denominator drops only this metric, never the entire list.
use super::{Base, Outcome, Result, Row, ensure};
use std::collections::BTreeMap;

mod survey;

#[cfg(test)]
mod tests;

#[derive(Default)]
struct Family {
    sum: f64,
    observed: u32,
    missing: u32,
}

#[derive(Default)]
struct Ratio {
    numerator: u64,
    denominator: u64,
    families: BTreeMap<u64, Family>,
}

#[derive(Debug)]
struct Estimate {
    pooled: (u64, u64),
    lists: u32,
    families: u32,
    missing_lists: u32,
    missing_families: u32,
    mean: Option<f64>,
}

impl Ratio {
    fn add(&mut self, family: u64, n: u32, total: u32) -> Result<()> {
        ensure!(n <= total);
        let f = self.families.entry(family).or_default();
        if total == 0 {
            f.missing += 1;
        } else {
            f.sum += f64::from(n) / f64::from(total);
            f.observed += 1;
            self.numerator += u64::from(n);
            self.denominator += u64::from(total);
        }
        Ok(())
    }

    fn estimate(&self) -> Estimate {
        let mut sum = 0.0;
        let mut families = 0;
        let mut missing_families = 0;
        let mut lists = 0;
        let mut missing_lists = 0;
        for f in self.families.values() {
            lists += f.observed;
            missing_lists += f.missing;
            // A family with both usable and omitted lists still counts once.
            if f.observed == 0 {
                missing_families += 1;
            } else {
                sum += f.sum / f64::from(f.observed);
                families += 1;
            }
        }
        Estimate {
            pooled: (self.numerator, self.denominator),
            lists,
            families,
            missing_lists,
            missing_families,
            mean: (families > 0).then(|| sum / f64::from(families)),
        }
    }
}

#[derive(Default)]
struct Method {
    without_fixed: Ratio,
    main_only: Ratio,
    leaders_only: Ratio,
    both: Ratio,
    unobserved: Ratio,
    covered_before: Ratio,
    newly_covered: Ratio,
    covered_after: Ratio,
    unresolved: Ratio,
    free: u64,
    outside: u64,
}

impl Method {
    fn add(&mut self, family: u64, base: &Base, out: &Outcome) -> Result<()> {
        let p = &out.places;
        ensure!(base.open > 0 && p.fixed_main + out.without_fixed() == base.open);
        ensure!(out.newly_covered + out.still_unresolved == base.unresolved);
        self.without_fixed
            .add(family, out.without_fixed(), base.open)?;
        self.main_only.add(family, p.main_only, base.open)?;
        self.leaders_only.add(family, p.leaders_only, base.open)?;
        self.both.add(family, p.both, base.open)?;
        self.unobserved.add(family, p.unobserved, base.open)?;

        let (after, total) = out.covered_after(base).unwrap_or_default();
        self.covered_before.add(family, base.covered, total)?;
        self.newly_covered.add(family, out.newly_covered, total)?;
        self.covered_after.add(family, after, total)?;
        self.unresolved.add(family, out.still_unresolved, total)?;
        self.free += u64::from(base.free);
        self.outside += u64::from(base.outside);
        Ok(())
    }
}

#[derive(Default)]
struct Cohorts {
    forced: Method,
    even: Method,
    pips: Method,
    frozen: Method,
    excluded: usize,
}

impl Cohorts {
    // Pass the same complete row to the global and per-format cohorts.
    // Never combine already averaged format summaries.
    fn add(&mut self, family: u64, row: &Row) -> Result<()> {
        match row {
            Row::Excluded(_) => self.excluded += 1,
            Row::Forced { base, only } => self.forced.add(family, base, only)?,
            Row::Choice {
                base,
                even,
                pips,
                frozen,
            } => {
                self.even.add(family, base, even)?;
                self.pips.add(family, base, pips)?;
                self.frozen.add(family, base, frozen)?;
            }
        }
        Ok(())
    }
}
