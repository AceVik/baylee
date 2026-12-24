//! A plan is local to one list and one table. Its inputs never contain
//! the proposal method, exchange key, role or registration identifier.
use super::super::Comparison;
use super::{Aligned, DeckCard, Key, Result, Roster, arrange, ensure, formats, register};
use baylee_core::preset::{AIProfile, FormatId, HouseRules};
use std::collections::{BTreeMap, BTreeSet};

mod coverage;
mod results;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Method {
    Even,
    Frozen,
}

type Triples = BTreeMap<(Method, Key), Aligned>;

fn registered(roster: &Roster<'_>, source: &Comparison) -> Result<Triples> {
    ensure!(roster.list.format == formats::HIGHLANDER && roster.list.leaders.is_empty());
    roster.check(roster.list, source)?;
    let decks = roster
        .decks
        .iter()
        .map(register)
        .collect::<Result<Vec<_>>>()?;
    let mut triples = Triples::new();
    for (method, links) in [
        (Method::Even, &roster.even),
        (Method::Frozen, &roster.frozen),
    ] {
        for (&key, &refs) in links {
            let aligned = arrange(&decks, 0, key, refs)?;
            ensure!(triples.insert((method, key), aligned).is_none());
        }
    }
    Ok(triples)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Scope {
    list: u64,
    table: u32,
}

// Admission already checked the source identities. Pass only the family
// pairing and the exact registered game inputs to the evaluator.
#[derive(Clone)]
struct PreparedTable<'a> {
    scope: Scope,
    family: u64,
    opponent_family: u64,
    conditions: &'a Conditions,
    rows: &'a Triples,
    plan: Plan<'a>,
}

// Policies follow their decks across seats. Highlander registration
// already excluded command and sideboard cards from these examples.
#[derive(Clone, PartialEq, Eq, Debug)]
struct Conditions {
    opponent: Vec<DeckCard>,
    format: FormatId,
    rules: HouseRules,
    pilot: AIProfile,
    opponent_policy: AIProfile,
    shuffle_seed: u64,
    table_seed: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Start<'a> {
    conditions: &'a Conditions,
    seat: usize,
    main: &'a [DeckCard],
}

#[derive(Clone, PartialEq, Eq, Debug)]
struct Plan<'a> {
    scope: Scope,
    starts: Vec<Start<'a>>,
    // Baseline, gain, control, each with the tested list in seats 0 and 1.
    links: BTreeMap<(Method, Key), [[usize; 2]; 3]>,
}

impl<'a> Plan<'a> {
    fn build(scope: Scope, conditions: &'a Conditions, rows: &'a Triples) -> Result<Self> {
        let mut starts = Vec::new();
        let mut links = BTreeMap::new();
        for (&key, row) in rows {
            let refs = [&row.baseline, &row.gain, &row.control].map(|main| {
                [0, 1].map(|seat| {
                    let start = Start {
                        conditions,
                        seat,
                        main,
                    };
                    if let Some(id) = starts.iter().position(|old| *old == start) {
                        id
                    } else {
                        starts.push(start);
                        starts.len() - 1
                    }
                })
            });
            links.insert(key, refs);
        }
        let plan = Self {
            scope,
            starts,
            links,
        };
        plan.check(scope, conditions, rows)?;
        Ok(plan)
    }

    fn check(&self, scope: Scope, conditions: &Conditions, rows: &Triples) -> Result<()> {
        ensure!(self.scope == scope && self.links.keys().eq(rows.keys()));
        // Pilot::game uses the table number as its policy seed and
        // creates both house seats with the ranked expert preset.
        ensure!(conditions.table_seed == scope.table);
        ensure!(conditions.rules == HouseRules::ranked());
        ensure!(conditions.pilot == AIProfile::EXPERT);
        ensure!(conditions.opponent_policy == AIProfile::EXPERT);
        ensure!(conditions.format == FormatId::Highlander);
        ensure!(conditions.opponent.len() == formats::SINGLETON_SIZE);
        for (i, start) in self.starts.iter().enumerate() {
            ensure!(!self.starts[..i].contains(start), "duplicate start");
        }
        let mut used = BTreeSet::new();
        for (&key, row) in rows {
            row.slot(key.1)?;
            ensure!(row.baseline.len() == formats::SINGLETON_SIZE);
            for (main, ids) in [&row.baseline, &row.gain, &row.control]
                .into_iter()
                .zip(self.links[&key])
            {
                for (seat, id) in ids.into_iter().enumerate() {
                    let start = self
                        .starts
                        .get(id)
                        .ok_or_else(|| anyhow::anyhow!("missing mirror seat"))?;
                    ensure!(start.conditions == conditions && start.seat == seat);
                    ensure!(start.main == main.as_slice(), "wrong ordered main");
                    used.insert(id);
                }
            }
        }
        ensure!(used.len() == self.starts.len(), "unreferenced mirror start");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Counts, LIGHTNING_BOLT, List, SWORDS_TO_PLOWSHARES, WASTES, compare};
    use super::*;

    pub(super) const SCOPE: Scope = Scope { list: 41, table: 2 };

