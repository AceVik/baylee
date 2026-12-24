//! Six views per method. Only the four disjoint groups partition swaps.
use super::super::super::report::{check_cells, check_classes, write_cells};
use super::{Breakdown, GROUPS, Group, Method, Result, Summary, ensure};
use std::fmt::Write;

const HEADER: &str =
    "method\tgroup\tearlier\tlater\tswaps\topen_slots_in_lists\tlists\tdistinct_families";

fn sections(b: &Breakdown) -> impl Iterator<Item = (&'static str, &Method)> {
    let groups = GROUPS.into_iter().zip(&b.groups).map(|(group, m)| {
        let label = match group {
            Group::CompleteOriginal => "complete_original",
            Group::CompleteWithAdded => "complete_with_added",
            Group::PartialWithAdded => "partial_with_added",
            Group::IncompleteWithoutAdded => "incomplete_without_added",
        };
        (label, m)
    });
    [("all", &b.all), ("complete", &b.complete)]
        .into_iter()
        .chain(groups)
}

impl Summary {
    pub(in super::super) fn render(&self) -> Result<String> {
        let mut out = String::from(HEADER);
        out.push('\n');
        for (label, count) in [
            ("all", &self.all),
            ("abstained", &self.abstained),
            ("forced", &self.forced),
            ("choice", &self.choices),
        ] {
            let (slots, lists, families) = count.totals();
            writeln!(out, "{label}\t-\t-\t-\t-\t{slots}\t{lists}\t{families}")?;
        }
        for (name, b) in [
            ("even", &self.even),
            ("pips", &self.pips),
            ("frozen", &self.frozen),
        ] {
            for (group, method) in sections(b) {
                write_cells(&mut out, &format!("{name}\t{group}"), method)?;
            }
        }
        self.verify_table(&out)?;
        Ok(out)
    }

    pub(in super::super) fn verify_table(&self, text: &str) -> Result<()> {
        use Group::*;

        check_classes()?;
        let mut lines = text.lines();
        ensure!(lines.next() == Some(HEADER));
        for (label, count, expected) in [
            ("all", &self.all, (5648, 225, 225)),
            ("abstained", &self.abstained, (0, 19, 19)),
            ("forced", &self.forced, (1707, 51, 51)),
            ("choice", &self.choices, (3941, 155, 155)),
        ] {
            ensure!(count.totals() == expected);
            let (slots, lists, families) = expected;
            let row = format!("{label}\t-\t-\t-\t-\t{slots}\t{lists}\t{families}");
            ensure!(lines.next() == Some(row.as_str()));
        }
        // Check the serialized order independently of the group label mapping.
        ensure!(
            GROUPS
                == [
                    CompleteOriginal,
                    CompleteWithAdded,
                    PartialWithAdded,
                    IncompleteWithoutAdded
                ]
        );
        for (name, b) in [
            ("even", &self.even),
            ("pips", &self.pips),
            ("frozen", &self.frozen),
        ] {
            b.check(&self.choices)?;
            for (label, method) in [
                ("all", &b.all),
                ("complete", &b.complete),
                ("complete_original", &b.groups[0]),
                ("complete_with_added", &b.groups[1]),
                ("partial_with_added", &b.groups[2]),
                ("incomplete_without_added", &b.groups[3]),
            ] {
                check_cells(&mut lines, &format!("{name}\t{label}"), method)?;
            }
        }
        ensure!(lines.next().is_none());
        Ok(())
    }
}
