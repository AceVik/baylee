//! A list may reach more than one group. Count the complete subset and
//! all exchanges directly, never by adding list or family counts.
use super::super::super::super::magnitude::Group;
use super::super::{Count, Hits, Method, Relation};
use super::{
    BTreeMap, Classified, Exchanges, Extended, Grouped, Kind, Result, ensure, registration,
};
use Group::{CompleteOriginal, CompleteWithAdded, IncompleteWithoutAdded, PartialWithAdded};

mod report;
mod survey;

type Registered = registration::Registered<Extended>;
const GROUPS: [Group; 4] = [
    CompleteOriginal,
    CompleteWithAdded,
    PartialWithAdded,
    IncompleteWithoutAdded,
];

fn complete(group: Group) -> bool {
    matches!(group, CompleteOriginal | CompleteWithAdded)
}

#[derive(Default)]
pub(super) struct Breakdown {
    pub(super) all: Method,
    originally_missing: Hits,
    complete: Method,
    groups: [Method; GROUPS.len()],
}

fn cells(m: &Method) -> impl Iterator<Item = &Hits> {
    std::iter::once(&m.total)
        .chain(&m.earlier)
        .chain(&m.later)
        .chain(m.pairs.iter().flatten())
}

impl Breakdown {
    fn record(&mut self, family: u64, places: u32, rows: &Exchanges) -> Result<()> {
        ensure!(places > 0 && !rows.is_empty());
        for row in rows.values() {
            let missing = !complete(row.group);
            ensure!((row.earlier == Relation::IncompleteCommand) == missing);
            ensure!((row.later == Relation::IncompleteCommand) == missing);
        }
        let pair = |r: &Classified| (r.earlier, r.later);
        // The three groups outside CompleteOriginal may share lists.
        self.originally_missing.add(
            family,
            places,
            rows.values()
                .filter(|r| r.group != CompleteOriginal)
                .count(),
        );
        self.all.record(family, places, rows.values().map(pair));
        self.complete.record(
            family,
            places,
            rows.values().filter(|r| complete(r.group)).map(pair),
        );
        for (group, method) in GROUPS.into_iter().zip(&mut self.groups) {
            method.record(
                family,
                places,
                rows.values().filter(|r| r.group == group).map(pair),
            );
        }
        Ok(())
    }

    fn check(&self, choices: &Count) -> Result<()> {
        self.all.check(choices.totals())?;
        for part in std::iter::once(&self.complete).chain(&self.groups) {
            part.check(part.total.affected.totals())?;
        }
        // Check the total, both sets of marginals and each ordered cell.
        // A list can repeat between groups, but a swap belongs to one.
        let mut groups = self.groups.each_ref().map(cells);
        for (all, full) in cells(&self.all).zip(cells(&self.complete)) {
            let mut swaps = 0;
            let mut covered = 0;
            for (group, items) in GROUPS.into_iter().zip(&mut groups) {
                let part = items
                    .next()
                    .ok_or_else(|| anyhow::anyhow!("missing group cell"))?;
                swaps += part.swaps;
                if complete(group) {
                    covered += part.swaps;
                }
            }
            ensure!(swaps == all.swaps && covered == full.swaps);
        }
        Ok(())
    }
}

#[derive(Default)]
pub(super) struct Summary {
    pub(super) all: Count,
    pub(super) abstained: Count,
    pub(super) forced: Count,
    pub(super) choices: Count,
    pub(super) even: Breakdown,
    pub(super) pips: Breakdown,
    frozen: Breakdown,
}

pub(super) fn summarize(rows: &BTreeMap<String, Registered>) -> Result<Summary> {
    let mut out = Summary::default();
    for row in rows.values() {
        let m = &row.methods;
        ensure!(m.places == row.places && m.kind == row.kind);
        out.all.add(row.family, row.places);
        let count = match row.kind {
            Kind::Abstained => &mut out.abstained,
            Kind::Forced => &mut out.forced,
            Kind::Choice => &mut out.choices,
        };
        count.add(row.family, row.places);
        for (method, proposal) in [
            (&mut out.even, &m.even),
            (&mut out.pips, &m.pips),
            (&mut out.frozen, &m.frozen),
        ] {
            match (row.kind, proposal) {
                (Kind::Abstained, Grouped::Abstained) if row.places == 0 => {}
                (Kind::Forced, Grouped::Forced(_)) if row.places > 0 && proposal == &m.even => {}
                (Kind::Choice, Grouped::Choice { exchanges, .. }) => {
                    method.record(row.family, row.places, exchanges)?;
                }
                _ => anyhow::bail!("inconsistent registered proposal"),
            }
        }
    }
    for method in [&out.even, &out.pips, &out.frozen] {
        method.check(&out.choices)?;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use Relation::{CommandLoss, IncompleteCommand, NoCommandGain};
    use baylee_core::generated::index::{ISLAND, MOUNTAIN, PLAINS};

    #[test]
    fn count_the_same_list_once_across_groups_and_once_within_each() -> Result<()> {
        let row = |group| Classified {
            group,
            earlier: CommandLoss,
            later: NoCommandGain,
        };
        let missing = Classified {
            group: PartialWithAdded,
            earlier: IncompleteCommand,
            later: IncompleteCommand,
        };
        let rows = Exchanges::from([
            ((ISLAND, MOUNTAIN), row(CompleteWithAdded)),
            ((MOUNTAIN, ISLAND), row(CompleteWithAdded)),
            ((ISLAND, PLAINS), row(CompleteWithAdded)),
            ((MOUNTAIN, PLAINS), missing),
        ]);
        let mut counts = Breakdown::default();
        let mut choices = Count::default();
        for places in [4, 6] {
            choices.add(7, places);
            counts.record(7, places, &rows)?;
        }
        // A different list has no extended commander costs at all.
        choices.add(9, 2);
        counts.record(
            9,
            2,
            &Exchanges::from([((ISLAND, MOUNTAIN), row(CompleteOriginal))]),
        )?;
        counts.check(&choices)?;
        for (part, swaps, totals) in [
            (&counts.all, 9, (12, 3, 2)),
            (&counts.complete, 7, (12, 3, 2)),
            (&counts.groups[0], 1, (2, 1, 1)),
            (&counts.groups[1], 6, (10, 2, 1)),
            (&counts.groups[2], 2, (10, 2, 1)),
        ] {
            assert_eq!(part.total.swaps, swaps);
            assert_eq!(part.total.affected.totals(), totals);
        }
        let pair = &counts.complete.pairs[CommandLoss.index()][NoCommandGain.index()];
        assert_eq!(pair.swaps, 7);
        assert_eq!(pair.affected.totals(), (12, 3, 2));
        assert_eq!(counts.groups[3].total.affected.totals(), (0, 0, 0));
        // Keep all individual methods internally consistent but break
        // the complete-subset identity.
        counts.groups.swap(0, 3);
        assert!(counts.check(&choices).is_err());
        Ok(())
    }

    #[test]
    fn incomplete_class_must_match_coverage_in_each_window() {
        for group in GROUPS {
            let wrong = if complete(group) {
                IncompleteCommand
            } else {
                NoCommandGain
            };
            for (earlier, later) in [
                (wrong, wrong),
                (CommandLoss, IncompleteCommand),
                (IncompleteCommand, CommandLoss),
            ] {
                let rows = Exchanges::from([(
                    (ISLAND, MOUNTAIN),
                    Classified {
                        group,
                        earlier,
                        later,
                    },
                )]);
                assert!(Breakdown::default().record(7, 2, &rows).is_err());
            }
        }
    }
}