    pub(super) fn fixture(places: u32) -> Result<(Conditions, Triples)> {
        let rest = Counts::from([
            (LIGHTNING_BOLT, 1),
            (SWORDS_TO_PLOWSHARES, 1),
            (WASTES, 98 - places),
        ]);
        let list = List {
            rest: &rest,
            places,
            format: formats::HIGHLANDER,
            leaders: &[],
        };
        let source = compare(&rest, places, list.format, list.leaders)?;
        let rows = registered(&Roster::build(list, &source)?, &source)?;
        Ok((conditions()?, rows))
    }

    pub(super) fn conditions() -> Result<Conditions> {
        let [opponent, _] = register(&Counts::from([(LIGHTNING_BOLT, 1), (WASTES, 99)]))?;
        Ok(Conditions {
            opponent,
            format: FormatId::Highlander,
            rules: HouseRules::ranked(),
            pilot: AIProfile::EXPERT,
            opponent_policy: AIProfile::EXPERT,
            shuffle_seed: 517,
            table_seed: SCOPE.table,
        })
    }

    // Independent synthetic copy of the precommitted table order.
    // Each opposing family has a distinguishable library in both games.
    pub(super) fn with_synthetic_tables<T>(
        run: impl FnOnce(&[PreparedTable<'_>]) -> Result<T>,
    ) -> Result<T> {
        use baylee_core::generated::index::{FOREST, ISLAND};
        let (base, proposals) = fixture(5)?;
        let empty = Triples::new();
        let mut inputs = Vec::new();
        for i in 0..86_u32 {
            let other = (i / 2 + if i % 2 == 0 { 7 } else { 19 }) % 43;
            let [opponent, _] =
                register(&Counts::from([(FOREST, other + 1), (ISLAND, 99 - other)]))?;
            inputs.push((
                u64::from(other),
                Conditions {
                    opponent,
                    table_seed: i + 4,
                    shuffle_seed: u64::from(i) + 519,
                    ..base.clone()
                },
            ));
        }
        let mut tables = Vec::new();
        for (i, (other, conditions)) in inputs.iter().enumerate() {
            let list = u64::try_from(i / 2)?;
            let scope = Scope {
                list,
                table: conditions.table_seed,
            };
            let rows = if matches!(list, 1 | 42) {
                &proposals
            } else {
                &empty
            };
            tables.push(PreparedTable {
                scope,
                family: 100 - list,
                opponent_family: 100 - other,
                rows,
                conditions,
                plan: Plan::build(scope, conditions, rows)?,
            });
        }
        run(&tables)
    }

    #[test]
    fn all_roles_recover_both_seats_from_unique_starts() -> Result<()> {
        let (conditions, rows) = fixture(5)?;
        let plan = Plan::build(SCOPE, &conditions, &rows)?;
        assert_eq!(plan, Plan::build(SCOPE, &conditions, &rows)?);
        assert_eq!((plan.links.len(), plan.starts.len()), (24, 26));
        for (&(method, key), ids) in &plan.links {
            if method == Method::Even {
                assert_eq!(*ids, plan.links[&(Method::Frozen, key)]);
            }
            assert_eq!(ids.iter().flatten().collect::<BTreeSet<_>>().len(), 6);
        }
        let mut broken = plan.clone();
        broken.starts.pop();
        assert!(broken.check(SCOPE, &conditions, &rows).is_err());
        let mut duplicate = plan.clone();
        duplicate.starts.push(plan.starts[0]);
        assert!(duplicate.check(SCOPE, &conditions, &rows).is_err());
        let mut broken = plan.clone();
        let ids = broken.links.values_mut().next().unwrap();
        ids[2][1] = ids[2][0];
        assert!(broken.check(SCOPE, &conditions, &rows).is_err());
        assert!(
            plan.check(Scope { list: 42, ..SCOPE }, &conditions, &rows)
                .is_err()
        );
        assert!(
            plan.check(Scope { table: 4, ..SCOPE }, &conditions, &rows)
                .is_err()
        );
        Ok(())
    }

    #[test]
    fn a_single_changed_input_breaks_the_mirror() -> Result<()> {
        let (conditions, rows) = fixture(3)?;
        let plan = Plan::build(SCOPE, &conditions, &rows)?;
        for mutation in 0..7 {
            let mut other = conditions.clone();
            match mutation {
                0 => other.shuffle_seed += 1,
                1 => other.table_seed += 1,
                2 => other.pilot = AIProfile::STEADY,
                3 => other.opponent_policy = AIProfile::STEADY,
                4 => other.rules.takebacks = !other.rules.takebacks,
                5 => other.format = FormatId::Freeform,
                _ => other.opponent.reverse(),
            }
            let mut broken = plan.clone();
            broken.starts[0].conditions = &other;
            assert!(broken.check(SCOPE, &conditions, &rows).is_err());
            if (1..=5).contains(&mutation) {
                assert!(Plan::build(SCOPE, &other, &rows).is_err());
            }
        }
        let mut ordered = plan.starts[0].main.to_vec();
        ordered.reverse();
        let mut broken = plan.clone();
        broken.starts[0].main = &ordered;
        assert!(broken.check(SCOPE, &conditions, &rows).is_err());
        Ok(())
    }
}
