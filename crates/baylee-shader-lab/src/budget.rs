//! What each shader may cost: `budget.txt`, one line a shader, held by
//! `tests/budget.rs` on every machine, since [`crate::cost`] counts and does
//! not time.
//!
//! A line is a ceiling with a tenth of room over what the shader asked for
//! when the line was written, so an honest small change passes and a new
//! layer of noise over the whole table does not go unseen.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use anyhow::{Context as _, Result};

use crate::compose::{self, Library};
use crate::cost::{self, Cost};

/// The shaders by name, with what each asks for or may ask for.
pub type Costs = BTreeMap<String, Cost>;

/// Where the ceilings are written.
pub const FILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/budget.txt");

const HEAD: &str = "\
# What each shader may ask for: scalar operations along its dearest path, and
# the texture reads among them. Counted, not timed (crates/baylee-shader-lab).
# Written by `cargo run -p baylee-shader-lab -- budget`, never by hand.
";

/// What every shader of a checkout asks for now, each of its pipelines on a
/// line of its own.
///
/// # Errors
/// If one of them does not compose or validate.
pub fn counted(library: &Library) -> Result<Costs> {
    library
        .entries()
        .flat_map(|entry| {
            compose::pipelines(entry)
                .into_iter()
                .map(move |(mark, constants)| (entry, mark, constants))
        })
        .map(|(entry, mark, constants)| {
            let (_, module) = library.module(entry, constants)?;
            let name = format!("{}{mark}", entry.trim_end_matches(".wesl"));
            Ok((name, cost::of_fragment(&module)))
        })
        .collect()
}

/// The ceilings on file.
///
/// # Errors
/// If the file cannot be read or a line of it is no line.
pub fn read(path: &Path) -> Result<Costs> {
    let text =
        std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    text.lines()
        .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
        .map(|line| {
            let mut words = line.split_whitespace();
            let mut next = || {
                words
                    .next()
                    .with_context(|| format!("budget line {line:?}"))
            };
            let (name, work, reads) = (next()?, next()?.parse()?, next()?.parse()?);
            let ceiling = Cost {
                work,
                steady: 0.0,
                reads,
            };
            Ok((name.to_owned(), ceiling))
        })
        .collect()
}

/// The file for what was `counted`, with its room.
#[must_use]
pub fn written(counted: &Costs) -> String {
    let mut text = HEAD.to_owned();
    for (name, cost) in counted {
        let work = (cost.work * 1.1 / 10.0).ceil() * 10.0;
        let _ = writeln!(text, "{name:<52} {work:>6} {:>4}", cost.reads.ceil());
    }
    text
}

/// Every shader that asks for more than it may, that nobody gave a ceiling,
/// or that is gone and still has one; a line each.
#[must_use]
pub fn over(counted: &Costs, ceilings: &Costs) -> Vec<String> {
    let mut wrong = Vec::new();
    for (name, cost) in counted {
        let Some(ceiling) = ceilings.get(name) else {
            wrong.push(format!("{name}: a new shader without a line"));
            continue;
        };
        if cost.work > ceiling.work {
            wrong.push(format!(
                "{name}: {:.0} operations, may have {:.0}",
                cost.work, ceiling.work
            ));
        }
        if cost.reads > ceiling.reads {
            wrong.push(format!(
                "{name}: {:.0} texture reads, may have {:.0}",
                cost.reads, ceiling.reads
            ));
        }
    }
    for name in ceilings.keys().filter(|name| !counted.contains_key(*name)) {
        wrong.push(format!("{name}: has a line and is no shader any more"));
    }
    wrong
}

#[cfg(test)]
mod tests {
    use super::*;

    fn costs(lines: &[(&str, f64, f64)]) -> Costs {
        let cost = |work, reads| Cost {
            work,
            steady: 0.0,
            reads,
        };
        lines
            .iter()
            .map(|(name, work, reads)| ((*name).to_owned(), cost(*work, *reads)))
            .collect()
    }

    /// The file holds what it was written for, and one operation over the
    /// room, one read more, a new shader and a gone one are each said.
    #[test]
    fn the_file_holds_what_it_was_written_for_and_no_more() {
        let now = costs(&[("felt", 1000.0, 3.0), ("mat", 95.0, 0.0)]);
        let path = std::env::temp_dir().join(format!("shader-budget-{}", std::process::id()));
        std::fs::write(&path, written(&now)).unwrap();
        let held = read(&path);
        std::fs::remove_file(&path).unwrap();
        let held = held.unwrap();
        assert_eq!(over(&now, &held), Vec::<String>::new());
        assert!(over(&costs(&[("felt", 1100.0, 3.0), ("mat", 95.0, 0.0)]), &held).is_empty());
        let grown = costs(&[("felt", 1101.0, 4.0), ("new", 1.0, 0.0)]);
        assert_eq!(over(&grown, &held).len(), 4);
    }
}
