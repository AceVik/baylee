//! One row per completed registration. For each category, count the
//! affected list once even when several of its exchanges qualify.
use super::super::super::super::super::super::super::super::super::Count;
use super::super::super::Reason;
use super::{Kind, Paired, Result, Tally, ensure, registration};
use std::collections::{BTreeMap, BTreeSet};

mod report;

type Registered = registration::Registered<Paired>;

#[derive(Default)]
struct Hits {
    swaps: usize,
    affected: Count,
}

impl Hits {
    fn add(&mut self, row: &Registered, swaps: usize) {
        if swaps > 0 {
            self.swaps += swaps;
            self.affected.add(row.family, row.places);
        }
    }
}

#[derive(Default)]
struct Causes {
    any: Hits,
    alone: Hits,
    overlapping: Hits,
}

#[derive(Default)]
struct Method {
    total: Hits,
    candidates: Hits,
    rejected: Hits,
    by_reason: BTreeMap<Reason, Causes>,
}

impl Method {
    fn add(&mut self, row: &Registered, tally: &Tally) -> Result<()> {
        let Tally::Choice {
            total,
            candidates,
            rejected,
            by_reason,
            ..
        } = tally
        else {
            anyhow::bail!("missing exchange decisions")
        };
        ensure!(*total > 0 && candidates.checked_add(*rejected) == Some(*total));
        self.total.add(row, *total);
        self.candidates.add(row, *candidates);
        self.rejected.add(row, *rejected);

        let mut sole = BTreeSet::new();
        let mut overlapping = 0;
        let mut largest = 0;
        for (&reason, hits) in by_reason {
            let alone = hits.alone.len();
            ensure!((1..=*rejected).contains(&hits.count) && alone <= hits.count);
            ensure!(hits.alone.iter().all(|&key| sole.insert(key)));
            let shared = hits.count - alone;
            let counts = self.by_reason.entry(reason).or_default();
            counts.any.add(row, hits.count);
            counts.alone.add(row, alone);
            counts.overlapping.add(row, shared);
            overlapping += shared;
            largest = largest.max(shared);
        }
        // Every rejection outside the sole set must have at least two
        // distinct reasons. A single reason occurs at most once per swap.
        ensure!(sole.len() <= *rejected);
        let shared = rejected - sole.len();
        ensure!(largest <= shared && overlapping / 2 >= shared);
        Ok(())
    }
}

#[derive(Default)]
pub(super) struct Summary {
    pub(super) all: Count,
    pub(super) abstained: Count,
    pub(super) forced: Count,
    pub(super) choices: Count,
    even: Method,
    pips: Method,
    frozen: Method,
}

pub(super) fn summarize(rows: &BTreeMap<String, Registered>) -> Result<Summary> {
    let mut out = Summary::default();
    for row in rows.values() {
        let methods = &row.methods;
        ensure!(methods.kind_for_places(row.places)? == row.kind);
        out.all.add(row.family, row.places);
        match row.kind {
            Kind::Abstained => out.abstained.add(row.family, row.places),
            Kind::Forced => out.forced.add(row.family, row.places),
            Kind::Choice => {
                out.choices.add(row.family, row.places);
                out.even.add(row, &methods.even)?;
                out.pips.add(row, &methods.pips)?;
                out.frozen.add(row, &methods.frozen)?;
            }
        }
    }
    let parts = [&out.abstained, &out.forced, &out.choices];
    let (places, lists, _) = out.all.totals();
    ensure!(places == parts.iter().map(|p| p.totals().0).sum::<u64>());
    ensure!(lists == rows.len() && lists == parts.iter().map(|p| p.totals().1).sum::<usize>());
    for method in [&out.even, &out.pips, &out.frozen] {
        ensure!(method.total.affected.totals() == out.choices.totals());
        ensure!(method.total.swaps == method.candidates.swaps + method.rejected.swaps);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::super::super::super::{Decision, Decisions, tests::mixed};
    use super::*;
    use Reason::NoCommandWindowGain;

    fn choice(family: u64) -> Result<Registered> {
        let mut two = mixed();
        if let Decisions::Choice {
            original,
            expected,
            rows,
        } = &mut two
        {
            *original = [2, 0, 0, 0, 0];
            *expected = 2;
            rows.truncate(2);
            for (swap, verdict) in rows {
                swap.fill[0] += 1;
                swap.fill[1] -= 1;
                *verdict = Decision::Candidate;
            }
        }
        Ok(Registered {
            family,
            places: 2,
            kind: Kind::Choice,
            methods: Paired {
                even: mixed().tally()?,
                pips: two.tally()?,
                frozen: mixed().tally()?,
            },
        })
    }

    #[test]
    fn overlapping_reasons_count_a_list_once_and_a_shared_family_once() -> Result<()> {
        let rows = BTreeMap::from([
            ("a".into(), choice(1)?),
            ("b".into(), choice(1)?),
            ("c".into(), choice(2)?),
        ]);
        let summary = summarize(&rows)?;
        let check = |hits: &Hits, swaps| {
            assert_eq!(hits.swaps, swaps);
            assert_eq!(hits.affected.totals(), (6, 3, 2));
        };
        for method in [&summary.even, &summary.frozen] {
            check(&method.total, 12);
            check(&method.candidates, 3);
            check(&method.rejected, 9);
            let reason = &method.by_reason[&NoCommandWindowGain];
            check(&reason.any, 6);
            check(&reason.alone, 3);
            check(&reason.overlapping, 3);
        }
        check(&summary.pips.candidates, 6);
        assert_eq!(summary.pips.rejected.affected.totals(), (0, 0, 0));
        assert!(summary.pips.by_reason.is_empty());
        Ok(())
    }

    #[test]
    fn reject_drift_in_proposal_class_or_rejection_accounting() -> Result<()> {
        let mut row = choice(1)?;
        row.kind = Kind::Forced;
        assert!(summarize(&BTreeMap::from([("a".into(), row)])).is_err());
        let mut row = choice(2)?;
        if let Tally::Choice { by_reason, .. } = &mut row.methods.frozen {
            by_reason.clear();
        }
        assert!(summarize(&BTreeMap::from([("b".into(), row)])).is_err());
        Ok(())
    }
}
