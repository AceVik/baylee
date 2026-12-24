//! Prepare every table before exposing any of them. The proposal provider
//! gets only an admission position. It never receives an original deck.
use super::super::super::super::super::super::PreparedTable;
use super::super::super::{Plan, Triples};
use super::super::TrainingMain;
use super::resolve::Copies;
use super::{BTreeSet, Identity, LISTS, Result, Schedule, ensure};

mod survey;

impl<'a> Schedule<'a> {
    fn with_plans<'s, T>(
        &self,
        ordered: &[Identity<'a>],
        sources: impl IntoIterator<Item = &'s TrainingMain>,
        copies: Copies,
        mut proposals: impl FnMut(usize) -> Result<(Identity<'a>, Triples)>,
        ready: impl FnOnce(&[PreparedTable<'_>], &str) -> Result<T>,
    ) -> Result<T> {
        // resolve checks this schedule against the complete admission
        // order before it registers any opponent.
        let (conditions, digest) = self.resolve_bound(ordered, sources, copies)?;
        ensure!(conditions.len() == 2 * LISTS);
        let mut lists = Vec::with_capacity(LISTS);
        for (index, &expected) in ordered.iter().enumerate() {
            let (identity, rows) = proposals(index)?;
            ensure!(identity == expected, "wrong proposal list");
            lists.push(rows);
        }

        let mut prepared = Vec::with_capacity(conditions.len());
        let mut seeds = BTreeSet::new();
        for (table, c) in self.tables.iter().zip(&conditions) {
            let rows = &lists[usize::try_from(table.scope.list)?];
            ensure!(c.table_seed == table.scope.table && c.shuffle_seed == table.shuffle_seed);
            // Plan::build checks every role, ordered main and seat. Every
            // start contains these conditions, hence disjoint seed pairs
            // also rule out reuse between different lists and tables.
            ensure!(seeds.insert((c.table_seed, c.shuffle_seed)));
            let plan = Plan::build(table.scope, c, rows)?;
            ensure!(rows.is_empty() == plan.starts.is_empty());
            prepared.push(PreparedTable {
                scope: table.scope,
                family: table.tested.family,
                opponent_family: table.opponent.family,
                conditions: c,
                rows,
                plan,
            });
        }
        for [a, b] in prepared.as_chunks::<2>().0 {
            ensure!(
                a.family == b.family && a.scope.list == b.scope.list,
                "mixed admissions"
            );
            ensure!(a.plan.links == b.plan.links && a.plan.starts.len() == b.plan.starts.len());
            for (x, y) in a.plan.starts.iter().zip(&b.plan.starts) {
                ensure!(x.main == y.main && x.seat == y.seat && x != y);
            }
        }
        ready(&prepared, &digest)
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::super::super::super::super::tests::fixture;
    use super::super::{resolve::tests::sources, tests::identities};
    use super::*;

    #[test]
    fn keep_empty_positions_and_all_links_but_share_starts_only_locally() -> Result<()> {
        let ids: Vec<_> = (0..43).rev().map(|i| format!("test-{i}")).collect();
        let ordered = identities(&ids);
        let schedule = Schedule::build(&ordered)?;
        let mut calls = vec![];
        let totals = schedule.with_plans(
            &ordered,
            sources(&ordered).iter().rev(),
            Copies::Fixture,
            |i| {
                calls.push(i);
                let rows = if matches!(i, 1 | 42) {
                    fixture(5)?.1
                } else {
                    Triples::new()
                };
                Ok((ordered[i], rows))
            },
            |tables, digest| {
                assert_eq!(digest.len(), 64);
                let (mut starts, mut direct) = (0, 0);
                assert_eq!(tables.len(), 86);
                for (i, t) in tables.iter().enumerate() {
                    t.plan.check(t.scope, t.conditions, t.rows)?;
                    assert_eq!(t.family, ordered[i / 2].family);
                    assert_eq!(t.opponent_family, schedule.tables[i].opponent.family);
                    assert_eq!(t.conditions.table_seed, 4 + u32::try_from(i)?);
                    assert_eq!(
                        t.plan.links.len(),
                        if matches!(i / 2, 1 | 42) { 24 } else { 0 }
                    );
                    for start in &t.plan.starts {
                        assert!(
                            tables[..i]
                                .iter()
                                .all(|other| !other.plan.starts.contains(start))
                        );
                    }
                    starts += t.plan.starts.len();
                    direct += t.plan.links.values().flatten().flatten().count();
                }
                Ok((starts, direct))
            },
        )?;
        assert!(calls.into_iter().eq(0..43));
        assert_eq!(totals, (4 * 26, 4 * 144));
        Ok(())
    }

    #[test]
    fn preflight_precedes_proposals_and_a_late_failure_exposes_no_tables() -> Result<()> {
        let ids: Vec<_> = (0..43).map(|i| format!("test-{i}")).collect();
        let ordered = identities(&ids);
        let schedule = Schedule::build(&ordered)?;
        for fault in 0..4 {
            let mut data = sources(&ordered);
            if fault == 0 {
                data[42].main.clear();
            }
            let mut calls = 0;
            let result: Result<()> = schedule.with_plans(
                &ordered,
                &data,
                Copies::Fixture,
                |i| {
                    calls += 1;
                    if i != 42 {
                        return Ok((ordered[i], Triples::new()));
                    }
                    match fault {
                        1 => Ok((ordered[0], Triples::new())),
                        2 => anyhow::bail!("last registration failed"),
                        _ => {
                            let mut rows = fixture(5)?.1;
                            rows.values_mut().next().unwrap().gain.clear();
                            Ok((ordered[i], rows))
                        }
                    }
                },
                |_, _| panic!("released a partial schedule"),
            );
            assert!(result.is_err());
            assert_eq!(calls, if fault == 0 { 0 } else { 43 });
        }
        Ok(())
    }
}
