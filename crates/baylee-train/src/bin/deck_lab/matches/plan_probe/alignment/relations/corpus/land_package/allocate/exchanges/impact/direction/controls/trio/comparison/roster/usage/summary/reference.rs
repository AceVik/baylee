//! Choice denominators from target/deck-research/exchanges-01-5eef7c367e.log
//! (4797 bytes, SHA-256 bdd76f198b9ecc6c234d980fdf2f95de109a85a0e161930b4b39e2e86600045e).
//! Include choices without pairs. Exclude forced, empty and unsupported lists.
use super::{BTreeMap, Result, Round, ensure};

type Population = (u64, usize, usize);
const ZERO: Population = (0, 0, 0);

#[derive(Clone, Copy)]
struct Reference {
    choice: Population,
    even: Population,
    frozen: Population,
    both: Population,
    either: Population,
    // Even, Pips, Frozen, in the order of the archived table.
    pairs: [usize; 3],
}

const EMPTY: Reference = Reference {
    choice: ZERO,
    even: ZERO,
    frozen: ZERO,
    both: ZERO,
    either: ZERO,
    pairs: [0; 3],
};

const EXPECTED: [(&str, Reference); 5] = [
    (
        "all",
        Reference {
            choice: (14870, 677, 676),
            even: (7404, 355, 354),
            frozen: (6339, 290, 289),
            both: (6339, 290, 289),
            either: (7404, 355, 354),
            pairs: [3884, 0, 1781],
        },
    ),
    (
        "commander",
        Reference {
            choice: (3941, 155, 155),
            ..EMPTY
        },
    ),
    (
        "constructed",
        Reference {
            choice: (9818, 479, 478),
            even: (6979, 338, 337),
            frozen: (6085, 280, 279),
            both: (6085, 280, 279),
            either: (6979, 338, 337),
            pairs: [3758, 0, 1744],
        },
    ),
    (
        "highlander",
        Reference {
            choice: (1111, 43, 43),
            even: (425, 17, 17),
            frozen: (254, 10, 10),
            both: (254, 10, 10),
            either: (425, 17, 17),
            pairs: [126, 0, 37],
        },
    ),
    ("starter_limited", EMPTY),
];

// Check the emitted cells, including structural Pips zeros which are
// not stored in Usage. The renderer separately checks additivity.
fn verify(table: &str) -> Result<()> {
    let mut cells = BTreeMap::new();
    for line in table.lines().skip(1) {
        let mut fields = line.splitn(4, '\t');
        let (Some(name), Some(method), Some(metric), Some(values)) =
            (fields.next(), fields.next(), fields.next(), fields.next())
        else {
            anyhow::bail!("missing usage columns")
        };
        ensure!(
            cells.insert((name, method, metric), values).is_none(),
            "duplicate usage cell"
        );
    }
    for (name, r) in EXPECTED {
        let check = |method: &str,
                     metric: &str,
                     n: usize,
                     (places, lists, families): Population|
         -> Result<()> {
            let expected = format!("{n}\t{places}\t{lists}\t{families}");
            ensure!(
                cells.get(&(name, method, metric)).copied() == Some(expected.as_str()),
                "archived usage mismatch for {name} {method} {metric}"
            );
            Ok(())
        };
        check("-", "all_lists", r.choice.1, r.choice)?;
        check("-", "even_and_frozen", r.both.1, r.both)?;
        check("-", "even_or_frozen", r.either.1, r.either)?;
        for ((method, reached), pairs) in [("even", r.even), ("pips", ZERO), ("frozen", r.frozen)]
            .into_iter()
            .zip(r.pairs)
        {
            check(method, "reached", reached.1, reached)?;
            check(method, "pairs", pairs, reached)?;
            check(method, "role_slots", 3 * pairs, reached)?;
        }
        check("pips", "distinct_mains", 0, ZERO)?;
        check("pips", "mains_repeated_same_role", 0, ZERO)?;
    }
    Ok(())
}

impl Round {
    pub(super) fn render_choices(&self) -> Result<String> {
        let text = self.render()?;
        verify(&text)?;
        Ok(text)
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Count, Hit, Totals};
    use super::*;

    fn count((slots, lists, families): Population) -> Count {
        let mut group = Count::default();
        for i in 0..lists {
            let n = slots / lists as u64 + u64::from((i as u64) < slots % lists as u64);
            group.add((i % families) as u64, u32::try_from(n).unwrap());
        }
        group
    }

    // Invented identities and deck usage. Only the archived fields
    // constrain this fixture. No earlier diagnostics are invoked.
    fn fixture() -> Round {
        let mut round = Round::new();
        round.ids = (0..677).map(|id| id.to_string()).collect();
        let hit = |total, reached| Hit {
            total,
            reached: count(reached),
        };
        let method = |pairs, reached| Totals {
            pairs: hit(pairs, reached),
            slots: hit(3 * pairs, reached),
            distinct: hit(pairs, reached),
            ..Totals::default()
        };
        for (name, r) in EXPECTED {
            let s = round.groups.get_mut(name).unwrap();
            s.all = count(r.choice);
            s.both = count(r.both);
            s.either = count(r.either);
            let [a, _, b] = r.pairs;
            s.even = method(a, r.even);
            s.frozen = method(b, r.frozen);
            s.keys.even_only = hit(a, r.even);
            s.keys.frozen_only = hit(b, r.frozen);
            s.mains.even_only = hit(a, r.even);
            s.mains.frozen_only = hit(b, r.frozen);
            s.distinct = hit(a + b, r.either);
            s.saved = hit(2 * (a + b), r.either);
        }
        round
    }

    #[test]
    fn every_reference_column_including_zeros_is_checked() -> Result<()> {
        let table = fixture().render_choices()?;
        let mut tested = 0;
        for line in table.lines().skip(1) {
            let mut fields: Vec<_> = line.split('\t').collect();
            if fields[1] != "pips"
                && !matches!(
                    fields[2],
                    "all_lists"
                        | "reached"
                        | "even_and_frozen"
                        | "even_or_frozen"
                        | "pairs"
                        | "role_slots"
                )
            {
                continue;
            }
            for col in 3..7 {
                let old = fields[col];
                fields[col] = "99999";
                assert!(verify(&table.replacen(line, &fields.join("\t"), 1)).is_err());
                fields[col] = old;
                tested += 1;
            }
        }
        assert_eq!(tested, 5 * 14 * 4);
        Ok(())
    }

    #[test]
    fn balanced_totals_cannot_hide_cross_format_drift() -> Result<()> {
        let mut round = fixture();
        for (name, pairs) in [("constructed", 3759), ("highlander", 125)] {
            let s = round.groups.get_mut(name).unwrap();
            s.even.pairs.total = pairs;
            s.even.slots.total = 3 * pairs;
            s.keys.even_only.total = pairs;
            s.saved.total = s.even.slots.total + s.frozen.slots.total - s.distinct.total;
        }
        round.render()?;
        assert!(round.render_choices().is_err());
        assert!(Round::new().render_choices().is_err());
        Ok(())
    }
}
