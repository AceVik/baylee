//! What a full run may do to a card it already wrote.
//!
//! The readers and the scripts they read both move, and a full run reads
//! every machine-owned card again. Two things must not follow from that on
//! their own: a playable card becoming a stub, and a finished definition
//! becoming another one. The second is no matter of taste: a card's ability
//! tree is part of the hash of every recorded game it was captured in, so a
//! definition that changes needs its old copy and a rules revision
//! (`docs/cards/cards.md` §"A fix that changes how a card plays").
//!
//! So a run refuses the first before it writes anything, and keeps the
//! definition in the second. Both are read off the files themselves: what a
//! card's file says is what was decided, and no list beside it has to be
//! kept. The run names every card it kept, and `--reread` takes the new
//! reading of the ones somebody looked at.

use super::front_face_slug;
use anyhow::Context as _;
use baylee_cards_codegen::stubgen;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// How many names a message prints before it only counts the rest.
const NAMED: usize = 200;

/// The same for the cards a run kept: there are many, and their new readings
/// lie beside the build.
const KEPT_NAMED: usize = 10;

/// Where a run leaves today's reading of every card it kept as it was, to
/// be held against the card's own file.
const KEPT_DIR: &str = "target/codegen-kept";

/// What the run decided for one card.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Outcome {
    /// Playable until now, and no reader reads it any more.
    Lost,
    /// A stub the readers now read in full.
    Completed,
    /// Its card test exists now.
    Promoted,
    /// Its card test no longer counts.
    Demoted,
    /// Read differently and written so, because `--reread` names it.
    Reread,
    /// Read differently; the definition stays as it is.
    Kept,
    /// Only the printed text above the definition moved.
    Header,
    /// Nothing moved, or there was no file yet.
    Plain,
}

/// The cards a run was told about by name.
#[derive(Debug, Default)]
pub(crate) struct Named {
    reread: BTreeSet<String>,
    give_up: BTreeSet<String>,
}

impl Named {
    /// The names of the command line and of the file it points to.
    pub(crate) fn read(
        root: &Path,
        mut reread: Vec<String>,
        file: Option<&Path>,
        give_up: &[String],
    ) -> anyhow::Result<Self> {
        if let Some(file) = file {
            let path = root.join(file);
            let text =
                fs::read_to_string(&path).with_context(|| format!("read {}", path.display()))?;
            reread.extend(
                text.lines()
                    .map(str::trim)
                    .filter(|line| !line.is_empty() && !line.starts_with('#'))
                    .map(str::to_owned),
            );
        }
        Ok(Self::new(&reread, give_up))
    }

    /// Refuses a name no card of the pool has, which would be a typing error
    /// that silently did nothing.
    pub(super) fn refuse_strangers(&self, pool: &[String]) -> anyhow::Result<()> {
        let pool: BTreeSet<String> = pool.iter().map(|name| front_face_slug(name)).collect();
        let strangers: Vec<&str> = self
            .reread
            .union(&self.give_up)
            .filter(|slug| !pool.contains(*slug))
            .map(String::as_str)
            .collect();
        anyhow::ensure!(
            strangers.is_empty(),
            "no card of the pool has the name {}",
            strangers.join(", ")
        );
        Ok(())
    }

    fn new(reread: &[String], give_up: &[String]) -> Self {
        let slugs = |names: &[String]| names.iter().map(|name| front_face_slug(name)).collect();
        Self {
            reread: slugs(reread),
            give_up: slugs(give_up),
        }
    }
}

/// The run's decision on one card, and the text to write for it.
///
/// `existing` is the card's file, `read` what the readers make of it today,
/// both as rustfmt leaves them.
pub(super) fn settle(
    slug: &str,
    existing: Option<&str>,
    read: &str,
    named: &Named,
) -> (Outcome, String) {
    let Some(existing) = existing else {
        return (Outcome::Plain, read.to_owned());
    };
    let was_read = existing.contains(stubgen::OWNED_MARKER);
    let is_read = read.contains(stubgen::OWNED_MARKER);
    match (was_read, is_read) {
        _ if existing == read => (Outcome::Plain, read.to_owned()),
        (false, false) => (Outcome::Header, read.to_owned()),
        (false, true) => (Outcome::Completed, read.to_owned()),
        (true, false) => (Outcome::Lost, read.to_owned()),
        (true, true) if definition(existing) == definition(read) => {
            let outcome = match (coverage(existing), coverage(read)) {
                (before, after) if before == after => Outcome::Header,
                (_, Some("Implemented")) => Outcome::Promoted,
                _ => Outcome::Demoted,
            };
            (outcome, read.to_owned())
        }
        (true, true) if named.reread.contains(slug) => (Outcome::Reread, read.to_owned()),
        (true, true) => (Outcome::Kept, kept(existing, read)),
    }
}

