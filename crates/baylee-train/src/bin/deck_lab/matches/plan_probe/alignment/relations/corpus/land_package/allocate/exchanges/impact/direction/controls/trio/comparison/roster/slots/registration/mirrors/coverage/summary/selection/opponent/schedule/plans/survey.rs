//! Verify the entire fixed learning schedule before exposing it to a
//! consumer. The descriptive check below never invokes a game.
use super::super::super::super::super::super::super::super::super::super::super::super::super::super::super::super::{Count, partition};
use super::super::super::super::super::super::super::super::super::super::usage::highlander_choices;
use super::super::super::super::Method;
use super::super::super::{HIGHLANDER, preparation::proposals};
use super::{BTreeSet, Identity, PreparedTable, Result, Schedule, ensure};

#[derive(Default, PartialEq, Eq)]
struct Pass {
    even: usize,
    frozen: usize,
    even_families: BTreeSet<u64>,
    frozen_families: BTreeSet<u64>,
    occupied: usize,
    empty: usize,
    starts: usize,
    references: usize,
}

fn verify(tables: &[PreparedTable<'_>]) -> Result<Pass> {
    ensure!(tables.len() == 86);
    let mut passes = [Pass::default(), Pass::default()];
    for (index, t) in tables.iter().enumerate() {
        t.plan.check(t.scope, t.conditions, t.rows)?;
        let pass = &mut passes[index % 2];
        let family = t.family;
        if t.rows.is_empty() {
            pass.empty += 1;
        } else {
            pass.occupied += 1;
        }
        for &(method, _) in t.plan.links.keys() {
            match method {
                Method::Even => {
                    pass.even += 1;
                    pass.even_families.insert(family);
                }
                Method::Frozen => {
                    pass.frozen += 1;
                    pass.frozen_families.insert(family);
                }
            }
        }
        pass.starts += t.plan.starts.len();
        pass.references += t.plan.links.values().flatten().flatten().count();
    }
    let [a, b] = passes;
    ensure!(a == b, "unequal coverage between opponent passes");
    ensure!((a.even, a.frozen) == (126, 37));
    ensure!(a.occupied + b.occupied == 34 && a.empty + b.empty == 52);
    ensure!(a.starts + b.starts == 892 && a.references + b.references == 1956);
    ensure!(a.references == 6 * (a.even + a.frozen));
    ensure!(a.even_families.union(&a.frozen_families).count() == 17);
    ensure!((a.even_families.len(), a.frozen_families.len()) == (17, 10));
    Ok(a)
}

// The registration survey at 746c5a98e0 bound all 43 original opponents
// in schedule order, including each physical copy's deck choices.
const OPPONENTS: &str = "3a7ee5234b1ccb2a3101eacb3dce905e186e0a7b17e6f815a7ab87e8567ba14f";

fn with_opponents<T>(digest: &str, ready: impl FnOnce() -> Result<T>) -> Result<T> {
    ensure!(digest == OPPONENTS, "original Highlander opponents changed");
    ready()
}

#[test]
fn refuse_changed_opponents_before_visiting_any_table() -> Result<()> {
    assert_eq!(with_opponents(OPPONENTS, || Ok(43))?, 43);
    for changed in [
        String::new(),
        OPPONENTS.to_uppercase(),
        OPPONENTS.replacen('3', "4", 1),
    ] {
        let result: Result<()> = with_opponents(&changed, || panic!("visited a table"));
        assert!(result.is_err());
    }
    Ok(())
}

// Keep admission and the fixed checks common to any later game pass.
// The consumer sees neither the original source pool nor a partial plan.
fn with_learning_tables<T>(
    ready: impl FnOnce(&[PreparedTable<'_>], &Pass, &str) -> Result<T>,
) -> Result<T> {
    let learn = partition::pinned()?.learn;
    let decks: Vec<_> = learn.iter().map(|(deck, _)| deck).collect();
    let choices = highlander_choices(&decks)?;
    let mut all = Count::default();
    let mut ordered = Vec::new();
    for &(id, family, _, places) in &choices {
        all.add(family, places);
        ordered.push(Identity {
            id,
            family,
            format: HIGHLANDER,
        });
    }
    ensure!(all.totals() == (1111, 43, 43));
    let pins = learn
        .iter()
        .filter(|(deck, _)| ordered.iter().any(|row| row.id == deck.deck_hash))
        .map(|(deck, zones)| (deck.deck_hash.clone(), zones.file_digest))
        .collect();
    Schedule::build(&ordered)?.with_plans(
        &ordered,
        decks,
        super::Copies::Learning(pins),
        |index| {
            let &(id, family, ref rest, places) = &choices[index];
            let identity = Identity {
                id,
                family,
                format: HIGHLANDER,
            };
            Ok((identity, proposals(rest, places)?))
        },
        |tables, digest| with_opponents(digest, || ready(tables, &verify(tables)?, digest)),
    )
}

#[test]
#[ignore = "one fixed Highlander learning round, 892 EXPERT house games"]
fn learning_highlander_paired_round() -> Result<()> {
    use super::super::super::super::super::super::super::results::house::paired_report;
    let report = with_learning_tables(|tables, _, digest| paired_report(tables, digest))?;
    print!("\n{report}");
    Ok(())
}

#[test]
#[ignore = "one fixed learning schedule, reference-print registration and counts only"]
fn learning_highlander_bound_starts() -> Result<()> {
    with_learning_tables(|tables, pass, digest| {
        println!("\nopponent_commitment={digest}");
        let even = &pass.even_families;
        let frozen = &pass.frozen_families;
        println!(
            concat!(
                "\nlearning_highlander_bound_starts lists=43 families=43 slots=1111 ",
                "reached_lists={} tables={} occupied={} empty={} even_per_pass={} frozen_per_pass={} ",
                "unique_starts={} seat_references={} saved={}\n",
                "even_families={} frozen_families={} both={} even_only={} frozen_only={} neither={}"
            ),
            pass.occupied,
            tables.len(),
            2 * pass.occupied,
            2 * pass.empty,
            pass.even,
            pass.frozen,
            2 * pass.starts,
            2 * pass.references,
            2 * (pass.references - pass.starts),
            even.len(),
            frozen.len(),
            even.intersection(frozen).count(),
            even.difference(frozen).count(),
            frozen.difference(even).count(),
            pass.empty,
        );
        Ok(())
    })
}
