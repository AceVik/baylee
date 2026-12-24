//! Reference prints only. A rejected registration blocks every dependent
//! triple. Neither unplayable roles nor missing seats are savings.
use super::super::{Counts, Roles, Submission, reference};
use super::{
    BTreeMap, BTreeSet, Comparison, Conditions, Key, Method, Plan, Result, Roster, Scope, Triples,
    arrange, ensure, formats,
};

mod summary;

#[derive(Debug)]
struct Coverage {
    scope: Scope,
    conditions: Conditions,
    even: usize,
    frozen: usize,
    catalog: usize,
    // Keep the original three catalog IDs and the planned seat references
    // for an independent recount, scoped to this list and table.
    requested: BTreeMap<(Method, Key), [usize; 3]>,
    scheduled: BTreeMap<(Method, Key), [[usize; 2]; 3]>,
    rejected: BTreeMap<usize, String>,
    // One entry per affected method and key. Each role points to its
    // rejected catalog entry, even when more than one role is missing.
    blocked: BTreeMap<(Method, Key), [Option<usize>; 3]>,
    complete: usize,
    used_mains: usize,
    multiple_orders: usize,
    starts: usize,
    saved: usize,
}

impl Coverage {
    fn planned(&self) -> usize {
        6 * (self.even + self.frozen)
    }

    fn missing(&self) -> usize {
        6 * self.blocked.len()
    }

    fn rejected_seats(&self) -> usize {
        2 * self.blocked.values().flatten().flatten().count()
    }

    fn check(&self) -> Result<()> {
        ensure!(self.conditions.table_seed == self.scope.table);
        ensure!(self.complete + self.blocked.len() == self.even + self.frozen);
        ensure!(self.starts + self.saved + self.missing() == self.planned());
        ensure!(self.starts.is_multiple_of(2));
        ensure!(self.used_mains + self.rejected.len() <= self.catalog);
        ensure!(self.multiple_orders <= self.used_mains);
        ensure!(self.starts >= 2 * (self.used_mains + self.multiple_orders));
        ensure!(self.blocked.values().all(|r| r.iter().any(Option::is_some)));
        let failed: BTreeSet<_> = self.blocked.values().flatten().flatten().copied().collect();
        ensure!(failed.iter().eq(self.rejected.keys()));
        ensure!(self.rejected_seats() <= self.missing());
        Ok(())
    }
}

fn inspect(
    roster: &Roster<'_>,
    source: &Comparison,
    scope: Scope,
    conditions: &Conditions,
    mut submit: impl FnMut(&Counts) -> Result<Submission>,
) -> Result<Coverage> {
    ensure!(roster.list.format == formats::HIGHLANDER && roster.list.leaders.is_empty());
    roster.check(roster.list, source)?;
    let mut rejected = BTreeMap::new();
    let mut accepted = BTreeMap::new();
    let mut decks = Vec::new();
    for (id, main) in roster.decks.iter().enumerate() {
        match submit(main)? {
            Submission::Rejected(reason) => {
                rejected.insert(id, reason);
            }
            Submission::Accepted(pair) => {
                accepted.insert(id, decks.len());
                decks.push(pair);
            }
        }
    }
    let mut blocked = BTreeMap::new();
    let mut requested = BTreeMap::new();
    let mut triples = Triples::new();
    for (method, links) in [
        (Method::Even, &roster.even),
        (Method::Frozen, &roster.frozen),
    ] {
        for (&key, r) in links {
            requested.insert((method, key), [r.baseline, r.gain, r.control]);
            let missing =
                [r.baseline, r.gain, r.control].map(|id| rejected.contains_key(&id).then_some(id));
            if missing.iter().any(Option::is_some) {
                blocked.insert((method, key), missing);
                continue;
            }
            let refs = Roles {
                baseline: accepted[&r.baseline],
                gain: accepted[&r.gain],
                control: accepted[&r.control],
            };
            triples.insert((method, key), arrange(&decks, 0, key, refs)?);
        }
    }
    // Group seat references by their original catalog entry. Several
    // ordered mains can correspond to one multiset after alignment.
    let plan = Plan::build(scope, conditions, &triples)?;
    let mut orders = BTreeMap::<usize, BTreeSet<[usize; 2]>>::new();
    for (&(method, key), seats) in &plan.links {
        let r = match method {
            Method::Even => roster.even[&key],
            Method::Frozen => roster.frozen[&key],
        };
        for (main, ids) in [r.baseline, r.gain, r.control].into_iter().zip(seats) {
            orders.entry(main).or_default().insert(*ids);
        }
    }
    let starts = plan.starts.len();
    ensure!(starts == 2 * orders.values().map(BTreeSet::len).sum::<usize>());
    let result = Coverage {
        scope,
        conditions: conditions.clone(),
        even: roster.even.len(),
        frozen: roster.frozen.len(),
        catalog: roster.decks.len(),
        requested,
        scheduled: plan.links,
        rejected,
        blocked,
        complete: triples.len(),
        used_mains: orders.len(),
        multiple_orders: orders.values().filter(|s| s.len() > 1).count(),
        starts,
        saved: 6 * triples.len() - starts,
    };
    result.check()?;
    Ok(result)
}

