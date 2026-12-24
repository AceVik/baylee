//! Freeze every pairing in admission order before consulting proposals.
//! Each table supplies one pair of seeds for both seats and all methods.
use super::super::Scope;
use super::{BTreeSet, HIGHLANDER, Identity, Result, ensure};

mod plans;
mod resolve;

const LISTS: usize = 43;
const OFFSETS: [usize; 2] = [7, 19];

#[derive(Clone, Copy)]
struct Table<'a> {
    scope: Scope,
    tested: Identity<'a>,
    opponent: Identity<'a>,
    shuffle_seed: u64,
}

struct Schedule<'a> {
    tables: Vec<Table<'a>>,
}

impl<'a> Schedule<'a> {
    fn build(ordered: &[Identity<'a>]) -> Result<Self> {
        ensure!(ordered.len() == LISTS);
        let mut tables = Vec::with_capacity(2 * LISTS);
        for (i, &tested) in ordered.iter().enumerate() {
            for offset in OFFSETS {
                let index = u32::try_from(tables.len())?;
                tables.push(Table {
                    scope: Scope {
                        list: u64::try_from(i)?,
                        table: 4 + index,
                    },
                    tested,
                    opponent: ordered[(i + offset) % LISTS],
                    shuffle_seed: 519 + u64::from(index),
                });
            }
        }
        let schedule = Self { tables };
        schedule.check(ordered)?;
        Ok(schedule)
    }

    fn check(&self, ordered: &[Identity<'_>]) -> Result<()> {
        ensure!(ordered.len() == LISTS && self.tables.len() == 2 * LISTS);
        let mut ids = BTreeSet::new();
        let mut families = BTreeSet::new();
        for row in ordered {
            ensure!(row.format == HIGHLANDER);
            ensure!(!row.id.is_empty() && !row.id.contains(char::is_whitespace));
            ensure!(ids.insert(row.id) && families.insert(row.family));
        }
        let mut pairs = BTreeSet::new();
        let mut appearances = [0; LISTS];
        for (i, &tested) in ordered.iter().enumerate() {
            for (j, offset) in OFFSETS.into_iter().enumerate() {
                let index = 2 * i + j;
                let t = self.tables[index];
                ensure!(
                    t.scope.list == u64::try_from(i)? && t.tested == tested,
                    "wrong list"
                );
                ensure!(t.scope.table == 4 + u32::try_from(index)?);
                ensure!(t.shuffle_seed == 519 + u64::try_from(index)?);
                let other = (i + offset) % LISTS;
                ensure!(t.opponent == ordered[other], "wrong opponent");
                // Exclude the earlier cyclic neighbour in either direction.
                ensure!((2..=LISTS - 2).contains(&i.abs_diff(other)));
                ensure!(pairs.insert((i.min(other), i.max(other))));
                appearances[other] += 1;
            }
        }
        ensure!(pairs.len() == 86 && appearances == [2; LISTS]);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn identities(ids: &[String]) -> Vec<Identity<'_>> {
        ids.iter()
            .enumerate()
            .map(|(i, id)| Identity {
                id,
                family: 100 - i as u64,
                format: HIGHLANDER,
            })
            .collect()
    }

    #[test]
    fn all_admitted_lists_keep_their_positions_and_two_fresh_tables() -> Result<()> {
        let ids: Vec<_> = (0..43).rev().map(|i| format!("sample-{i}")).collect();
        let ordered = identities(&ids);
        let schedule = Schedule::build(&ordered)?;
        let mut pairs = BTreeSet::new();
        let mut tables = BTreeSet::new();
        let mut shuffles = BTreeSet::new();
        let mut opponents = std::collections::BTreeMap::new();
        for t in &schedule.tables {
            let a = t.tested.family;
            let b = t.opponent.family;
            assert!((2..=41).contains(&a.abs_diff(b)));
            assert!(pairs.insert((a.min(b), a.max(b))));
            assert!(tables.insert(t.scope.table));
            assert!(shuffles.insert(t.shuffle_seed));
            *opponents.entry(b).or_insert(0) += 1;
        }
        assert_eq!(pairs.len(), 86);
        assert!(tables.into_iter().eq(4..=89));
        assert!(shuffles.into_iter().eq(519..=604));
        assert!(ordered.iter().all(|r| opponents.get(&r.family) == Some(&2)));
        for (index, i, other) in [
            (0, 0, 7),
            (1, 0, 19),
            (49, 24, 0),
            (72, 36, 0),
            (84, 42, 6),
            (85, 42, 18),
        ] {
            let t = schedule.tables[index];
            assert!(t.tested == ordered[i] && t.opponent == ordered[other]);
        }
        Ok(())
    }

    #[test]
    fn reject_invalid_identities_and_changes_even_when_counts_match() -> Result<()> {
        let ids: Vec<_> = (0..43).map(|i| format!("sample-{i}")).collect();
        let ordered = identities(&ids);
        assert!(Schedule::build(&ordered[1..]).is_err());
        for fault in 0..5 {
            let mut rows = ordered.clone();
            match fault {
                0 => rows[42].family = ordered[0].family,
                1 => rows[42].id = ordered[0].id,
                2 => rows[42].id = "",
                3 => rows[42].id = "sp ace",
                _ => rows[42].format = "standard",
            }
            assert!(Schedule::build(&rows).is_err());
        }
        let mut reordered = ordered.clone();
        reordered.swap(0, 1);
        assert!(Schedule::build(&ordered)?.check(&reordered).is_err());
        for fault in 0..9 {
            let mut schedule = Schedule::build(&ordered)?;
            let rows = &mut schedule.tables;
            match fault {
                0 => {
                    rows.remove(30);
                }
                1 => rows[0].opponent = ordered[0],
                2 => rows[85].opponent = ordered[0],
                3 => rows[0].opponent = ordered[42],
                4 => rows[1].scope.table = 4,
                5 => rows[1].shuffle_seed = 519,
                6 => rows[1].scope.list = 2,
                7 => rows.swap(0, 1),
                _ => {
                    rows[0].opponent = ordered[19];
                    rows[1].opponent = ordered[7];
                }
            }
            assert!(schedule.check(&ordered).is_err());
        }
        Ok(())
    }
}
