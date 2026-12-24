//! List reach counts lists. Other quantities sum occurrences within
//! each list. Family counts always come from the corresponding Count.
use super::{BTreeSet, Count, LEARNING_TOTALS, Result, Round, Summary, Totals, ensure};
use std::fmt::Write;

const HEADER: &str = "format\tmethod\tmetric\tcount\topen_slots_in_lists\tlists\tdistinct_families";
const ROWS: usize = 28;

struct Row {
    method: &'static str,
    metric: &'static str,
    count: usize,
    places: u64,
    lists: usize,
    families: usize,
}

fn rows(s: &Summary) -> Vec<Row> {
    let mut out = Vec::with_capacity(ROWS);
    let mut push = |method, metric, count, reached: &Count| {
        let (places, lists, families) = reached.totals();
        out.push(Row {
            method,
            metric,
            count,
            places,
            lists,
            families,
        });
    };
    // Comparison::join rejects any Pips pair. Keep the structural
    // zeros so that every method has exactly the same columns and rows.
    let pips = Totals::default();
    for (method, metric, reached) in [
        ("-", "all_lists", &s.all),
        ("even", "reached", &s.even.pairs.reached),
        ("pips", "reached", &pips.pairs.reached),
        ("frozen", "reached", &s.frozen.pairs.reached),
        ("-", "even_and_frozen", &s.both),
        ("-", "even_or_frozen", &s.either),
    ] {
        push(method, metric, reached.totals().1, reached);
    }
    for (method, totals) in [("even", &s.even), ("pips", &pips), ("frozen", &s.frozen)] {
        for (metric, hit) in [
            ("role_slots", &totals.slots),
            ("pairs", &totals.pairs),
            ("distinct_mains", &totals.distinct),
            ("mains_repeated_same_role", &totals.repeated_same_role),
        ] {
            push(method, metric, hit.total, &hit.reached);
        }
    }
    for (metric, hit) in [
        ("keys_even_only", &s.keys.even_only),
        ("keys_frozen_only", &s.keys.frozen_only),
        ("keys_same_baseline", &s.keys.same_baseline),
        ("keys_different_baselines", &s.keys.different_baselines),
        ("mains_even_only", &s.mains.even_only),
        ("mains_frozen_only", &s.mains.frozen_only),
        ("mains_shared_same_role", &s.mains.shared_same_role),
        ("mains_shared_changed_role", &s.mains.shared_changed_role),
        ("distinct_mains", &s.distinct),
        ("saved_role_slots", &s.saved),
    ] {
        push("-", metric, hit.total, &hit.reached);
    }
    out
}

impl Round {
    pub(super) fn render(&self) -> Result<String> {
        self.check()?;
        ensure!(self.groups.len() == LEARNING_TOTALS.len());
        let tables = LEARNING_TOTALS.map(|(name, _)| (name, rows(&self.groups[name])));
        let [(name, all), formats @ ..] = &tables;
        ensure!(*name == "all" && tables.iter().all(|(_, table)| table.len() == ROWS));
        let mut labels = BTreeSet::new();
        for (index, row) in all.iter().enumerate() {
            let key = (row.method, row.metric);
            ensure!(labels.insert(key));
            let mut sums = [0u128; 3];
            for (_, table) in formats {
                let part = &table[index];
                ensure!((part.method, part.metric) == key);
                sums[0] += part.count as u128;
                sums[1] += u128::from(part.places);
                sums[2] += part.lists as u128;
                // A family can occur in multiple formats.
                ensure!(part.families <= part.lists && part.families <= row.families);
            }
            ensure!(row.families <= row.lists);
            ensure!(
                sums == [row.count as u128, u128::from(row.places), row.lists as u128],
                "non-additive count, slots or lists for {key:?}"
            );
        }
        let mut text = String::from(HEADER);
        text.push('\n');
        for (format, table) in tables {
            for Row {
                method,
                metric,
                count,
                places,
                lists,
                families,
            } in table
            {
                writeln!(
                    text,
                    "{format}\t{method}\t{metric}\t{count}\t{places}\t{lists}\t{families}"
                )?;
            }
        }
        Ok(text)
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::super::super::compare;
    use super::super::super::super::{
        List,
        tests::{fixture, rest},
    };
    use super::super::Roster;
    use super::*;
    use baylee_core::generated::index::WASTES;

    #[test]
    fn empty_includes_all_formats_and_zeros_in_fixed_order() -> Result<()> {
        let text = Round::new().render()?;
        let mut lines = text.lines();
        assert_eq!(lines.next(), Some(HEADER));
        let mut keys = BTreeSet::new();
        for name in [
            "all",
            "commander",
            "constructed",
            "highlander",
            "starter_limited",
        ] {
            for index in 0..28 {
                let fields: Vec<_> = lines.next().unwrap().split('\t').collect();
                assert_eq!(fields[0], name);
                assert_eq!(fields[3..], ["0"; 4]);
                assert!(keys.insert((fields[0], fields[1], fields[2])));
                if index == 0 {
                    assert_eq!(fields[2], "all_lists");
                }
                if index == 27 {
                    assert_eq!(fields[2], "saved_role_slots");
                }
            }
        }
        assert!(lines.next().is_none());
        Ok(())
    }

    #[test]
    fn order_does_not_change_the_table_or_add_family_counts() -> Result<()> {
        let rest = rest(3);
        let (list, source) = fixture(&rest, 3)?;
        let one = Roster::build(list, &source)?;
        let mut other = rest.clone();
        *other.get_mut(&WASTES).unwrap() += 40;
        let high = List {
            rest: &other,
            format: "highlander",
            ..list
        };
        let source_high = compare(&other, 3, high.format, high.leaders)?;
        let two = Roster::build(high, &source_high)?;
        let mut first = Round::new();
        let mut second = Round::new();
        let inputs = [
            ("hidden-a", &one, &source),
            ("hidden-b", &two, &source_high),
        ];
        for (id, roster, c) in inputs {
            first.record(id, 998_877, roster, c)?;
        }
        for (id, roster, c) in inputs.into_iter().rev() {
            second.record(id, 998_877, roster, c)?;
        }
        let text = first.render()?;
        assert_eq!(text, second.render()?);
        assert!(!text.contains("hidden") && !text.contains("998877"));
        assert!(text.contains("all\teven\tpairs\t16\t6\t2\t1\n"));
        assert!(text.contains("all\tpips\treached\t0\t0\t0\t0\n"));
        assert!(text.contains("all\t-\tmains_shared_changed_role\t4\t6\t2\t1\n"));
        assert!(text.contains("all\t-\tsaved_role_slots\t48\t6\t2\t1\n"));

        // All of these still pass the previous within-group checks.
        first
            .groups
            .get_mut("all")
            .unwrap()
            .even
            .repeated_same_role
            .total -= 1;
        first.check()?;
        assert!(first.render().is_err());
        for (places, lists) in [(2, 2), (6, 1)] {
            let hit = &mut second
                .groups
                .get_mut("all")
                .unwrap()
                .keys
                .different_baselines;
            hit.reached = Count::default();
            for _ in 0..lists {
                hit.reached.add(998_877, places);
            }
            second.check()?;
            assert!(second.render().is_err());
        }
        Ok(())
    }
}
