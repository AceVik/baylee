//! Aggregate list-local counts, never deck identities. Each positive
//! category records the list once, independently of other categories.
use super::super::super::super::super::super::super::super::{Count, LEARNING_TOTALS};
use super::{Comparison, Keys, Mains, Method, Result, Roster, Usage, ensure, usage};
use std::collections::{BTreeMap, BTreeSet};

mod reference;
mod report;
mod survey;
pub(in super::super) use survey::{highlander_choices, synthetic_learning};

#[derive(Default)]
struct Hit {
    total: usize,
    reached: Count,
}

impl Hit {
    fn add(&mut self, n: usize, family: u64, places: u32) {
        if n > 0 {
            self.total += n;
            self.reached.add(family, places);
        }
    }

    fn check(&self, all: &Count) -> Result<()> {
        let (places, lists, families) = self.reached.totals();
        let (p, l, f) = all.totals();
        ensure!(places <= p && lists <= l && families <= f);
        ensure!(families <= lists && lists <= self.total);
        ensure!((lists == 0) == (self.total == 0));
        ensure!((lists == 0) == (places == 0) && (lists == 0) == (families == 0));
        Ok(())
    }
}

#[derive(Default)]
struct Totals {
    pairs: Hit,
    slots: Hit,
    distinct: Hit,
    repeated_same_role: Hit,
}

impl Totals {
    fn add(&mut self, m: &Method, family: u64, places: u32) {
        self.pairs.add(m.pairs, family, places);
        self.slots.add(m.slots, family, places);
        self.distinct.add(m.distinct, family, places);
        self.repeated_same_role
            .add(m.repeated_same_role, family, places);
    }

    fn check(&self, all: &Count) -> Result<()> {
        for hit in [
            &self.pairs,
            &self.slots,
            &self.distinct,
            &self.repeated_same_role,
        ] {
            hit.check(all)?;
        }
        ensure!(self.pairs.reached.totals() == self.slots.reached.totals());
        ensure!(self.pairs.reached.totals() == self.distinct.reached.totals());
        ensure!(self.slots.total == 3 * self.pairs.total);
        ensure!(self.repeated_same_role.total <= self.distinct.total);
        ensure!(self.distinct.total + self.repeated_same_role.total <= self.slots.total);
        Ok(())
    }
}

#[derive(Default)]
struct Summary {
    all: Count,
    either: Count,
    both: Count,
    even: Totals,
    frozen: Totals,
    keys: Keys<Hit>,
    mains: Mains<Hit>,
    distinct: Hit,
    saved: Hit,
}

impl Summary {
    fn add(&mut self, family: u64, places: u32, u: &Usage) {
        self.all.add(family, places);
        self.even.add(&u.even, family, places);
        self.frozen.add(&u.frozen, family, places);
        if u.even.pairs > 0 || u.frozen.pairs > 0 {
            self.either.add(family, places);
        }
        // Joint reach need not involve the same key.
        if u.even.pairs > 0 && u.frozen.pairs > 0 {
            self.both.add(family, places);
        }
        for (hit, n) in [
            (&mut self.keys.even_only, u.keys.even_only),
            (&mut self.keys.frozen_only, u.keys.frozen_only),
            (&mut self.keys.same_baseline, u.keys.same_baseline),
            (
                &mut self.keys.different_baselines,
                u.keys.different_baselines,
            ),
            (&mut self.mains.even_only, u.mains.even_only),
            (&mut self.mains.frozen_only, u.mains.frozen_only),
            (&mut self.mains.shared_same_role, u.mains.shared_same_role),
            (
                &mut self.mains.shared_changed_role,
                u.mains.shared_changed_role,
            ),
            (&mut self.distinct, u.distinct),
            (&mut self.saved, u.saved),
        ] {
            hit.add(n, family, places);
        }
    }

    fn check(&self) -> Result<()> {
        self.even.check(&self.all)?;
        self.frozen.check(&self.all)?;
        let (k, m) = (&self.keys, &self.mains);
        for hit in [
            &k.even_only,
            &k.frozen_only,
            &k.same_baseline,
            &k.different_baselines,
            &m.even_only,
            &m.frozen_only,
            &m.shared_same_role,
            &m.shared_changed_role,
            &self.distinct,
            &self.saved,
        ] {
            hit.check(&self.all)?;
        }
        let common = k.same_baseline.total + k.different_baselines.total;
        ensure!(k.even_only.total + common == self.even.pairs.total);
        ensure!(k.frozen_only.total + common == self.frozen.pairs.total);
        let shared = m.shared_same_role.total + m.shared_changed_role.total;
        ensure!(m.even_only.total + shared == self.even.distinct.total);
        ensure!(m.frozen_only.total + shared == self.frozen.distinct.total);
        ensure!(m.even_only.total + m.frozen_only.total + shared == self.distinct.total);
        ensure!(
            self.distinct.total + self.saved.total
                == self.even.slots.total + self.frozen.slots.total
        );
        let union = self.either.totals();
        let both = self.both.totals();
        let a = self.even.pairs.reached.totals();
        let b = self.frozen.pairs.reached.totals();
        ensure!(union == self.distinct.reached.totals());
        ensure!(union.0 + both.0 == a.0 + b.0 && union.1 + both.1 == a.1 + b.1);
        // Families may reach the two rules on separate lists.
        ensure!(both.2 <= a.2.min(b.2) && union.2 >= a.2.max(b.2));
        Ok(())
    }
}

