//! A key identifies the three basic names within one stripped list.
//! Equal keys alone do not identify the three complete decks.
use super::super::super::super::super::strip_basics;
use super::{BASICS, BTreeMap, CardIndex, Counts, Result, Rule, Trio, ensure, trios};

mod roster;

type Key = (CardIndex, CardIndex, CardIndex);
type Pairs = BTreeMap<Key, Trio>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Overlap {
    EvenOnly,
    FrozenOnly,
    SameBaseline,
    DifferentBaselines,
}

#[derive(Debug, PartialEq, Eq)]
struct Comparison {
    even: Pairs,
    frozen: Pairs,
    overlap: BTreeMap<Key, Overlap>,
}

fn index(rest: &Counts, places: u32, rows: Vec<Trio>) -> Result<Pairs> {
    let mut result = Pairs::new();
    for row in rows {
        let key = (row.donor, row.gain_target, row.control_target);
        ensure!(key.0 != key.1 && key.0 != key.2 && key.1 != key.2);
        ensure!([key.0, key.1, key.2].iter().all(|id| BASICS.contains(id)));
        if let Some(first) = result.values().next() {
            ensure!(
                first.baseline == row.baseline,
                "mixed proposals within a rule"
            );
        }
        for deck in [&row.baseline, &row.gain, &row.control] {
            let (remaining, slots) = strip_basics(deck)?;
            ensure!(&remaining == rest && slots == places);
        }
        for (target, deck) in [(key.1, &row.gain), (key.2, &row.control)] {
            for land in BASICS {
                let before = row.baseline.get(&land).copied().unwrap_or_default();
                let after = deck.get(&land).copied().unwrap_or_default();
                ensure!(
                    u64::from(before) + u64::from(land == target)
                        == u64::from(after) + u64::from(land == key.0),
                    "wrong deck for directed exchange"
                );
            }
        }
        ensure!(result.insert(key, row).is_none(), "duplicate trio");
    }
    Ok(result)
}

impl Comparison {
    fn join(even: Pairs, pips: &Pairs, frozen: Pairs) -> Result<Self> {
        use Overlap::*;
        ensure!(pips.is_empty(), "Pips donor should have protected demand");
        let mut overlap = BTreeMap::new();
        for (&key, row) in &even {
            let status = match frozen.get(&key) {
                None => EvenOnly,
                Some(other) if row.baseline != other.baseline => DifferentBaselines,
                Some(other) => {
                    ensure!(row == other, "same proposal produced different decks");
                    SameBaseline
                }
            };
            overlap.insert(key, status);
        }
        for &key in frozen.keys() {
            overlap.entry(key).or_insert(FrozenOnly);
        }
        let result = Self {
            even,
            frozen,
            overlap,
        };
        result.check()?;
        Ok(result)
    }

    fn check(&self) -> Result<()> {
        use Overlap::*;
        for (method, excluded) in [(&self.even, FrozenOnly), (&self.frozen, EvenOnly)] {
            let keys = self
                .overlap
                .iter()
                .filter_map(|(key, status)| (*status != excluded).then_some(key));
            ensure!(keys.eq(method.keys()), "pair set not reconstructed");
        }
        for (key, status) in &self.overlap {
            match status {
                SameBaseline => ensure!(self.even[key] == self.frozen[key]),
                DifferentBaselines => ensure!(self.even[key].baseline != self.frozen[key].baseline),
                EvenOnly | FrozenOnly => {}
            }
        }
        Ok(())
    }
}

fn compare(rest: &Counts, places: u32, format: &str, leaders: &[CardIndex]) -> Result<Comparison> {
    let run = |rule| index(rest, places, trios(rest, places, format, leaders, rule)?);
    Comparison::join(run(Rule::Even)?, &run(Rule::Pips)?, run(Rule::Frozen)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use Overlap::*;
    use baylee_core::generated::index::{
        FOREST, ISLAND, LIGHTNING_BOLT, MOUNTAIN, PLAINS, SWAMP, SWORDS_TO_PLOWSHARES, WASTES,
    };

    fn rest(places: u32) -> Counts {
        Counts::from([
            (LIGHTNING_BOLT, 1),
            (SWORDS_TO_PLOWSHARES, 1),
            (WASTES, 58 - places),
        ])
    }

    #[test]
    fn equal_keys_can_describe_different_proposals() -> Result<()> {
        let mut result = compare(&rest(3), 3, "constructed", &[])?;
        assert_eq!((result.even.len(), result.frozen.len()), (8, 4));
        for donor in [ISLAND, SWAMP] {
            for target in [PLAINS, MOUNTAIN] {
                for control in [ISLAND, SWAMP, FOREST] {
                    if donor != control {
                        let key = (donor, target, control);
                        let expected = if donor == ISLAND {
                            DifferentBaselines
                        } else {
                            EvenOnly
                        };
                        assert_eq!(result.overlap[&key], expected);
                    }
                }
            }
        }
        let key = (ISLAND, PLAINS, FOREST);
        result.overlap.insert(key, SameBaseline);
        assert!(result.check().is_err());
        result.overlap.remove(&key);
        assert!(result.check().is_err());
        let reversed = Comparison::join(result.frozen, &Pairs::new(), result.even)?;
        assert_eq!(reversed.overlap[&(SWAMP, PLAINS, FOREST)], FrozenOnly);
        assert_eq!(reversed.overlap[&key], DifferentBaselines);
        Ok(())
    }

    #[test]
    fn historical_basics_are_hidden_and_identical_proposals_match_exactly() -> Result<()> {
        let hide = |land| -> Result<Comparison> {
            let mut deck = rest(5);
            deck.insert(land, 5);
            let (kept, places) = strip_basics(&deck)?;
            compare(&kept, places, "constructed", &[])
        };
        let mut result = hide(ISLAND)?;
        assert_eq!(result, hide(MOUNTAIN)?);
        assert_eq!(result.overlap.len(), 12);
        assert!(result.overlap.values().all(|&s| s == SameBaseline));
        let key = (ISLAND, PLAINS, FOREST);
        let row = result.frozen.get_mut(&key).unwrap();
        std::mem::swap(&mut row.gain, &mut row.control);
        assert!(result.check().is_err());
        assert!(Comparison::join(result.even, &Pairs::new(), result.frozen).is_err());
        Ok(())
    }

    #[test]
    fn repeated_keys_swapped_decks_and_pips_pairs_are_errors() -> Result<()> {
        let rest = rest(5);
        let mut rows = trios(&rest, 5, "constructed", &[], Rule::Even)?;
        let mut wrong = rows.pop().unwrap();
        std::mem::swap(&mut wrong.gain, &mut wrong.control);
        assert!(index(&rest, 5, vec![wrong]).is_err());
        let mut mixed = rows.pop().unwrap();
        mixed.control.insert(WASTES, 52);
        assert!(index(&rest, 5, vec![mixed]).is_err());
        let row = rows.pop().unwrap();
        let duplicate = Trio {
            baseline: row.baseline.clone(),
            gain: row.gain.clone(),
            control: row.control.clone(),
            ..row
        };
        assert!(index(&rest, 5, vec![row, duplicate]).is_err());
        let pips = index(&rest, 5, rows)?;
        assert!(Comparison::join(Pairs::new(), &pips, Pairs::new()).is_err());
        Ok(())
    }
}
