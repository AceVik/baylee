//! Commander reach per proposal rule. Family counts are distinct within
//! each group. Neither families nor overlapping observations are additive.
use super::super::super::super::super::super::Count;
use super::{BTreeSet, Observation, Observation::*, Reach, Result, Rule};
use anyhow::ensure;
use std::collections::BTreeMap;

mod admission;

pub(in super::super) use admission::{fixture, preflight};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum Kind {
    Abstained,
    Forced,
    Choice,
}

fn validate(seen: &BTreeSet<Observation>) -> Result<()> {
    let has = |o| seen.contains(&o);
    ensure!(
        has(StaticLeader)
            || has(MeasuredLeader)
            || has(UnconfirmedLeader)
            || has(UnconfirmedStaticLeader)
            || has(OutsideLeader)
            || has(ZeroValueLeader)
    );
    ensure!(!has(StaticReserveChange) || has(StaticLeader));
    ensure!(!(has(MeasuredReserveChange) || has(DrawChange)) || has(MeasuredLeader));
    ensure!(
        has(AnyLeaderChange)
            == (has(StaticReserveChange) || has(MeasuredReserveChange) || has(DrawChange))
    );
    ensure!(!has(WithinLeader) || has(DrawChange));
    for conflict in [
        MainGainLeaderLoss,
        LeaderGainMainLoss,
        BetweenLeaders,
        WithinLeader,
    ] {
        ensure!(!has(conflict) || has(AnyLeaderChange));
    }
    Ok(())
}

#[derive(Default)]
struct Method {
    registrations: BTreeMap<String, (u64, u32, Kind)>,
    all: Count,
    abstained: Count,
    forced: Count,
    choices: Count,
    observations: BTreeMap<Observation, Count>,
}

impl Method {
    fn add(&mut self, id: &str, family: u64, places: u32, row: &Reach) -> Result<()> {
        ensure!(!id.is_empty() && !self.registrations.contains_key(id));
        let kind = match row {
            Reach::Abstained => Kind::Abstained,
            Reach::Forced => Kind::Forced,
            Reach::Choice(seen) => {
                validate(seen)?;
                Kind::Choice
            }
        };
        ensure!(places > 0 || kind == Kind::Abstained);
        self.registrations
            .insert(id.to_owned(), (family, places, kind));
        self.all.add(family, places);
        match row {
            Reach::Abstained => self.abstained.add(family, places),
            Reach::Forced => self.forced.add(family, places),
            Reach::Choice(seen) => {
                self.choices.add(family, places);
                for &o in seen {
                    self.observations.entry(o).or_default().add(family, places);
                }
            }
        }
        Ok(())
    }

    fn check(&self) -> Result<()> {
        // Reconstruct each denominator from the unique list registrations.
        let mut all = Count::default();
        let mut abstained = Count::default();
        let mut forced = Count::default();
        let mut choices = Count::default();
        for &(family, places, kind) in self.registrations.values() {
            all.add(family, places);
            match kind {
                Kind::Abstained => abstained.add(family, places),
                Kind::Forced => forced.add(family, places),
                Kind::Choice => choices.add(family, places),
            }
        }
        for (expected, actual) in [
            (all, &self.all),
            (abstained, &self.abstained),
            (forced, &self.forced),
            (choices, &self.choices),
        ] {
            ensure!(expected.totals() == actual.totals());
        }
        let (slots, lists, families) = self.choices.totals();
        for count in self.observations.values() {
            let (n, l, f) = count.totals();
            ensure!(n <= slots && l <= lists && f <= families);
        }
        Ok(())
    }
}

#[derive(Default)]
struct Summary {
    even: Method,
    pips: Method,
    frozen: Method,
}

impl Summary {
    fn add(&mut self, rule: Rule, id: &str, family: u64, places: u32, row: &Reach) -> Result<()> {
        let method = match rule {
            Rule::Even => &mut self.even,
            Rule::Pips => &mut self.pips,
            Rule::Frozen => &mut self.frozen,
        };
        method.add(id, family, places, row)
    }