struct Round {
    ids: BTreeSet<String>,
    groups: BTreeMap<&'static str, Summary>,
}

impl Round {
    fn new() -> Self {
        Self {
            ids: BTreeSet::new(),
            groups: LEARNING_TOTALS
                .into_iter()
                .map(|(name, _)| (name, Summary::default()))
                .collect(),
        }
    }

    fn record(
        &mut self,
        id: &str,
        family: u64,
        roster: &Roster<'_>,
        source: &Comparison,
    ) -> Result<()> {
        let list = roster.list;
        ensure!(!id.is_empty() && !id.contains(char::is_whitespace) && !self.ids.contains(id));
        ensure!(list.format != "all" && self.groups.contains_key(list.format));
        let u = usage(roster, source)?;
        ensure!(list.places > 0 || u.distinct == 0);
        self.ids.insert(id.to_owned());
        for name in ["all", list.format] {
            self.groups
                .get_mut(name)
                .ok_or_else(|| anyhow::anyhow!("unknown format"))?
                .add(family, list.places, &u);
        }
        Ok(())
    }

    fn check(&self) -> Result<()> {
        let mut places = 0;
        let mut lists = 0;
        for (name, _) in LEARNING_TOTALS {
            let group = self
                .groups
                .get(name)
                .ok_or_else(|| anyhow::anyhow!("missing format"))?;
            group.check()?;
            if name != "all" {
                places += group.all.totals().0;
                lists += group.all.totals().1;
            }
        }
        let all = self.groups["all"].all.totals();
        ensure!(lists == self.ids.len() && lists == all.1 && places == all.0);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::super::compare;
    use super::super::super::{
        List,
        tests::{fixture, rest},
    };
    use super::*;
    use baylee_core::generated::index::WASTES;

    #[test]
    fn one_family_keeps_two_catalogs_and_one_count_per_affected_list() -> Result<()> {
        let mut round = Round::new();
        round.check()?;
        let rest = rest(3);
        let (list, source) = fixture(&rest, 3)?;
        let roster = Roster::build(list, &source)?;
        for id in ["one", "two"] {
            round.record(id, 17, &roster, &source)?;
        }
        assert!(round.record("two", 18, &roster, &source).is_err());
        let mut other = rest.clone();
        *other.get_mut(&WASTES).unwrap() += 40;
        let high = List {
            rest: &other,
            format: "highlander",
            ..list
        };
        let source = compare(&other, 3, high.format, high.leaders)?;
        round.record("three", 19, &Roster::build(high, &source)?, &source)?;
        round.check()?;
        let a = &round.groups["constructed"];
        assert_eq!(a.all.totals(), (6, 2, 1));
        assert_eq!((a.even.pairs.total, a.frozen.pairs.total), (16, 8));
        assert_eq!((a.distinct.total, a.saved.total), (24, 48));
        for hit in [
            &a.keys.even_only,
            &a.keys.different_baselines,
            &a.mains.shared_changed_role,
            &a.even.repeated_same_role,
        ] {
            assert_eq!(hit.reached.totals(), (6, 2, 1));
        }
        assert_eq!(a.keys.same_baseline.reached.totals(), (0, 0, 0));
        assert_eq!(round.groups["highlander"].all.totals(), (3, 1, 1));
        let all = &round.groups["all"];
        assert_eq!(all.all.totals(), (9, 3, 2));
        assert_eq!(all.both.totals(), (9, 3, 2));
        assert_eq!(all.either.totals(), (9, 3, 2));
        assert_eq!(all.mains.shared_changed_role.total, 6);
        assert_eq!(all.distinct.total, 36);
        Ok(())
    }

    #[test]
    fn empty_single_and_joint_reach_and_broken_counts() -> Result<()> {
        let mut round = Round::new();
        for places in [0, 2, 5] {
            let rest = rest(places);
            let (list, source) = fixture(&rest, places)?;
            round.record(
                &places.to_string(),
                3,
                &Roster::build(list, &source)?,
                &source,
            )?;
        }
        round.check()?;
        let s = round.groups.get_mut("all").unwrap();
        assert_eq!(s.all.totals(), (7, 3, 1));
        assert_eq!(s.even.pairs.reached.totals(), (7, 2, 1));
        assert_eq!(s.frozen.pairs.reached.totals(), (5, 1, 1));
        assert_eq!(s.both.totals(), (5, 1, 1));
        assert_eq!(s.either.totals(), (7, 2, 1));
        s.saved.total += 1;
        assert!(s.check().is_err());
        s.saved.total -= 1;
        s.keys.same_baseline.total -= 1;
        assert!(s.check().is_err());
        s.keys.same_baseline.total += 1;
        s.even.slots.total += 1;
        assert!(s.check().is_err());
        s.even.slots.total -= 1;
        s.both.add(3, 5);
        assert!(s.check().is_err());
        Ok(())
    }
}
