//! Outcome-free pair selection. Iterate the admitted order, never sort
//! lists by ID or skip a failed registration. Keys use tuple order.
use super::super::{Conditions, Key, Plan, Scope, Triples};
use super::{Method, Result, ensure};

mod opponent;

#[derive(Clone, Copy)]
struct Candidate<'a> {
    conditions: &'a Conditions,
    rows: &'a Triples,
    plan: &'a Plan<'a>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Selection {
    scope: Scope,
    keys: [Key; 2],
}

impl Candidate<'_> {
    fn first_pair(self, scope: Scope) -> Result<Option<Selection>> {
        ensure!(scope.table == 2 && self.conditions.shuffle_seed == 517);
        self.plan.check(scope, self.conditions, self.rows)?;
        let keys: Vec<_> = self
            .rows
            .keys()
            .filter(|(method, _)| *method == Method::Even)
            .copied()
            .collect();
        for (i, &left) in keys.iter().enumerate() {
            for &right in &keys[i + 1..] {
                let a = &self.plan.links[&left];
                let b = &self.plan.links[&right];
                let shared = a.iter().any(|ids| b.contains(ids));
                // Independent of the catalog IDs: inspect every complete
                // ordered main and both same-seat inputs for this scope.
                let x = &self.rows[&left];
                let y = &self.rows[&right];
                let mut exact = false;
                for (u, main) in [&x.baseline, &x.gain, &x.control].into_iter().enumerate() {
                    for (v, other) in [&y.baseline, &y.gain, &y.control].into_iter().enumerate() {
                        for seat in 0..2 {
                            let first = self.plan.starts[a[u][seat]];
                            let second = self.plan.starts[b[v][seat]];
                            ensure!((first == second) == (main == other));
                            ensure!((a[u][seat] == b[v][seat]) == (first == second));
                        }
                        exact |= main == other;
                    }
                }
                ensure!(shared == exact);
                if shared {
                    return Ok(Some(Selection {
                        scope,
                        keys: [left.1, right.1],
                    }));
                }
            }
        }
        Ok(None)
    }
}

fn select<'a>(lists: impl IntoIterator<Item = Result<Candidate<'a>>>) -> Result<Option<Selection>> {
    for (index, candidate) in lists.into_iter().enumerate() {
        let scope = Scope {
            list: u64::try_from(index)?,
            table: 2,
        };
        if let Some(selected) = candidate?.first_pair(scope)? {
            return Ok(Some(selected));
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::super::super::super::tests::fixture;
    use super::*;
    use baylee_core::generated::index::{LIGHTNING_BOLT, WASTES};

    fn scope(list: u64) -> Scope {
        Scope { list, table: 2 }
    }

    #[test]
    fn first_even_pair_ignores_frozen_and_never_joins_lists() -> Result<()> {
        let (conditions, rows) = fixture(5)?;
        let (_, mut few) = fixture(5)?;
        let first = rows.keys().find(|(m, _)| *m == Method::Even).unwrap().1;
        few.retain(|&(method, key), _| method == Method::Frozen || key == first);
        let one = Plan::build(scope(0), &conditions, &few)?;
        let two = Plan::build(scope(1), &conditions, &few)?;
        let full = Plan::build(scope(1), &conditions, &rows)?;
        let a = Candidate {
            conditions: &conditions,
            rows: &few,
            plan: &one,
        };
        let b = Candidate { plan: &two, ..a };
        let c = Candidate {
            rows: &rows,
            plan: &full,
            ..a
        };
        assert_eq!(select([Ok(a), Ok(b)])?, None);
        let expected: Vec<_> = rows
            .keys()
            .filter_map(|&(m, k)| (m == Method::Even).then_some(k))
            .take(2)
            .collect();
        let chosen = select([Ok(a), Ok(c)])?.unwrap();
        assert_eq!(chosen.scope, scope(1));
        assert_eq!(chosen.keys.as_slice(), expected);
        assert!(select([Ok(c)]).is_err());
        assert!(select([Err(anyhow::anyhow!("registration failed")), Ok(c)]).is_err());
        Ok(())
    }

    #[test]
    fn equal_multisets_without_identical_order_do_not_qualify() -> Result<()> {
        let (conditions, mut rows) = fixture(5)?;
        let keys: Vec<_> = rows
            .keys()
            .filter(|(m, _)| *m == Method::Even)
            .copied()
            .take(2)
            .collect();
        rows.retain(|k, _| keys.contains(k));
        let row = rows.get_mut(&keys[1]).unwrap();
        // Move two unchanged non-donor cards together in all three mains.
        // The aligned trio still has the same counts and exchange slot.
        let at = |id| row.baseline.iter().position(|c| c.index == id).unwrap();
        let (i, j) = (at(LIGHTNING_BOLT), at(WASTES));
        for main in [&mut row.baseline, &mut row.gain, &mut row.control] {
            main.swap(i, j);
        }
        let plan = Plan::build(scope(0), &conditions, &rows)?;
        let candidate = Candidate {
            conditions: &conditions,
            rows: &rows,
            plan: &plan,
        };
        assert_eq!(select([Ok(candidate)])?, None);
        let mut bad = plan.clone();
        bad.links.get_mut(&keys[1]).unwrap()[0] = plan.links[&keys[0]][0];
        assert!(
            select([Ok(Candidate {
                plan: &bad,
                ..candidate
            })])
            .is_err()
        );
        let row = rows.get_mut(&keys[1]).unwrap();
        for main in [&mut row.baseline, &mut row.gain, &mut row.control] {
            main[j] = main[i].clone();
        }
        let plan = Plan::build(scope(0), &conditions, &rows)?;
        assert!(
            select([Ok(Candidate {
                conditions: &conditions,
                rows: &rows,
                plan: &plan
            })])?
            .is_none()
        );
        Ok(())
    }

    #[test]
    fn wrong_seat_or_shuffle_is_a_failure_not_a_fallback() -> Result<()> {
        let (conditions, rows) = fixture(3)?;
        let mut plan = Plan::build(scope(0), &conditions, &rows)?;
        plan.links.values_mut().next().unwrap()[0].swap(0, 1);
        assert!(
            select([Ok(Candidate {
                conditions: &conditions,
                rows: &rows,
                plan: &plan
            })])
            .is_err()
        );
        let mut other = conditions.clone();
        other.shuffle_seed += 1;
        let plan = Plan::build(scope(0), &other, &rows)?;
        assert!(
            select([Ok(Candidate {
                conditions: &other,
                rows: &rows,
                plan: &plan
            })])
            .is_err()
        );
        Ok(())
    }
}
