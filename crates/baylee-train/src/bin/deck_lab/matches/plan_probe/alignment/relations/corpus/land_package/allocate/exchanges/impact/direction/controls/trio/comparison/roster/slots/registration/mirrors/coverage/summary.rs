//! Recount from requested roles and scheduled seats. Catalog and start
//! IDs are local to one list, even when two lists are in the same family.
use super::{BTreeMap, BTreeSet, Coverage, Method, Result, check_highlander, ensure};

mod selection;
mod survey;

#[derive(Debug, Default)]
struct Summary {
    lists: usize,
    catalog: usize,
    rejected: usize,
    even: usize,
    frozen: usize,
    complete: usize,
    blocked: usize,
    planned: usize,
    direct: usize,
    collateral: usize,
    remaining: usize,
    used_mains: usize,
    multiple_orders: usize,
    starts: usize,
    shared_starts: usize,
    saved: usize,
}

impl Summary {
    fn add(&mut self, row: &Coverage) -> Result<()> {
        row.check()?;
        let mut catalog = BTreeSet::new();
        let mut starts = BTreeMap::new();
        let mut blocked = BTreeMap::new();
        let mut even = 0;
        let mut direct = 0;
        let mut remaining = 0;
        for (&key, &ids) in &row.requested {
            even += usize::from(key.0 == Method::Even);
            ensure!(ids[0] != ids[1] && ids[0] != ids[2] && ids[1] != ids[2]);
            catalog.extend(ids);
            let missing = ids.map(|id| row.rejected.contains_key(&id).then_some(id));
            let lost = missing.iter().flatten().count();
            if lost > 0 {
                ensure!(!row.scheduled.contains_key(&key));
                blocked.insert(key, missing);
                direct += 2 * lost;
                continue;
            }
            let links = row
                .scheduled
                .get(&key)
                .ok_or_else(|| anyhow::anyhow!("unscheduled trio"))?;
            for (main, seats) in ids.into_iter().zip(links) {
                for (seat, &start) in seats.iter().enumerate() {
                    // A shared start must have the same main, seat and
                    // opposite seat of the very same aligned order.
                    let identity = (main, seat, seats[1 - seat]);
                    let (old, n) = starts.entry(start).or_insert((identity, 0usize));
                    ensure!(*old == identity, "inconsistent shared start");
                    *n += 1;
                    remaining += 1;
                }
            }
        }
        ensure!(catalog.into_iter().eq(0..row.catalog));
        ensure!(even == row.even && row.requested.len() - even == row.frozen);
        ensure!(blocked == row.blocked && direct == row.rejected_seats());
        ensure!(row.scheduled.len() == row.complete && remaining == row.complete * 6);
        ensure!(starts.keys().copied().eq(0..row.starts));
        let mut orders = BTreeMap::new();
        for &((main, seat, _), _) in starts.values() {
            if seat == 0 {
                *orders.entry(main).or_insert(0usize) += 1;
            }
        }
        let saved = starts.values().map(|(_, n)| n - 1).sum::<usize>();
        ensure!(saved == row.saved && saved + starts.len() == remaining);
        ensure!(orders.len() == row.used_mains);
        ensure!(orders.values().filter(|&&n| n > 1).count() == row.multiple_orders);
        self.lists += 1;
        self.catalog += row.catalog;
        self.rejected += row.rejected.len();
        self.even += even;
        self.frozen += row.frozen;
        self.complete += row.scheduled.len();
        self.blocked += blocked.len();
        self.planned += row.requested.len() * 6;
        self.direct += direct;
        self.collateral += blocked.len() * 6 - direct;
        self.remaining += remaining;
        self.used_mains += orders.len();
        self.multiple_orders += row.multiple_orders;
        self.starts += starts.len();
        self.shared_starts += starts.values().filter(|(_, n)| *n > 1).count();
        self.saved += saved;
        Ok(())
    }
}

