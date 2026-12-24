//! One learning-only reference-print registration count. This neither
//! checks catalog legality nor plays any of the planned games.
use super::super::super::super::super::super::super::super::super::super::super::super::{
    Count, partition,
};
use super::super::super::super::super::super::usage::highlander_choices;
use super::super::super::super::{List, compare};
use super::super::super::tests::conditions;
use super::super::{Roster, Scope, formats, inspect, reference};
use super::{Coverage, Method, Result, ensure, summarize};
use std::fmt::Write;

fn report(rows: &[Coverage]) -> Result<String> {
    let s = summarize(rows)?;
    let mut out = String::from(
        "\nlearning_highlander_registered_starts\treference_prints\ttable=2\tshuffle=517\n\
         method\ttriples\tblocked\tcomplete\tplanned_seats\trejected_seats\tother_lost_seats\tremaining_seats\n",
    );
    for (name, method, planned) in [
        ("even", Some(Method::Even), s.even),
        ("frozen", Some(Method::Frozen), s.frozen),
        ("all", None, s.even + s.frozen),
    ] {
        let mut blocked = 0;
        let mut direct = 0;
        let mut complete = 0;
        for row in rows {
            for (&(m, _), rejected) in &row.blocked {
                if method.is_none_or(|selected| selected == m) {
                    blocked += 1;
                    direct += 2 * rejected.iter().flatten().count();
                }
            }
            complete += row
                .scheduled
                .keys()
                .filter(|(m, _)| method.is_none_or(|selected| selected == *m))
                .count();
        }
        ensure!(complete + blocked == planned);
        let other = 6 * blocked - direct;
        if method.is_none() {
            ensure!((direct, other, complete) == (s.direct, s.collateral, s.complete));
        }
        writeln!(
            out,
            "{name}\t{planned}\t{blocked}\t{complete}\t{}\t{direct}\t{other}\t{}",
            6 * planned,
            6 * complete
        )?;
    }
    let affected = rows.iter().filter(|r| !r.blocked.is_empty()).count();
    let unavailable = rows.iter().filter(|r| r.complete == 0).count();
    writeln!(
        out,
        "choices=43 choice_slots=1111 reached={} families=17 reached_slots=425 affected_lists={affected} fully_blocked_lists={unavailable}",
        s.lists
    )?;
    writeln!(
        out,
        "catalog={} rejected={} used_mains={} mains_with_multiple_orders={} unique_starts={} shared_starts={} saved_seats={}",
        s.catalog, s.rejected, s.used_mains, s.multiple_orders, s.starts, s.shared_starts, s.saved
    )?;
    Ok(out)
}

#[test]
#[ignore = "one descriptive Highlander reference-print survey on the pinned learning choices"]
fn learning_highlander_registered_starts() -> Result<()> {
    let learn = partition::pinned()?.learn;
    let decks: Vec<_> = learn.iter().map(|(deck, _)| deck).collect();
    let choices = highlander_choices(&decks)?;
    let mut population = Count::default();
    for (_, family, _, places) in &choices {
        population.add(*family, *places);
    }
    ensure!(population.totals() == (1111, 43, 43));

    // Freeze the entire denominator before attempting any registrations.
    let mut reached = Count::default();
    let mut frozen = Count::default();
    let mut selected = Vec::new();
    let (mut even_pairs, mut frozen_pairs, mut catalog) = (0, 0, 0);
    for (index, (_, family, rest, places)) in choices.iter().enumerate() {
        let list = List {
            rest,
            places: *places,
            format: formats::HIGHLANDER,
            leaders: &[],
        };
        let source = compare(rest, *places, list.format, list.leaders)?;
        let roster = Roster::build(list, &source)?;
        if roster.even.is_empty() && roster.frozen.is_empty() {
            continue;
        }
        ensure!(!roster.even.is_empty());
        reached.add(*family, *places);
        if !roster.frozen.is_empty() {
            frozen.add(*family, *places);
        }
        even_pairs += roster.even.len();
        frozen_pairs += roster.frozen.len();
        catalog += roster.decks.len();
        selected.push((u64::try_from(index)?, roster, source));
    }
    ensure!(reached.totals() == (425, 17, 17));
    ensure!(frozen.totals() == (254, 10, 10));
    ensure!((even_pairs, frozen_pairs, catalog) == (126, 37, 223));
    ensure!(6 * (even_pairs + frozen_pairs) == 978);
    let conditions = conditions()?;
    ensure!((conditions.table_seed, conditions.shuffle_seed) == (2, 517));
    let mut rows = Vec::with_capacity(selected.len());
    for (list, roster, source) in selected {
        let scope = Scope {
            list,
            table: conditions.table_seed,
        };
        rows.push(inspect(&roster, &source, scope, &conditions, reference)?);
    }
    print!("{}", report(&rows)?);
    Ok(())
}