    fn check(&self) -> Result<()> {
        for method in [&self.even, &self.pips, &self.frozen] {
            method.check()?;
            ensure!(method.registrations == self.even.registrations);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Counts, reach};
    use super::*;
    use baylee_core::generated::index::{
        COUNTERSPELL, ESIOR_WARDWING_FAMILIAR as ESIOR, KEDISS_EMBERCLAW_FAMILIAR as KEDISS,
        LIGHTNING_BOLT as BOLT, WASTES,
    };

    #[test]
    fn overlaps_share_a_denominator_and_repeated_families_count_once() -> Result<()> {
        let rest = Counts::from([(COUNTERSPELL, 1), (BOLT, 1), (WASTES, 90)]);
        let mut s = Summary::default();
        for rule in [Rule::Even, Rule::Pips, Rule::Frozen] {
            let row = reach(&rest, 6, &[ESIOR, KEDISS], rule)?;
            s.add(rule, "a", 7, 6, &row)?;
            s.add(rule, "b", 7, 6, &row)?;
            s.add(rule, "c", 7, 0, &Reach::Abstained)?;
            s.add(rule, "d", 8, 24, &Reach::Forced)?;
            assert!(s.add(rule, "a", 9, 24, &Reach::Forced).is_err());
        }
        s.check()?;
        for method in [&s.even, &s.pips, &s.frozen] {
            assert_eq!(method.all.totals(), (36, 4, 2));
            assert_eq!(method.choices.totals(), (12, 2, 1));
            assert_eq!(method.abstained.totals(), (0, 1, 1));
            assert_eq!(method.forced.totals(), (24, 1, 1));
            for o in [BetweenLeaders, MainGainLeaderLoss, LeaderGainMainLoss] {
                assert_eq!(method.observations[&o].totals(), (12, 2, 1));
            }
        }
        s.even.choices.add(7, 6);
        assert!(s.check().is_err());
        Ok(())
    }

    #[test]
    fn shared_lists_do_not_pool_rule_specific_changes() -> Result<()> {
        let mut s = Summary::default();
        let changed = Reach::Choice(BTreeSet::from([
            StaticLeader,
            StaticReserveChange,
            AnyLeaderChange,
        ]));
        let equal = Reach::Choice(BTreeSet::from([StaticLeader]));
        let unknown = Reach::Choice(BTreeSet::from([UnconfirmedStaticLeader]));
        s.add(Rule::Even, "a", 3, 6, &changed)?;
        s.add(Rule::Pips, "a", 3, 6, &equal)?;
        s.add(Rule::Frozen, "a", 3, 6, &unknown)?;
        s.check()?;
        assert_eq!(s.even.observations[&AnyLeaderChange].totals(), (6, 1, 1));
        assert!(!s.pips.observations.contains_key(&AnyLeaderChange));
        assert!(!s.frozen.observations.contains_key(&StaticLeader));
        assert_eq!(
            s.frozen.observations[&UnconfirmedStaticLeader].totals(),
            (6, 1, 1)
        );
        Ok(())
    }

    #[test]
    fn same_totals_cannot_hide_different_registrations() -> Result<()> {
        let mut s = Summary::default();
        let bad = Reach::Choice(BTreeSet::from([MeasuredLeader, BetweenLeaders]));
        assert!(s.add(Rule::Even, "a", 1, 6, &bad).is_err());
        let measured = Reach::Choice(BTreeSet::from([MeasuredLeader]));
        s.add(Rule::Even, "a", 1, 6, &measured)?;
        s.add(Rule::Pips, "a", 1, 6, &measured)?;
        assert!(s.check().is_err());
        s.add(Rule::Frozen, "other", 1, 6, &measured)?;
        assert!(s.check().is_err());
        Ok(())
    }
}
