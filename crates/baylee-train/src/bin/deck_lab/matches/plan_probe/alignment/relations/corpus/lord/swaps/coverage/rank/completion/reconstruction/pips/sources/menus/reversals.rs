//! Strict reversals of identical printed requirements across families.
//! No target, card ID, frequency or deck label enters the feature.
use super::{BTreeMap, BTreeSet, Result, ensure};

type Demand = [u8; 6];
type Pair = (Demand, Demand);
type Key = (String, u32, u8);

#[derive(Default)]
struct Cases {
    slots: Vec<(u64, Vec<Pair>)>,
    families: BTreeMap<Pair, BTreeSet<u64>>,
}

#[derive(Default)]
pub(super) struct Survey(BTreeMap<Key, Cases>);

impl Survey {
    pub(super) fn record(
        &mut self,
        key: Key,
        family: u64,
        costs: &[Demand],
        values: &[usize],
    ) -> Result<()> {
        ensure!(costs.len() == values.len());
        let mut unique = BTreeMap::new();
        for (&cost, &value) in costs.iter().zip(values) {
            ensure!(*unique.entry(cost).or_insert(value) == value);
        }
        let cases = self.0.entry(key).or_default();
        let mut pairs = Vec::new();
        for (&a, &left) in &unique {
            for (&b, &right) in &unique {
                if left > right {
                    pairs.push((a, b));
                    cases.families.entry((a, b)).or_default().insert(family);
                }
            }
        }
        ensure!(!pairs.is_empty());
        cases.slots.push((family, pairs));
        Ok(())
    }

    pub(super) fn counts(&self, name: &str) -> (usize, usize, usize) {
        let mut seen = 0;
        let mut hits = 0;
        let mut families = BTreeSet::new();
        for ((format, _, _), cases) in &self.0 {
            if name != "all" && format != name {
                continue;
            }
            for (family, pairs) in &cases.slots {
                seen += 1;
                if pairs.iter().any(|&(a, b)| {
                    cases
                        .families
                        .get(&(b, a))
                        .is_some_and(|others| others.iter().any(|id| id != family))
                }) {
                    hits += 1;
                    families.insert(*family);
                }
            }
        }
        (seen, hits, families.len())
    }
}

#[test]
fn same_format_value_identity_and_distinct_family_required() -> Result<()> {
    let a = [2, 1, 0, 0, 0, 0];
    let b = [1, 2, 0, 0, 0, 0];
    let c = [1, 1, 0, 0, 0, 0];
    let mut cases = Survey::default();
    let key = || ("x".into(), 3, 3);
    cases.record(key(), 1, &[a, b, a], &[1, 0, 1])?;
    cases.record(key(), 1, &[a, b], &[0, 1])?;
    cases.record(("y".into(), 3, 3), 2, &[b, a], &[1, 0])?;
    cases.record(("x".into(), 4, 3), 2, &[a, b], &[0, 1])?;
    cases.record(("x".into(), 3, 7), 2, &[a, b], &[0, 1])?;
    cases.record(key(), 2, &[a, b, c], &[1, 1, 2])?;
    assert_eq!(cases.counts("all"), (6, 0, 0));
    cases.record(key(), 3, &[b, a], &[1, 0])?;
    assert_eq!(cases.counts("x"), (6, 2, 2));
    assert_eq!(cases.counts("all"), (7, 2, 2));
    assert_eq!(cases.counts("y"), (1, 0, 0));
    Ok(())
}
