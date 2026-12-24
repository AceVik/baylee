//! One opt-in learning pass. Verify the archived baseline before loading
//! the partition, and compare the old cells before printing anything.
use super::super::super::super::super::super::super::super::partition;
use super::super::super::report::write_cells;
use super::super::Join;
use super::{Breakdown, GROUPS, Group, Hits, Relation, Result, ensure, summarize};
use sha2::{Digest, Sha256};
use std::path::Path;

const DIGEST: &str = "79b14de97019ea282a5e19b370c1adbc8cfd634c602b38aa6a46628dc3575163";

fn archive(bytes: &[u8]) -> Result<&str> {
    ensure!(
        bytes.len() == 11732,
        "unexpected size of archived relation table"
    );
    ensure!(
        baylee_train_ops::files::hex(&Sha256::digest(bytes)) == DIGEST,
        "archived relation table changed"
    );
    Ok(std::str::from_utf8(bytes)?)
}

fn totals(hit: &Hits) -> (usize, u64, usize, usize) {
    let (places, lists, families) = hit.affected.totals();
    (hit.swaps, places, lists, families)
}

fn check_method(name: &str, b: &Breakdown, swaps: usize, log: &str) -> Result<()> {
    ensure!(GROUPS[0] == Group::CompleteOriginal);
    let original = &b.groups[0];
    let missing = Relation::IncompleteCommand.index();
    ensure!(
        totals(&b.all.total) == (swaps, 3941, 155, 155),
        "{name} choices changed"
    );
    ensure!(
        totals(&original.total) == (swaps - 544, 1660, 66, 66),
        "{name} original coverage changed"
    );
    ensure!(
        totals(&b.originally_missing) == (544, 2281, 89, 89),
        "{name} missing coverage changed"
    );
    ensure!(original.earlier[missing].swaps == 0 && original.later[missing].swaps == 0);

    // The old table includes the previously unmeasured swaps in the
    // total and precisely three cells. All other cells, including zeros,
    // must equal the corresponding complete_original cells verbatim.
    let mut cells = String::new();
    write_cells(&mut cells, name, original)?;
    let prefix = format!("{name}\t");
    let mut archived = log.lines().filter(|line| line.starts_with(&prefix));
    for cell in cells.lines() {
        let mut keys = cell.split('\t').skip(1);
        let (Some(a), Some(b)) = (keys.next(), keys.next()) else {
            anyhow::bail!("missing window keys")
        };
        let expected = match (a, b) {
            ("*", "*") => format!("{name}\t*\t*\t{swaps}\t3941\t155\t155"),
            ("incomplete_command", "*" | "incomplete_command") | ("*", "incomplete_command") => {
                format!("{name}\t{a}\t{b}\t544\t2281\t89\t89")
            }
            _ => cell.to_owned(),
        };
        ensure!(
            archived.next() == Some(expected.as_str()),
            "baseline mismatch at {expected}"
        );
    }
    ensure!(archived.next().is_none(), "extra {name} row in baseline");
    Ok(())
}

#[test]
#[ignore = "one descriptive extended Commander survey on the pinned learning partition"]
fn learning_commander_extended() -> Result<()> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/deck-research/commander-relations-01-cd14c30e83.log");
    let bytes = std::fs::read(path)?;
    let log = archive(&bytes)?;
    let learn = partition::pinned()?.learn;
    let mut join = Join::new(learn.iter().map(|(deck, _)| deck))?;
    for (deck, _) in &learn {
        if deck.format == "commander" {
            join.record(deck)?;
        }
    }
    let rows = join.finish()?;
    ensure!(rows.len() == 225);
    let s = summarize(&rows)?;
    for (name, method, swaps) in [
        ("even", &s.even, 894),
        ("pips", &s.pips, 893),
        ("frozen", &s.frozen, 894),
    ] {
        check_method(name, method, swaps, log)?;
    }
    print!("{}", s.render()?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::Method;
    use super::*;
    use Relation::{CommandLoss, IncompleteCommand, NoCommandGain};

    #[test]
    fn wrong_length_and_wrong_digest_are_rejected() {
        assert!(archive(&[]).is_err());
        assert!(archive(&[0; 11732]).is_err());
    }

    #[test]
    fn compare_every_original_cell_and_both_cohorts() -> Result<()> {
        let mut b = Breakdown::default();
        let mut old = Method::default();
        for id in 0..155 {
            let (places, n, pair) = if id < 89 {
                let places = 25 + u32::from(id < 56);
                let n = 6 + usize::from(id < 10);
                b.originally_missing.add(id, places, n);
                (places, n, (IncompleteCommand, IncompleteCommand))
            } else {
                let places = 25 + u32::from(id < 99);
                let n = 5 + usize::from(id < 109);
                let pair = (CommandLoss, NoCommandGain);
                b.groups[0].record(id, places, std::iter::repeat_n(pair, n));
                (places, n, pair)
            };
            b.all.record(id, places, std::iter::repeat_n(pair, n));
            old.record(id, places, std::iter::repeat_n(pair, n));
        }
        let mut log = String::new();
        write_cells(&mut log, "even", &old)?;
        check_method("even", &b, 894, &log)?;
        assert!(check_method("even", &b, 893, &log).is_err());
        let drift = log.replace(
            "command_loss\tno_command_gain\t350",
            "command_loss\tno_command_gain\t349",
        );
        assert!(check_method("even", &b, 894, &drift).is_err());
        let zero = "even\tno_command_gain\tcommand_loss\t0\t0\t0\t0\n";
        assert!(check_method("even", &b, 894, &log.replace(zero, "")).is_err());
        assert!(check_method("even", &b, 894, &(log.clone() + zero)).is_err());
        b.originally_missing.swaps -= 1;
        assert!(check_method("even", &b, 894, &log).is_err());
        Ok(())
    }
}