fn summarize(rows: &[Coverage]) -> Result<Summary> {
    check_highlander(rows)?;
    let mut s = Summary::default();
    for row in rows {
        s.add(row)?;
    }
    ensure!((s.lists, s.even, s.frozen, s.catalog, s.planned) == (17, 126, 37, 223, 978));
    ensure!(s.complete + s.blocked == s.even + s.frozen);
    ensure!(s.direct + s.collateral == 6 * s.blocked);
    ensure!(s.remaining + s.direct + s.collateral == s.planned);
    ensure!(s.remaining == s.starts + s.saved && s.remaining == 6 * s.complete);
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::super::{Scope, tests::example};
    use super::*;
    use baylee_core::generated::index::{FOREST, ISLAND, MOUNTAIN, PLAINS, SWAMP};

    // Invented local IDs exercise only the accounting, without resolving
    // any learning lists or drawing conclusions from card names.
    fn fixture() -> Result<Vec<Coverage>> {
        let conditions = example(5, 0, &[])?.conditions;
        let mut rows = Vec::new();
        for i in 0..17 {
            let even = if i < 4 { 12 } else { 6 };
            let frozen = match i {
                0..5 => 3,
                5..9 => 4,
                9 => 6,
                _ => 0,
            };
            let catalog = 13 + usize::from(i < 2);
            let mut requested = BTreeMap::new();
            for (method, count) in [(Method::Even, even), (Method::Frozen, frozen)] {
                let mut n = 0;
                for donor in [ISLAND, SWAMP, FOREST] {
                    for target in [PLAINS, MOUNTAIN] {
                        for control in [ISLAND, SWAMP, FOREST] {
                            if control != donor && n < count {
                                let j = 2 * requested.len();
                                let ids = [0, 1 + j % (catalog - 1), 1 + (j + 1) % (catalog - 1)];
                                requested.insert((method, (donor, target, control)), ids);
                                n += 1;
                            }
                        }
                    }
                }
            }
            let scheduled = requested
                .iter()
                .map(|(&key, ids)| (key, ids.map(|id| [2 * id, 2 * id + 1])))
                .collect();
            rows.push(Coverage {
                scope: Scope {
                    list: i,
                    table: conditions.table_seed,
                },
                conditions: conditions.clone(),
                even,
                frozen,
                catalog,
                requested,
                scheduled,
                rejected: BTreeMap::new(),
                blocked: BTreeMap::new(),
                complete: even + frozen,
                used_mains: catalog,
                multiple_orders: 0,
                starts: 2 * catalog,
                saved: 6 * (even + frozen) - 2 * catalog,
            });
        }
        Ok(rows)
    }

    #[test]
    fn recount_distinguishes_direct_and_collateral_losses() -> Result<()> {
        let mut s = Summary::default();
        let mut partial = example(5, 1, &[1, 2])?;
        s.add(&partial)?;
        assert_eq!(
            (s.blocked, s.direct, s.collateral, s.remaining),
            (6, 16, 20, 108)
        );
        assert!(s.shared_starts > 0 && s.shared_starts < s.saved);
        s.add(&example(3, 2, &[])?)?;
        assert!(s.multiple_orders > 0 && s.starts > 2 * s.used_mains);
        let bad = partial.blocked.values_mut().next().unwrap();
        bad.swap(0, 1);
        bad.swap(1, 2);
        assert!(s.add(&partial).is_err());
        Ok(())
    }

    #[test]
    fn fixed_denominators_and_table_identity() -> Result<()> {
        let mut rows = fixture()?;
        let s = summarize(&rows)?;
        assert_eq!((s.remaining, s.starts, s.saved), (978, 446, 532));
        rows[0].catalog += 1;
        assert!(summarize(&rows).is_err());
        rows[0].catalog -= 1;
        rows[0].scope.list = 1;
        assert!(summarize(&rows).is_err());
        rows[0].scope.list = 0;
        rows[0].conditions.opponent.reverse();
        assert!(summarize(&rows).is_err());
        rows[0].conditions.opponent.reverse();
        rows[0].conditions.shuffle_seed += 1;
        assert!(summarize(&rows).is_err());
        rows[0].conditions.shuffle_seed -= 1;
        rows[0].scope.table += 1;
        rows[0].conditions.table_seed += 1;
        assert!(summarize(&rows).is_err());
        rows[0].scope.table -= 1;
        rows[0].conditions.table_seed -= 1;
        summarize(&rows)?;
        rows[0].scheduled.values_mut().next().unwrap()[0].swap(0, 1);
        assert!(summarize(&rows).is_err());
        Ok(())
    }
}