// Keep separate catalogs even when two list registrations share a family
// or all of their deck contents. The fixed denominator precedes exclusions.
fn check_highlander(rows: &[Coverage]) -> Result<()> {
    ensure!(rows.len() == 17);
    let mut lists = BTreeSet::new();
    for row in rows {
        row.check()?;
        ensure!(row.conditions == rows[0].conditions && lists.insert(row.scope.list));
        ensure!(row.even + row.frozen > 0);
    }
    ensure!(rows.iter().map(|r| r.even).sum::<usize>() == 126);
    ensure!(rows.iter().map(|r| r.frozen).sum::<usize>() == 37);
    ensure!(rows.iter().map(|r| r.catalog).sum::<usize>() == 223);
    ensure!(rows.iter().map(Coverage::planned).sum::<usize>() == 978);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::super::{
        LIGHTNING_BOLT, List, SWORDS_TO_PLOWSHARES, WASTES, compare, register,
    };
    use super::*;
    use baylee_core::generated::index::{FOREST, ISLAND, PLAINS};
    use baylee_core::preset::{AIProfile, FormatId, HouseRules};

    pub(super) fn example(places: u32, list_id: u64, rejects: &[usize]) -> Result<Coverage> {
        let rest = Counts::from([
            (LIGHTNING_BOLT, 1),
            (SWORDS_TO_PLOWSHARES, 1),
            (WASTES, 98 - places),
        ]);
        let list = List {
            rest: &rest,
            format: formats::HIGHLANDER,
            leaders: &[],
            places,
        };
        let source = compare(&rest, places, list.format, list.leaders)?;
        let roster = Roster::build(list, &source)?;
        let [opponent, _] = register(&Counts::from([(LIGHTNING_BOLT, 1), (WASTES, 99)]))?;
        let c = Conditions {
            opponent,
            format: FormatId::Highlander,
            rules: HouseRules::ranked(),
            pilot: AIProfile::EXPERT,
            opponent_policy: AIProfile::EXPERT,
            shuffle_seed: 517,
            table_seed: 2,
        };
        let r = roster.even[&(ISLAND, PLAINS, FOREST)];
        let roles = [r.baseline, r.gain, r.control];
        inspect(
            &roster,
            &source,
            Scope {
                list: list_id,
                table: 2,
            },
            &c,
            |main| {
                if rejects.iter().any(|&i| &roster.decks[roles[i]] == main) {
                    return Ok(Submission::Rejected("synthetic refusal".into()));
                }
                reference(main)
            },
        )
    }

    #[test]
    fn reuse_tracks_order_and_never_crosses_lists() -> Result<()> {
        let a = example(5, 1, &[])?;
        let b = example(5, 2, &[])?;
        assert_eq!(
            (a.complete, a.used_mains, a.starts, a.saved),
            (24, 13, 26, 118)
        );
        assert_eq!(a.starts + b.starts, 52);
        let mixed = example(3, 3, &[])?;
        assert_eq!((mixed.complete, mixed.used_mains), (12, 12));
        assert!(mixed.multiple_orders > 0 && mixed.starts > 2 * mixed.used_mains);
        assert!(check_highlander(&[a, b, mixed]).is_err());
        Ok(())
    }

    #[test]
    fn overlapping_refusals_block_whole_triples_once() -> Result<()> {
        let partial = example(5, 1, &[1, 2])?;
        assert_eq!((partial.rejected.len(), partial.blocked.len()), (2, 6));
        assert_eq!((partial.rejected_seats(), partial.missing()), (16, 36));
        assert_eq!((partial.planned(), partial.complete), (144, 18));
        assert_eq!(partial.saved, 108 - partial.starts);
        let all = example(5, 1, &[0])?;
        assert_eq!((all.rejected.len(), all.blocked.len()), (1, 24));
        assert_eq!((all.rejected_seats(), all.missing()), (48, 144));
        assert_eq!((all.complete, all.starts, all.saved), (0, 0, 0));
        Ok(())
    }
}
