//! `cargo run -p xtask -- wanted <export>…`: which cards to write next.
//!
//! A gateway counts in how many stored decks a card lies that no game takes yet,
//! and its administrator copies that list as text
//! (`docs/client-lobby/admin.md` §"Wanted cards"). One or several such lists go
//! in here; out comes one list on standard output, the card most accounts wait
//! for first, without the cards this checkout plays by now and those that are
//! never built. Its first two columns are what `batch --card` and the card lanes
//! go by, and the last says what stands in the way where the repository knows.

use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use anyhow::Context as _;
use baylee_cards::dsl::Coverage;
use baylee_cards_index::{ROWS, Row};

use crate::batch::{held_back_set, is_oracle_id};

/// One card's place in the lists: accounts, then decks.
type Sum = (u64, u64);

/// What a line of an export says: the card's id and its sums. Nothing for the
/// head, whatever language it is in, and for an empty line.
fn read(line: &str) -> anyhow::Result<Option<(&str, Sum)>> {
    let columns: Vec<&str> = line.split('\t').map(str::trim).collect();
    if !is_oracle_id(columns[0]) {
        return Ok(None);
    }
    let count = |at: usize| -> anyhow::Result<u64> {
        let text = columns.get(at).context("a column is missing")?;
        text.parse()
            .with_context(|| format!("{text:?} is no number"))
    };
    Ok(Some((columns[0], (count(4)?, count(5)?))))
}

/// Adds the lines of `text` to `sums`. Two gateways' accounts add up: whoever
/// has one at each counts twice, which no list can tell.
fn add(sums: &mut BTreeMap<String, Sum>, text: &str) -> anyhow::Result<()> {
    let mut found = false;
    for (n, line) in text.lines().enumerate() {
        let read = read(line).with_context(|| format!("line {}", n + 1))?;
        let Some((id, (accounts, decks))) = read else {
            continue;
        };
        found = true;
        let sum = sums.entry(id.to_owned()).or_default();
        sum.0 = sum.0.saturating_add(accounts);
        sum.1 = sum.1.saturating_add(decks);
    }
    anyhow::ensure!(found, "no line begins with an oracle id");
    Ok(())
}

/// The list: the cards still to write, and how many were left out.
fn ordered(
    sums: &BTreeMap<String, Sum>,
    why: impl Fn(&Row) -> Option<String>,
) -> (String, [usize; 3]) {
    let rows: BTreeMap<&str, &Row> = ROWS.iter().map(|row| (row.oracle_id, row)).collect();
    let [mut plays, mut never, mut unknown] = [0; 3];
    let mut open: Vec<(&Row, Sum)> = Vec::new();
    for (id, sum) in sums {
        let Some(row) = rows.get(&**id) else {
            unknown += 1;
            continue;
        };
        let facts = baylee_cards::pool::row_of(row.index);
        if baylee_cards::plays(row.index) {
            plays += 1;
        } else if facts.is_some_and(|card| card.never.is_some()) {
            never += 1;
        } else {
            open.push((row, *sum));
        }
    }
    open.sort_by_key(|(row, (accounts, decks))| (Reverse(*accounts), Reverse(*decks), row.index));
    let mut out = String::from("oracle_id\tname\tset\taccounts\tdecks\twhy\n");
    for (row, (accounts, decks)) in open {
        let why = why(row).unwrap_or_default();
        let _ = writeln!(
            out,
            "{}\t{}\t{}\t{accounts}\t{decks}\t{why}",
            row.oracle_id, row.name, row.set
        );
    }
    (out, [plays, never, unknown])
}

pub(crate) fn run(root: &Path, files: &[PathBuf]) -> anyhow::Result<()> {
    let mut sums = BTreeMap::new();
    for file in files {
        let named = || file.display().to_string();
        let text = std::fs::read_to_string(file).with_context(named)?;
        add(&mut sums, &text).with_context(named)?;
    }
    let held = held_back_set(root)?;
    let why = |row: &Row| match baylee_cards::by_index(row.index).map(|def| def.coverage) {
        Some(Coverage::Partial(note)) => Some(format!("in part: {note}")),
        _ => held.reason(row.oracle_id, row.name).map(str::to_owned),
    };
    let (list, [plays, never, unknown]) = ordered(&sums, why);
    print!("{list}");
    eprintln!(
        "left out: {plays} that play by now, {never} never built, {unknown} not in the ledger"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(name: &str) -> &'static Row {
        baylee_cards_index::row_by_name(name).unwrap()
    }

    #[test]
    fn exports_add_up_and_what_plays_is_left_out() {
        let (orb, forest) = (row("Chaos Orb"), row("Forest"));
        let open: Vec<&Row> = ROWS
            .iter()
            .filter(|row| {
                !baylee_cards::plays(row.index)
                    && baylee_cards::pool::row_of(row.index).is_some_and(|c| c.never.is_none())
            })
            .take(2)
            .collect();
        let [one, two] = open[..] else {
            panic!("two cards are still to be written");
        };
        let line = |row: &Row, accounts: u64, decks: u64| {
            format!(
                "{}\t{}\t{}\tunimplemented\t{accounts}\t{decks}\tcommander:{accounts}\n",
                row.oracle_id, row.name, row.set
            )
        };
        let mut sums = BTreeMap::new();
        // As it is copied in a client that speaks German.
        let head = "Oracle ID\tKarte\tSet\tStand\tKonten\tDecks\tFormate\n";
        let first = [line(one, 3, 9), line(orb, 50, 50), line(forest, 9, 9)].concat();
        add(&mut sums, &format!("{head}{first}")).unwrap();
        add(&mut sums, &[line(two, 2, 2), line(one, 1, 1)].concat()).unwrap();
        add(&mut sums, &line(two, 4, 4)).unwrap();
        let (list, left) = ordered(&sums, |_| Some("why".into()));
        let rows: Vec<&str> = list.lines().skip(1).collect();
        assert_eq!(
            rows,
            [
                format!("{}\t{}\t{}\t6\t6\twhy", two.oracle_id, two.name, two.set),
                format!("{}\t{}\t{}\t4\t10\twhy", one.oracle_id, one.name, one.set),
            ]
        );
        assert_eq!(left, [1, 1, 0]);
    }

    #[test]
    fn a_file_that_is_no_export_says_so() {
        let mut sums = BTreeMap::new();
        assert!(add(&mut sums, "4 Forest\n").is_err());
        let id = row("Forest").oracle_id;
        assert!(add(&mut sums, &format!("{id}\tForest\tlea\tx\tmany\t1\t\n")).is_err());
        assert!(add(&mut sums, &format!("{id}\tForest\n")).is_err());
    }
}