/// A card file without what may change freely: its comments above the
/// definition and the coverage its tests decide.
fn definition(source: &str) -> Vec<&str> {
    source
        .lines()
        .skip_while(|line| line.starts_with("//") || line.is_empty())
        .filter(|line| !is_coverage(line))
        .collect()
}

fn is_coverage(line: &str) -> bool {
    line.trim_start().starts_with("coverage = Coverage::")
}

fn coverage(source: &str) -> Option<&str> {
    let line = source.lines().find(|line| is_coverage(line))?;
    Some(
        line.trim()
            .trim_start_matches("coverage = Coverage::")
            .trim_end_matches(','),
    )
}

/// The file of a card whose definition stays: today's printed text and
/// coverage around the definition it has.
fn kept(existing: &str, read: &str) -> String {
    let printed = read.lines().take_while(|line| line.starts_with("//!"));
    let coverage = read.lines().find(|line| is_coverage(line));
    let rest = existing
        .lines()
        .skip_while(|line| line.starts_with("//!"))
        .map(|line| coverage.filter(|_| is_coverage(line)).unwrap_or(line));
    printed.chain(rest).fold(String::new(), |mut out, line| {
        out.push_str(line);
        out.push('\n');
        out
    })
}

/// What a full run did or would do, card by card.
#[derive(Debug, Default)]
pub(super) struct Report {
    cards: Vec<(Outcome, String)>,
    /// Today's reading of the kept cards, by slug.
    kept: Vec<(String, String)>,
}

impl Report {
    pub(super) fn note(&mut self, outcome: Outcome, name: &str) {
        self.cards.push((outcome, name.to_owned()));
    }

    /// Remembers what the readers make of a card that stays as it is.
    pub(super) fn keep(&mut self, slug: String, read: String) {
        self.kept.push((slug, read));
    }

    fn of(&self, outcome: Outcome) -> Vec<&str> {
        self.cards
            .iter()
            .filter(|(o, _)| *o == outcome)
            .map(|(_, name)| name.as_str())
            .collect()
    }

    /// Stops a run that would take a playable card away.
    pub(super) fn refuse_losses(&self, named: &Named) -> anyhow::Result<()> {
        let lost: Vec<&str> = self
            .of(Outcome::Lost)
            .into_iter()
            .filter(|name| !named.give_up.contains(&front_face_slug(name)))
            .collect();
        anyhow::ensure!(
            lost.is_empty(),
            "{} playable card(s) would become stubs, so no file was written. \
             Either the script corpus is missing or its wording moved and the \
             reader has to learn it (`xtask explain --name \"<card>\" --blockers`); \
             a card that must go is named with `--give-up`:\n{}",
            lost.len(),
            listed(&lost, NAMED)
        );
        Ok(())
    }

    /// Says what moved, with the names.
    pub(super) fn print(&self, root: &Path) -> anyhow::Result<()> {
        for (outcome, what) in [
            (Outcome::Lost, "given up, now stubs"),
            (Outcome::Completed, "completed, a stub until now"),
            (
                Outcome::Promoted,
                "promoted to Implemented by their card tests",
            ),
            (
                Outcome::Demoted,
                "back to Generated, their card test no longer counts",
            ),
            (Outcome::Reread, "rewritten as `--reread` asked"),
        ] {
            let names = self.of(outcome);
            if !names.is_empty() {
                println!("{} card(s) {what}:\n{}", names.len(), listed(&names, NAMED));
            }
        }
        let dir = root.join(KEPT_DIR);
        if dir.exists() {
            fs::remove_dir_all(&dir)?;
        }
        if !self.kept.is_empty() {
            fs::create_dir_all(&dir)?;
            for (slug, read) in &self.kept {
                fs::write(dir.join(format!("{slug}.rs")), read)?;
            }
            println!(
                "{} finished card(s) are read differently now and stay as they are; \
                 the new readings are in {KEPT_DIR}, and `--reread` takes one:\n{}",
                self.kept.len(),
                listed(&self.of(Outcome::Kept), KEPT_NAMED)
            );
        }
        let header = self.of(Outcome::Header).len();
        if header > 0 {
            println!("{header} card(s) with new printed text above the same definition");
        }
        Ok(())
    }
}

