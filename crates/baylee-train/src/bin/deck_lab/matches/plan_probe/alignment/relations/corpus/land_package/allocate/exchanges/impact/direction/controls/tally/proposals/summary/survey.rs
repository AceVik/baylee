//! Learning lists only. Check every population against draw-windows-01
//! before emitting any descriptive counts. No fitting or rule selection.
use super::super::{LEARNING_TOTALS, partition};
use super::{BTreeMap, Result, Summary, ensure, record};
use std::collections::BTreeSet;

type Population = (u64, usize, usize);

fn check_population(name: &str, g: &Summary, all: Population) -> Result<()> {
    let (empty, choices) = match name {
        "all" => (29, (14870, 677, 676)),
        "commander" => (19, (3941, 155, 155)),
        "constructed" => (7, (9818, 479, 478)),
        "highlander" => (3, (1111, 43, 43)),
        "starter_limited" => (0, (0, 0, 0)),
        _ => anyhow::bail!("unexpected cohort"),
    };
    let unsupported = if matches!(name, "all" | "starter_limited") {
        (62, 5, 4)
    } else {
        (0, 0, 0)
    };
    let forced = if matches!(name, "all" | "commander") {
        (1707, 51, 51)
    } else {
        (0, 0, 0)
    };
    g.check()?;
    ensure!(g.all.totals() == all && g.empty.totals() == (0, empty, empty));
    ensure!(g.forced.totals() == forced && g.unsupported.totals() == unsupported);
    ensure!(g.choices.totals() == choices);
    Ok(())
}

fn unique<'a>(ids: impl IntoIterator<Item = &'a str>, expected: usize) -> Result<()> {
    let mut seen = BTreeSet::new();
    for id in ids {
        ensure!(
            !id.is_empty() && seen.insert(id),
            "missing or repeated registration"
        );
    }
    ensure!(seen.len() == expected);
    Ok(())
}

fn report(name: &str, g: &Summary) {
    println!(
        "exchanges {name} all={:?} unsupported={:?} empty={:?} forced={:?} choice={:?}",
        g.all.totals(),
        g.unsupported.totals(),
        g.empty.totals(),
        g.forced.totals(),
        g.choices.totals()
    );
    for (label, method) in [("even", &g.even), ("pips", &g.pips), ("frozen", &g.frozen)] {
        let histogram: BTreeMap<_, _> = method
            .by_pairs
            .iter()
            .map(|(&pairs, rows)| (pairs, rows.totals()))
            .collect();
        println!(
            "exchanges {name} {label} {:?} reached={:?} by_pairs={histogram:?}",
            method.totals,
            method.reached.totals()
        );
    }
    println!(
        "exchanges {name} even_or_frozen={:?} even_and_frozen={:?}",
        g.either.totals(),
        g.both.totals()
    );
}

#[test]
#[ignore = "one descriptive survey of basic land changes on the fixed learning lists"]
fn learning_exchange_coverage() -> Result<()> {
    let learn = partition::pinned()?.learn;
    unique(learn.iter().map(|(deck, _)| deck.deck_hash.as_str()), 762)?;
    let mut groups = BTreeMap::new();
    for (deck, _) in learn {
        record(
            &mut groups,
            deck.family,
            &deck.main,
            &deck.format,
            &deck.leaders,
        )?;
    }
    ensure!(groups.len() == LEARNING_TOTALS.len());
    for (name, totals) in LEARNING_TOTALS {
        let g = groups
            .get(name)
            .ok_or_else(|| anyhow::anyhow!("missing {name}"))?;
        check_population(name, g, totals)?;
    }
    println!("exchanges tuples=(open_slots,lists,families) distinct_controls summed per list");
    for (name, g) in groups {
        report(&name, &g);
    }
    Ok(())
}

#[test]
fn reject_duplicate_registrations_and_wrong_family_counts() -> Result<()> {
    unique(["a", "b"], 2)?;
    assert!(unique(["a", "b", "a"], 2).is_err());
    assert!(unique(["a", ""], 2).is_err());
    assert!(unique(["a"], 2).is_err());
    let mut g = Summary::default();
    for (id, slots) in [(1, 10), (2, 12), (3, 10), (4, 15), (4, 15)] {
        g.all.add(id, slots);
        g.unsupported.add(id, slots);
    }
    check_population("starter_limited", &g, (62, 5, 4))?;
    assert!(check_population("starter_limited", &g, (62, 5, 5)).is_err());
    g.unsupported = super::Count::default();
    for id in 1..=5 {
        g.unsupported.add(id, if id == 5 { 14 } else { 12 });
    }
    g.check()?;
    assert!(check_population("starter_limited", &g, (62, 5, 4)).is_err());
    Ok(())
}