fn listed(names: &[&str], most: usize) -> String {
    let mut out: Vec<String> = names
        .iter()
        .take(most)
        .map(|name| format!("  {name}"))
        .collect();
    if names.len() > most {
        out.push(format!("  and {} more", names.len() - most));
    }
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(text: &str, marker: &str, coverage: &str, abilities: &str) -> String {
        format!(
            "//! Shock \u{2014} {{R}}\n//! Oracle: {text}\n{marker}: read.\n\n\
             use baylee_cards_dsl::prelude::*;\n\ncard!(\n    \
             coverage = Coverage::{coverage},\n    abilities = &[{abilities}],\n);\n"
        )
    }

    fn read(text: &str, coverage: &str, abilities: &str) -> String {
        card(text, stubgen::OWNED_MARKER, coverage, abilities)
    }

    #[test]
    fn a_finished_definition_stays_until_it_is_asked_for_by_name() {
        let before = read("old text", "Generated", "deal(2)");
        let after = read("new text", "Implemented", "deal(2), draw(0)");
        let (outcome, text) = settle("shock", Some(&before), &after, &Named::default());
        assert_eq!(outcome, Outcome::Kept);
        // The printed text and the coverage are today's, the abilities are not.
        assert_eq!(text, read("new text", "Implemented", "deal(2)"));
        let named = Named::new(&["Shock".to_owned()], &[]);
        assert_eq!(
            settle("shock", Some(&before), &after, &named),
            (Outcome::Reread, after)
        );
    }

    #[test]
    fn printed_text_and_coverage_move_on_their_own() {
        let before = read("old text", "Generated", "deal(2)");
        for (text, coverage, want) in [
            ("old text", "Generated", Outcome::Plain),
            ("new text", "Generated", Outcome::Header),
            ("old text", "Implemented", Outcome::Promoted),
        ] {
            let after = read(text, coverage, "deal(2)");
            assert_eq!(
                settle("shock", Some(&before), &after, &Named::default()),
                (want, after)
            );
        }
        let tested = read("old text", "Implemented", "deal(2)");
        let (outcome, _) = settle("shock", Some(&tested), &before, &Named::default());
        assert_eq!(outcome, Outcome::Demoted);
    }

    #[test]
    fn a_playable_card_that_would_become_a_stub_stops_the_run() {
        let playable = read("text", "Generated", "deal(2)");
        let stub = card("text", stubgen::STUB_MARKER, "Unimplemented", "");
        let mut report = Report::default();
        for (name, existing, now) in [
            ("Shock", &playable, &stub),
            ("Bolt", &stub, &playable),
            ("Opt", &stub, &stub),
        ] {
            let slug = front_face_slug(name);
            let (outcome, _) = settle(&slug, Some(existing), now, &Named::default());
            report.note(outcome, name);
        }
        let error = report
            .refuse_losses(&Named::default())
            .unwrap_err()
            .to_string();
        assert!(error.contains("1 playable card(s)"), "{error}");
        assert!(error.contains("\n  Shock"), "{error}");
        assert!(!error.contains("Bolt") && !error.contains("Opt"), "{error}");
        assert_eq!(report.of(Outcome::Completed), ["Bolt"]);
        let named = Named::new(&[], &["Shock".to_owned()]);
        report.refuse_losses(&named).unwrap();
        named.refuse_strangers(&["Shock".to_owned()]).unwrap();
        assert!(named.refuse_strangers(&["Opt".to_owned()]).is_err());
    }
}
